// broadcast: one sender, every receiver gets every message.
// A receiver that falls too far behind gets RecvError::Lagged and skips ahead.
// Run: cargo run -p tokio-net --bin broadcast
use tokio::sync::broadcast::{self, error::RecvError};

#[tokio::main]
async fn main() {
    let (tx, mut fast) = broadcast::channel::<String>(2); // holds at most 2 messages
    let mut slow = tx.subscribe();

    for i in 1..=5 {
        tx.send(format!("msg {i}")).unwrap();
        println!("fast got {}", fast.recv().await.unwrap()); // keeps up
    }
    drop(tx); // no more senders: receivers see Closed after the last message

    loop {
        match slow.recv().await {
            Ok(msg) => println!("slow got {msg}"),
            Err(RecvError::Lagged(n)) => println!("slow lagged, skipped {n} messages"),
            Err(RecvError::Closed) => break,
        }
    }
}
