// Graceful shutdown: on Ctrl+C, tell every worker to stop and wait for them.
// Run: cargo run -p tokio-net --bin shutdown   (then press Ctrl+C)
use tokio::sync::broadcast;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let (shutdown_tx, _) = broadcast::channel::<()>(1);
    let mut workers = Vec::new();

    for id in 1..=3 {
        let mut shutdown = shutdown_tx.subscribe(); // each worker listens for "stop"
        let worker = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = sleep(Duration::from_secs(1)) => println!("worker {id}: working"),
                    _ = shutdown.recv() => {
                        println!("worker {id}: stopping");
                        break;
                    }
                }
            }
        });
        workers.push(worker);
    }

    tokio::signal::ctrl_c()
        .await
        .expect("failed to listen for Ctrl+C");
    println!("Ctrl+C received, telling workers to stop");
    shutdown_tx.send(()).unwrap();

    for worker in workers {
        worker.await.unwrap(); // wait until this worker has finished
    }
    println!("all workers stopped, bye");
}
