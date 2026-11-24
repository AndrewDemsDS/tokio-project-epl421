// The same four tasks on the two kinds of Tokio runtime.
use std::time::{Duration, Instant};
use tokio::runtime::{Builder, Runtime};

async fn task(n: u32) {
    // Pretend to do 100 ms of work.
    std::thread::sleep(Duration::from_millis(100));
    println!("  task {n} ran on {:?}", std::thread::current().id());
}

fn run_four_tasks(runtime: Runtime) {
    let start = Instant::now();
    runtime.block_on(async {
        let mut handles = Vec::new();
        for n in 1..=4 {
            handles.push(tokio::spawn(task(n)));
        }
        for handle in handles {
            handle.await.unwrap();
        }
    });
    println!("  all done in {} ms", start.elapsed().as_millis());
}

fn main() {
    println!("multi_thread (one worker per CPU core):");
    run_four_tasks(Builder::new_multi_thread().build().unwrap());

    println!("current_thread (one thread):");
    run_four_tasks(Builder::new_current_thread().build().unwrap());
}
