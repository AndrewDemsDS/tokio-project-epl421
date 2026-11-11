// Graceful shutdown: on Ctrl+C, tell every worker to stop and wait for them.
// Run: cargo run -p tokio-net --bin shutdown   (then press Ctrl+C)
use tokio::sync::broadcast;
use tokio::time::{interval, Duration};

#[tokio::main]
async fn main() {
    let (shutdown_tx, _) = broadcast::channel::<()>(1);
    let mut workers = Vec::new();

    for id in 1..=3u64 {
        let mut shutdown = shutdown_tx.subscribe();
        workers.push(tokio::spawn(async move {
            let mut tick = interval(Duration::from_millis(500 * id));
            loop {
                tokio::select! {
                    _ = tick.tick() => println!("worker {id}: working"),
                    _ = shutdown.recv() => {
                        println!("worker {id}: cleaning up");
                        break;
                    }
                }
            }
        }));
    }

    tokio::signal::ctrl_c()
        .await
        .expect("failed to listen for Ctrl+C");
    println!("Ctrl+C received, telling workers to stop");
    shutdown_tx.send(()).unwrap();

    for w in workers {
        w.await.unwrap();
    }
    println!("all workers stopped, bye");
}
