# Presentation outline

25 minutes, in Greek, about 12 minutes each (the course requires equal speaking time). The slide
budget follows the course page, see `REQUIREMENTS.md`.

Every feature slide follows the course format: the idea, a short program, and its real output.
Code on slides must come from code that runs in this repo.

| # | Slide | Owner | Code it comes from |
|---|---|---|---|
| 1 | Title: topic, G5, both names, Fall 2026 | Andreas | |
| 2 | History: blocking, threads, epoll, futures, async/await, Tokio (dates, authors, platforms) and alternatives (async-std, smol, plain threads) | Andreas | |
| 3 | Advantages | Andreas | |
| 4 | Disadvantages, and when Tokio is overkill | Andreas | |
| 5 | Installation: rustup, `cargo new`, adding tokio | Andreas | |
| 6 | Hello world with `#[tokio::main]`, build and run, output | Andreas | `examples/basics` |
| 7 | `async`/`await` and futures: nothing runs until awaited | Andreas | `examples/basics` |
| 8 | The runtime: multi-thread vs current-thread | Andreas | `examples/basics` |
| 9 | `tokio::spawn` and `JoinHandle` | Andreas | `examples/basics` |
| 10 | Tasks vs threads: spawn 10,000 of each, time and memory | Andreas | `examples/basics` |
| 11 | Timers: `sleep`, `timeout`, `interval` | Andreas | `examples/basics` |
| 12 | `spawn_blocking`: what blocking does to the runtime | Andreas | `examples/basics` |
| 13 | `tokio::net`: async TCP echo server (code) | Konstantinos | `examples/net` |
| 14 | Echo server output with several `nc` clients | Konstantinos | `examples/net` |
| 15 | Channels: `mpsc` | Konstantinos | `examples/net` |
| 16 | Channels: `broadcast` | Konstantinos | `examples/net` |
| 17 | `select!` | Konstantinos | `examples/net` |
| 18 | Graceful shutdown: `ctrl_c` and `Notify` | Konstantinos | `examples/net` |
| 19 | Demo: what it does, architecture (one task per client plus broadcast) | Konstantinos | `chat-server` |
| 20 | Demo: key code, accept loop and client task | Konstantinos | `chat-server` |
| 21 | Demo: key code, broadcast and shutdown | Konstantinos | `chat-server` |
| 22 | Demo: screenshots, plus what was easy or hard, lines of code, time spent | Konstantinos | `chat-server` |
| 23 | Comparison: Tokio vs thread-per-client (clients, threads, memory, latency) | Andreas presents, data from `loadtest` | `baseline`, `loadtest` |
| 24 | Conclusions (3-4 points) | Konstantinos | |
| 25 | Bibliography | Konstantinos | |
| | Live demo between slides 22 and 23 | Konstantinos runs it, Andreas runs the load test | |

Andreas: slides 1-12 and 23. Konstantinos: slides 13-22, 24, 25 and the live demo.
