// Slide 11: sleep, timeout and interval.
use std::time::{Duration, Instant};
use tokio::time::{interval, sleep, timeout};

#[tokio::main]
async fn main() {
    // sleep: wait without blocking the thread
    let start = Instant::now();
    sleep(Duration::from_millis(300)).await;
    println!("slept for {} ms", start.elapsed().as_millis());

    // timeout: give up on something that takes too long
    let slow_work = sleep(Duration::from_secs(5));
    match timeout(Duration::from_millis(100), slow_work).await {
        Ok(_) => println!("finished in time"),
        Err(_) => println!("gave up after 100 ms"),
    }

    // interval: do something every 200 ms (the first tick is immediate)
    let mut ticker = interval(Duration::from_millis(200));
    let start = Instant::now();
    for _ in 0..5 {
        ticker.tick().await;
        println!("tick at {} ms", start.elapsed().as_millis());
    }
}
