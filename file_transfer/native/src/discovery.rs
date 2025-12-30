use crate::model::{Message, Peer};
use anyhow::Result;
use socket2::{Domain, Protocol, Socket, Type};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;

const DISCOVERY_PORT: u16 = 8888;
const MULTICAST_ADDR: &str = "239.255.255.250";
const BROADCAST_ADDR: &str = "255.255.255.255";

pub struct DiscoveryService {
    local_peer: Peer,
    #[allow(dead_code)]
    peers: Arc<Mutex<Vec<Peer>>>,
}

impl DiscoveryService {
    pub fn new(local_peer: Peer) -> Self {
        Self {
            local_peer,
            peers: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn start(&self, peer_sender: mpsc::Sender<Peer>) -> Result<()> {
        println!("\n========================================");
        println!("🚀 DISCOVERY SERVICE STARTING");
        println!("========================================");
        println!("Local Peer ID: {}", self.local_peer.id);
        println!("Local Peer Name: {}", self.local_peer.name);
        println!("Local Peer IP: {}", self.local_peer.ip);
        println!("Discovery Port: {}", DISCOVERY_PORT);
        println!("Multicast Address: {}", MULTICAST_ADDR);
        println!("========================================\n");
        
        // --------------------------------------------------------------------------
        // 1. Setup Listening Socket (CORE DISCOVERY RECEIVER)
        // --------------------------------------------------------------------------
        // We use socket2 for fine-grained control over socket options.
        println!("📡 Step 1: Creating UDP socket...");
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        println!("✓ Socket created successfully");

        // Allow reusing the address so multiple apps/instances can bind to port 8888
        println!("🔧 Setting socket options...");
        socket.set_reuse_address(true)?;
        println!("✓ SO_REUSEADDR enabled");
        
        #[cfg(unix)]
        {
            socket.set_reuse_port(true)?;
            println!("✓ SO_REUSEPORT enabled");
        }

        // Enable broadcast (needed for some discovery modes fallback, though we use multicast)
        socket.set_broadcast(true)?;
        println!("✓ Broadcast enabled");

        // Bind to ALL interfaces (0.0.0.0) on the discovery port.
        // This ensures we catch packets coming from any network adapter.
        let listen_addr: SocketAddr = format!("0.0.0.0:{}", DISCOVERY_PORT).parse()?;
        println!("🔌 Binding to {}...", listen_addr);
        socket.bind(&listen_addr.into())?;
        println!("✓ Socket bound successfully to {}", listen_addr);

        // Join the Multicast Group on the SPECIFIC Local Interface.
        // This is the critical fix: we tell the OS "I want multicast packets for this specific Wifi/Eth adapter".
        println!("\n📡 Step 2: Configuring multicast...");
        let multicast_addr: Ipv4Addr = MULTICAST_ADDR.parse()?;
        println!("Multicast group address: {}", multicast_addr);
        
        // Parse the local IP - if it's invalid we keep going with broadcast-only discovery.
        let parsed_ip: Result<Ipv4Addr, _> = self.local_peer.ip.parse();
        let interface_addr: Option<Ipv4Addr> = match parsed_ip {
            Ok(ip) if !ip.is_unspecified() && !ip.is_loopback() => {
                println!("✓ Valid interface IP detected: {}", ip);
                Some(ip)
            }
            Ok(ip) => {
                eprintln!(
                    "⚠ Invalid interface IP for multicast ({}), falling back to broadcast-only discovery",
                    ip
                );
                None
            }
            Err(e) => {
                eprintln!(
                    "⚠ Failed to parse local IP '{}': {}. Multicast join skipped, broadcast fallback enabled.",
                    self.local_peer.ip, e
                );
                None
            }
        };

        if let Some(interface_addr) = interface_addr {
            println!("🔧 Attempting to join multicast group on interface: {}", interface_addr);

            match socket.join_multicast_v4(&multicast_addr, &interface_addr) {
                Ok(_) => {
                    println!("✓ Successfully joined multicast group!");
                    
                    // Set Multicast Loop (True = we can receive our own packets, usually good for testing,
                    // but we filter them out by ID anyway).
                    let _ = socket.set_multicast_loop_v4(true);
                    println!("✓ Multicast loop enabled");
                    
                    // Set multicast interface explicitly (critical for mobile devices)
                    let _ = socket.set_multicast_if_v4(&interface_addr);
                    println!("✓ Multicast interface set to: {}", interface_addr);
                    
                    // Set TTL for multicast packets
                    let _ = socket.set_multicast_ttl_v4(32);
                    println!("✓ Multicast TTL set to 32");
                    
                    println!(
                        "✅ Multicast fully configured: group={}, interface={}",
                        multicast_addr, interface_addr
                    );
                }
                Err(e) => {
                    eprintln!(
                        "❌ Multicast join FAILED on interface {}: {}. Continuing with broadcast fallback.",
                        interface_addr, e
                    );
                }
            }
        } else {
            eprintln!("⚠ Proceeding without multicast join; broadcast discovery still active.");
        }


        // --------------------------------------------------------------------------
        // 2. Setup Sending Socket (BROADCASTER)
        // --------------------------------------------------------------------------
        // We create a SEPARATE socket for sending.
        // We BIND this socket to the SPECIFIC local IP (e.g., 192.168.1.5:0).
        // This forces outgoing packets to leave via the correct interface (Wi-Fi), avoiding
        // VPNs or other virtual adapters that might be default.
        println!("\n📤 Step 3: Setting up broadcast socket...");
        let send_bind_addr = format!("{}:0", self.local_peer.ip);
        println!("Attempting to bind send socket to: {}", send_bind_addr);
        
        // Fallback to 0.0.0.0 if specific bind fails (though less reliable for interface selection)
        let send_socket = match UdpSocket::bind(&send_bind_addr) {
            Ok(s) => {
                println!("✓ Send socket bound to {}", send_bind_addr);
                s
            }
            Err(e) => {
                eprintln!("⚠ Failed to bind to {}: {}. Trying 0.0.0.0:0...", send_bind_addr, e);
                UdpSocket::bind("0.0.0.0:0")?
            }
        };

        // Enable broadcast for fallback path
        let _ = send_socket.set_broadcast(true);
        println!("✓ Broadcast enabled on send socket");

        // Set TTL to ensure packet travels in the local network
        let _ = send_socket.set_multicast_ttl_v4(32);
        println!("✓ TTL set to 32 on send socket");

        // --------------------------------------------------------------------------
        // 3. Start Broadcast Loop (Sender)
        // --------------------------------------------------------------------------
        let local_peer = self.local_peer.clone();
        
        println!("\n📡 Step 4: Starting broadcast loop...");
        println!("Broadcasting peer: {} ({}) on IP: {}", 
                 local_peer.name, local_peer.id, local_peer.ip);
        
        tokio::spawn(async move {
            let multicast_target: SocketAddr = format!("{}:{}", MULTICAST_ADDR, DISCOVERY_PORT)
                .parse()
                .unwrap();
            let broadcast_target: SocketAddr = format!("{}:{}", BROADCAST_ADDR, DISCOVERY_PORT)
                .parse()
                .unwrap();

            println!("📢 Broadcast targets configured:");
            println!("  - Multicast: {}", multicast_target);
            println!("  - Broadcast: {}", broadcast_target);
            println!("🔄 Starting periodic broadcast (every 3 seconds)...\n");

            let mut broadcast_count = 0;
            loop {
                broadcast_count += 1;
                let msg = Message::Hello(local_peer.clone());
                if let Ok(data) = serde_json::to_vec(&msg) {
                    // Multicast send (best-effort)
                    match send_socket.send_to(&data, multicast_target) {
                        Ok(bytes) => {
                            if broadcast_count % 10 == 1 {  // Log every 10th broadcast
                                println!("📤 [{}] Sent {} bytes via MULTICAST to {}", 
                                    broadcast_count, bytes, multicast_target);
                            }
                        }
                        Err(e) => {
                            eprintln!("❌ Failed to send multicast: {}", e);
                        }
                    }

                    // Broadcast send (fallback, works on most emulators/NATs)
                    match send_socket.send_to(&data, broadcast_target) {
                        Ok(bytes) => {
                            if broadcast_count % 10 == 1 {  // Log every 10th broadcast
                                println!("📤 [{}] Sent {} bytes via BROADCAST to {}", 
                                    broadcast_count, bytes, broadcast_target);
                            }
                        }
                        Err(e) => {
                            eprintln!("❌ Failed to send broadcast: {}", e);
                        }
                    }
                }
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        });

        // --------------------------------------------------------------------------
        // 4. Start Listen Loop (Receiver)
        // --------------------------------------------------------------------------
        // Convert socket2::Socket to tokio::net::UdpSocket for async awaiting
        println!("\n👂 Step 5: Starting receive loop...");
        socket.set_nonblocking(true)?;
        let std_socket: std::net::UdpSocket = socket.into();
        let recv_socket = tokio::net::UdpSocket::from_std(std_socket)?;
        println!("✓ Receive socket ready");
        println!("✅ Discovery service fully initialized and running!\n");
        println!("========================================");
        println!("Waiting for incoming discovery packets...");
        println!("========================================\n");

        let mut buf = [0u8; 2048]; // 2KB buffer
        let mut packet_count = 0;

        loop {
            match recv_socket.recv_from(&mut buf).await {
                Ok((len, addr)) => {
                    packet_count += 1;
                    if packet_count % 10 == 1 {  // Log every 10th packet
                        println!("📥 [{}] Received {} bytes from {}", packet_count, len, addr);
                    }
                    
                    match serde_json::from_slice::<Message>(&buf[..len]) {
                        Ok(msg) => {
                            match msg {
                                Message::Hello(mut peer) => {
                                    // Ignore our own messages
                                    if peer.id != self.local_peer.id {
                                        // If the peer reports a generic IP (unlikely now), use the packet source
                                        if peer.ip == "0.0.0.0" || peer.ip == "127.0.0.1" || peer.ip.is_empty() {
                                            peer.ip = addr.ip().to_string();
                                        }

                                        println!("🎉 DISCOVERED PEER: {} ({}) from {}", peer.name, peer.id, peer.ip);
                                        let _ = peer_sender.send(peer).await;
                                    } else {
                                        if packet_count % 10 == 1 {
                                            println!("🔁 Ignoring own broadcast");
                                        }
                                    }
                                }
                            }
                        }
                        Err(parse_err) => {
                            if packet_count % 10 == 1 {
                                eprintln!("⚠ Received non-discovery packet from {}: {}", addr, parse_err);
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("❌ Error receiving packet: {}", e);
                }
            }
        }
    }
}
