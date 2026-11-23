# Presentation outline

25 minutes, in Greek, with equal speaking time for both members (the course requires it).
The deck is `slides/epl421-g5-tokio.pptx`, 41 slides.

Every feature slide follows the course format: the idea, a short program, and its real output.
Code on slides must come from code that runs in this repo.

| # | Slide | Code it comes from |
|---|---|---|
| 1 | Title: topic, G5, both names, Fall 2026 | |
| 2 | Roadmap: the five parts of the talk | |
| 3 | The problem: many clients, a simple server serves one at a time | |
| 4 | Solution 1: one process per client (`fork`) | |
| 5 | Solution 2: one thread per client | |
| 6 | Solution 3: an event loop with `epoll` | |
| 7 | Tokio's solution: many tasks on a few threads, reactor on `epoll` | |
| 8 | Why Tokio: fork vs threads vs epoll vs Tokio table | |
| 9 | History: 2016 announcement to Tokio 1.x, platforms (mio) | |
| 10 | Alternatives: std threads, async-std, smol, glommio/monoio | |
| 11 | Advantages and disadvantages, and when Tokio is overkill | |
| 12 | The Rust language | |
| 13 | How to read Rust: syntax from our own programs | `examples/basics`, `examples/net` |
| 14 | Ownership, `Option` and `Result` | `examples/basics/src/bin/rust_basics.rs` |
| 15 | Installation and hello world | `examples/basics/src/bin/hello.rs` |
| 16 | Futures: nothing runs before `.await`, sequential vs `join!` | `examples/basics/src/bin/lazy_futures.rs` |
| 17 | Inside: `poll`, waker and `epoll` | |
| 18 | The runtime: `multi_thread` vs `current_thread` | `examples/basics/src/bin/runtimes.rs` |
| 19 | Tasks with `tokio::spawn` and `JoinHandle` | `examples/basics/src/bin/spawn.rs` |
| 20 | 10,000 tasks vs 10,000 threads: memory | `examples/basics/src/bin/tasks_vs_threads.rs` |
| 21 | Timers: `sleep`, `timeout`, `interval` | `examples/basics/src/bin/timers.rs` |
| 22 | Don't block the runtime: `spawn_blocking` | `examples/basics/src/bin/blocking.rs` |
| 23 | Divider: networking with Tokio | |
| 24 | The old way: fork per client, `dup2`, never fork after the runtime starts | `examples/net/src/bin/fork_echo.rs` |
| 25 | `tokio::net`: TCP echo server, code and `nc` output | `examples/net/src/bin/echo.rs` |
| 26 | Channels: `mpsc` | `examples/net/src/bin/mpsc.rs` |
| 27 | Channels: `broadcast` and `RecvError::Lagged` | `examples/net/src/bin/broadcast.rs` |
| 28 | `select!`: whichever finishes first | `examples/net/src/bin/select.rs` |
| 29 | Graceful shutdown: `ctrl_c` and a `broadcast` shutdown channel | `examples/net/src/bin/shutdown.rs` |
| 30 | Chat server: the protocol | `PROTOCOL.md` |
| 31 | Chat server: architecture (one task per client, shared state) | `chat-server` |
| 32 | Chat server: accept loop and shutdown | `chat-server/src/main.rs` |
| 33 | Chat server: the client task | `chat-server/src/main.rs` |
| 34 | Shared state: `Mutex` and `.await` (`/nick`) | `chat-server/src/main.rs` |
| 35 | Chat server: three clients (also the backup if the live demo fails) | `chat-server` |
| 36 | Chat server: our experience (lines of code, time spent, easy and hard) | |
| 37 | Live demo: chat server with 3 `nc` clients, then the load test | `chat-server/DEMO.md`, `loadtest` |
| 38 | Comparison: Tokio vs thread per client at 10,000 clients | `baseline`, `loadtest`, `docs/results/` |
| 39 | Conclusions (4 points) | |
| 40 | Bibliography | |
| 41 | Thanks and questions | |
