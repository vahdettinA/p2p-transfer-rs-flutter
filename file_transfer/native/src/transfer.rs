use anyhow::Result;
use std::path::PathBuf;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

pub struct TransferService {
    port: u16,
    save_path: PathBuf,
}

impl TransferService {
    pub fn new(port: u16, save_path: PathBuf) -> Self {
        Self { port, save_path }
    }

    pub async fn start_server(&self) -> Result<()> {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", self.port)).await?;
        println!("Transfer server listening on port {}", self.port);

        loop {
            match listener.accept().await {
                Ok((socket, addr)) => {
                    println!("Incoming connection from {}", addr);
                    let save_path = self.save_path.clone();
                    tokio::spawn(async move {
                        if let Err(e) = Self::handle_receive(socket, save_path).await {
                            eprintln!("Error handling receive: {}", e);
                        }
                    });
                }
                Err(e) => {
                    eprintln!("Error accepting connection: {}", e);
                }
            }
        }
    }

    async fn handle_receive(mut socket: TcpStream, save_path: PathBuf) -> Result<()> {
        // Read filename length (4 bytes)
        let mut len_buf = [0u8; 4];
        socket.read_exact(&mut len_buf).await?;
        let filename_len = u32::from_be_bytes(len_buf) as usize;

        // Read filename
        let mut filename_buf = vec![0u8; filename_len];
        socket.read_exact(&mut filename_buf).await?;
        let filename = String::from_utf8(filename_buf)?;

        // Read file size (8 bytes)
        let mut size_buf = [0u8; 8];
        socket.read_exact(&mut size_buf).await?;
        let file_size = u64::from_be_bytes(size_buf);

        println!("Receiving file: {} ({} bytes)", filename, file_size);

        // Create file
        let file_path = save_path.join(&filename);
        let mut file = File::create(&file_path).await?;

        // Read and write file data
        let mut remaining = file_size;
        let mut buffer = vec![0u8; 8192];

        while remaining > 0 {
            let to_read = std::cmp::min(remaining, buffer.len() as u64) as usize;
            let n = socket.read(&mut buffer[..to_read]).await?;
            if n == 0 {
                break;
            }
            file.write_all(&buffer[..n]).await?;
            remaining -= n as u64;
        }

        println!("File saved to: {:?}", file_path);
        Ok(())
    }

    pub async fn send_file(ip: String, port: u16, file_path: PathBuf) -> Result<()> {
        let mut socket = TcpStream::connect(format!("{}:{}", ip, port)).await?;

        // Open file
        let mut file = File::open(&file_path).await?;
        let metadata = file.metadata().await?;
        let file_size = metadata.len();

        // Get filename
        let filename = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        println!("Sending file: {} ({} bytes) to {}:{}", filename, file_size, ip, port);

        // Send filename length
        let filename_bytes = filename.as_bytes();
        socket.write_all(&(filename_bytes.len() as u32).to_be_bytes()).await?;

        // Send filename
        socket.write_all(filename_bytes).await?;

        // Send file size
        socket.write_all(&file_size.to_be_bytes()).await?;

        // Send file data
        let mut buffer = vec![0u8; 8192];
        loop {
            let n = file.read(&mut buffer).await?;
            if n == 0 {
                break;
            }
            socket.write_all(&buffer[..n]).await?;
        }

        println!("File sent successfully");
        Ok(())
    }
}
