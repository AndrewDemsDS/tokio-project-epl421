// Slide 10: 10,000 Tokio tasks vs 10,000 OS threads, each waiting 1 second.
// Run: cargo run --release -p tokio-basics --bin tasks_vs_threads -- tasks
//      cargo run --release -p tokio-basics --bin tasks_vs_threads -- threads
use std::time::{Duration, Instant};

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
        let one_second = || std::thread::sleep(Duration::from_secs(1));
        let handles: Vec<_> = (0..10_000)
            .map(|_| std::thread::spawn(one_second))
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }
    } else {
        let one_second = || tokio::time::sleep(Duration::from_secs(1));
        let handles: Vec<_> =
            (0..10_000).map(|_| tokio::spawn(one_second())).collect();
        for handle in handles {
            handle.await.unwrap();
        }
    }

    let ms = start.elapsed().as_millis();
    println!(
        "10,000 {mode}: {ms} ms, peak memory {} kB",
        peak_memory_kb()
    );
}
