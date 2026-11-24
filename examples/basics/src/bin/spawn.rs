// tokio::spawn starts a task.
// Awaiting its JoinHandle gives back the result.

#[tokio::main]
async fn main() {
    let mut handles = Vec::new();
    for n in 1..=3u64 {
        handles.push(tokio::spawn(async move { n * n }));
    }
    for handle in handles {
        println!("result: {}", handle.await.unwrap());
    }

    // A panic in a task does not crash the program.
    let bad = tokio::spawn(async { panic!("boom") });
    match bad.await {
        Ok(()) => println!("the task finished"),
        Err(e) => println!("the task failed: {e}"),
    }
}
