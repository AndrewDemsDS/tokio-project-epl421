// 10,000 Tokio tasks vs 10,000 OS threads, each waiting 1 second.
// Run: cargo run --release -p tokio-basics --bin tasks_vs_threads
//      (add `-- threads` for the thread version)
use std::thread;
use std::time::{Duration, Instant};

const ONE_SECOND: Duration = Duration::from_secs(1);

/// Highest memory use of this process so far, in kB (Linux only).
fn peak_memory_kb() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|l| l.starts_with("VmHWM")).unwrap();
    line.split_whitespace().nth(1).unwrap().to_string()
}

#[tokio::main]
async fn main() {
    let mode = std::env::args().nth(1).unwrap_or("tasks".to_string());
    let start = Instant::now();

    if mode == "threads" {
        // Plain blocking threads on purpose: no Tokio tasks run here.
        let mut handles = Vec::new();
        for _ in 0..10_000 {
            handles.push(thread::spawn(|| thread::sleep(ONE_SECOND)));
        }
        for handle in handles {
            handle.join().unwrap();
        }
    } else {
        let mut handles = Vec::new();
        for _ in 0..10_000 {
            handles.push(tokio::spawn(tokio::time::sleep(ONE_SECOND)));
        }
        for handle in handles {
            handle.await.unwrap();
        }
    }

    let ms = start.elapsed().as_millis();
    let kb = peak_memory_kb();
    println!("10,000 {mode}: {ms} ms, peak memory {kb} kB");
}
