// Async TCP echo server: one Tokio task per client.
// Run: cargo run -p tokio-net --bin echo
// Test: nc 127.0.0.1 8080 (open several terminals at once)
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("listening on 127.0.0.1:8080");

    loop {
        let (mut socket, addr) = listener.accept().await?;
        println!("{addr} connected");

        tokio::spawn(async move {
            let mut buf = [0; 1024]; // 1024 bytes, all zero
            loop {
                let n = match socket.read(&mut buf).await {
                    Ok(0) | Err(_) => break, // 0 bytes = client closed
                    Ok(n) => n,
                };
                if socket.write_all(&buf[..n]).await.is_err() {
                    break;
                }
            }
            println!("{addr} disconnected");
        });
    }
}
