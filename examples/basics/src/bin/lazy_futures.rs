// Slide 7: a future does nothing until it is awaited.
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn say_world() {
    println!("world");
}

async fn work(name: &str) {
    sleep(Duration::from_millis(500)).await;
    println!("  {name} done");
}

#[tokio::main]
async fn main() {
    let op = say_world(); // nothing is printed yet
    println!("hello");
    op.await; // now say_world runs

    let start = Instant::now();
    work("a").await;
    work("b").await;
    println!("one after the other: {} ms", start.elapsed().as_millis());

    let start = Instant::now();
    tokio::join!(work("a"), work("b"));
    println!("both at once:        {} ms", start.elapsed().as_millis());
}
