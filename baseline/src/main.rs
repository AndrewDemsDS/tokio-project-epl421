// Thread-per-client chat server. Usage: thread-chat [address], default 127.0.0.1:8080.
//
// Ctrl+C simply kills the process: the standard library has no way to catch the signal,
// so clients are not told the server is shutting down. Tokio's version can (slide 23).

use std::net::TcpListener;

fn main() {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:8080".to_string());
    let listener = TcpListener::bind(&addr).expect("could not bind");
    println!("listening on {}", listener.local_addr().unwrap());
    thread_chat::run(listener);
}
