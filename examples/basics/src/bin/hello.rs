// Slide 6: the smallest Tokio program.
// #[tokio::main] starts the Tokio runtime and runs `main` on it.

#[tokio::main]
async fn main() {
    println!("Hello from Tokio!");
}
