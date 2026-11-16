// Slide 12: a blocking call freezes the runtime. spawn_blocking moves it to another thread.
use std::time::{Duration, Instant};

// One thread only, so the problem is easy to see.
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let start = Instant::now();
    tokio::spawn(async move {
        loop {
            println!("  tick {:>4} ms", start.elapsed().as_millis());
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    });
    tokio::time::sleep(Duration::from_millis(500)).await;

    println!("std::thread::sleep(1 s) in async code:");
    std::thread::sleep(Duration::from_secs(1)); // the ticker cannot run

    tokio::time::sleep(Duration::from_millis(500)).await;
    println!("the same sleep inside spawn_blocking:");
    tokio::task::spawn_blocking(|| {
        std::thread::sleep(Duration::from_secs(1))
    })
    .await
    .unwrap();
}
