// mpsc: many producer tasks send into one channel, one consumer reads them all.
// Run: cargo run -p tokio-net --bin mpsc
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<String>(32);

    for id in 1..=3 {
        let tx = tx.clone(); // each producer gets its own sender
        tokio::spawn(async move {
            tx.send(format!("hello from producer {id}")).await.unwrap();
        });
    }
    drop(tx); // drop the original, so rx ends once every producer is done

    while let Some(msg) = rx.recv().await {
        println!("consumer got: {msg}");
    }
    println!("all producers finished, channel closed");
}
