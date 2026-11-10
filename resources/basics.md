# Tokio basics (Andreas, slides 3-12)

From the Tokio tutorial and docs.rs (tokio 1.54.1), read on 2026-11-10. Short code below is from
the Tokio docs (MIT license).

## Install (slide 5)

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

`full` turns everything on. That is what the tutorial uses and is fine for us.

## When to use it, when not (slides 3-4)

Good for: lots of network connections that spend most of their time waiting.
https://tokio.rs/tokio/tutorial

The tutorial itself lists when NOT to use Tokio:

1. Heavy CPU work. Use rayon or threads.
2. Reading lots of files. The OS has no real async file API, so a thread pool is just as good.
3. A single web request. A blocking library is simpler.

## Futures are lazy (slide 7)

Calling an `async fn` does nothing. It only runs when you `.await` it.
https://tokio.rs/tokio/tutorial/hello-tokio

```rust
let op = say_world();   // nothing printed yet
println!("hello");
op.await;               // now "world" is printed
```

`#[tokio::main]` just builds a runtime and runs `main` on it:

```rust
fn main() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async { println!("hello"); })
}
```

## The runtime (slide 8)

https://docs.rs/tokio/latest/tokio/runtime/index.html

- `multi_thread` (default): one worker thread per CPU core, idle threads steal work.
- `current_thread`: everything on one thread.
- `#[tokio::main(flavor = "current_thread")]` picks the second one.

## Tasks (slides 9-10)

https://tokio.rs/tokio/tutorial/spawning

- A task is a lightweight "green thread". `tokio::spawn` starts one and returns a `JoinHandle`.
- A task needs only one allocation and 64 bytes. You can spawn thousands or millions.
- The task must own its data: use `async move`, or share with `Arc`.
- `handle.await` gives `Err(JoinError)` if the task panicked.

```rust
let handle = tokio::spawn(async { "return value" });
let out = handle.await.unwrap();
```

## Timers (slide 11)

https://docs.rs/tokio/latest/tokio/time/index.html

- `sleep(d)`: wait without blocking the thread.
- `timeout(d, fut)`: `Err(Elapsed)` if `fut` takes too long.
- `interval(d)`: ticks every `d`. The first tick fires at once.

## Do not block the runtime (slide 12)

https://docs.rs/tokio/latest/tokio/task/index.html

- Tasks only give up the thread at an `.await`. A blocking call like `std::thread::sleep` freezes
  every other task on that thread.
- `spawn_blocking(|| ...)` runs blocking code on a separate thread pool.

```rust
let result = tokio::task::spawn_blocking(|| "blocking completed").await?;
```
