// select!: wait on several things at once, run whichever finishes first.
// Here: a message from a channel vs a 2 second idle timeout.
// Run: cargo run -p tokio-net --bin select
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(8);

    tokio::spawn(async move {
        for (delay_ms, msg) in [(500, "first"), (1000, "second"), (4000, "too late")] {
            sleep(Duration::from_millis(delay_ms)).await;
            if tx.send(msg).await.is_err() {
                return; // receiver gave up
            }
        }
    });

    loop {
        tokio::select! {
            Some(msg) = rx.recv() => println!("got {msg}"),
            _ = sleep(Duration::from_secs(2)) => {
                println!("no message for 2s, giving up");
                break;
            }
        }
    }
}
