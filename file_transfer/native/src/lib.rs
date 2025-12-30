mod frb_generated; /* AUTO INJECTED BY flutter_rust_bridge. This line may not be accurate, and you can change it according to your needs. */
pub mod discovery;
pub mod model;
pub mod transfer;
pub mod api;

use crate::discovery::DiscoveryService;
use crate::model::Peer;
use crate::transfer::TransferService;
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::runtime::Runtime;

// Global state to hold our services
static RUNTIME: Lazy<Runtime> = Lazy::new(|| Runtime::new().unwrap());

// A simple way to expose discovered peers to Flutter (polling or stream)
// For polling approach:
static PEERS: Lazy<Arc<Mutex<HashMap<String, Peer>>>> = Lazy::new(|| Arc::new(Mutex::new(HashMap::new())));

/// Get the local IP address - tries multiple methods for reliability on mobile
fn get_local_ip() -> String {
    // Method 1: Try connecting to a public DNS to determine which interface to use
    // This is the MOST reliable method as it uses the OS routing table.
    // It determines which IP is used to reach the internet (usually Wi-Fi).
    use std::net::UdpSocket;
    if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
        // Connect to Google DNS (doesn't actually send data, just determines routing)
        if socket.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = socket.local_addr() {
                let ip_str = addr.ip().to_string();
                if !ip_str.starts_with("127.") && ip_str != "0.0.0.0" {
                    println!("✓ Found local IP via routing (preferred): {}", ip_str);
                    return ip_str;
                }
            }
        }
    }

    // Method 2: Try local-ip-address crate
    // Good fallback, but sometimes picks VPN or virtual interfaces.
    if let Ok(ip) = local_ip_address::local_ip() {
        let ip_str = ip.to_string();
        // Validate it's not a loopback or unspecified address
        if !ip_str.starts_with("127.") && ip_str != "0.0.0.0" {
            println!("✓ Found local IP via local_ip_address: {}", ip_str);
            return ip_str;
        }
    }
    
    // Method 3: Fallback - use all network interfaces and pick first valid one
    use std::net::IpAddr;
    if let Ok(addrs) = local_ip_address::list_afinet_netifas() {
        for (name, ip) in addrs {
            if let IpAddr::V4(ipv4) = ip {
                let ip_str = ipv4.to_string();
                // Skip loopback, link-local, and unspecified
                // Also try to skip common docker/virtual interfaces if possible, but basic check for now
                if !ip_str.starts_with("127.") 
                    && !ip_str.starts_with("169.254.") 
                    && ip_str != "0.0.0.0" {
                    println!("✓ Found local IP via interface scan {}: {}", name, ip_str);
                    return ip_str;
                }
            }
        }
    }
    
    println!("⚠ WARNING: Could not determine local IP, using 0.0.0.0");
    "0.0.0.0".to_string()
}

pub fn init_app(download_path: String, nickname: String) -> String {
    let rt = &*RUNTIME;
    
    // Get actual local IP
    let local_ip = get_local_ip();
    
    println!("🚀 Initializing app with IP: {} and name: {}", local_ip, nickname);
    
    // Create peer with actual device name and IP
    let local_peer = Peer {
        id: uuid::Uuid::new_v4().to_string(),
        name: nickname.clone(),
        ip: local_ip.clone(),
        port: 8888,
    };
    
    println!("📱 Local peer created: {} ({}) at {}", local_peer.name, local_peer.id, local_peer.ip);
    
    // Start Discovery with dynamic peer info
    let (tx, mut rx) = tokio::sync::mpsc::channel(32);
    
    let discovery_service = DiscoveryService::new(local_peer);
    
    // Start the discovery service in its own task
    rt.spawn(async move {
        println!("🔍 Starting discovery service...");
        if let Err(e) = discovery_service.start(tx).await {
            eprintln!("❌ CRITICAL DISCOVERY ERROR: {:?}", e);
        }
    });
    
    // Start peer collection in a separate task
    rt.spawn(async move {
        println!("👂 Listening for discovered peers...");
        while let Some(peer) = rx.recv().await {
            println!("✅ Received peer from discovery: {} ({}) at {}", peer.name, peer.id, peer.ip);
            if let Ok(mut peers) = PEERS.lock() {
                peers.insert(peer.id.clone(), peer);
                println!("📊 Total peers discovered: {}", peers.len());
            }
        }
    });

    // Start Transfer Server
    let save_path = PathBuf::from(download_path);
    rt.spawn(async move {
        if !save_path.exists() {
             let _ = std::fs::create_dir_all(&save_path);
        }
        println!("📂 Starting transfer server on port 8888...");
        let transfer = TransferService::new(8888, save_path);
        let _ = transfer.start_server().await;
    });

    format!("Initialized with IP: {} and name: {}", local_ip, nickname)
}

pub fn get_active_peers() -> Vec<Peer> {
    if let Ok(guard) = PEERS.lock() {
        let peers: Vec<Peer> = guard.values().cloned().collect();
        if !peers.is_empty() {
            println!("📋 Returning {} active peers", peers.len());
        }
        peers
    } else {
        vec![]
    }
}

pub fn send_file_to_peer(ip: String, file_path: String) -> String {
    let rt = &*RUNTIME;
    let res = rt.block_on(async {
        TransferService::send_file(ip, 8888, PathBuf::from(file_path)).await
    });
    
    match res {
        Ok(_) => "Success".to_string(),
        Err(e) => format!("Error: {}", e),
    }
}

/// Get debug information about the current state
pub fn get_debug_info() -> String {
    let local_ip = get_local_ip();
    let peer_count = if let Ok(guard) = PEERS.lock() {
        guard.len()
    } else {
        0
    };
    
    format!(
        "Local IP: {}\nPeers Discovered: {}\nDiscovery Port: 8888\nTransfer Port: 8888",
        local_ip, peer_count
    )
}
