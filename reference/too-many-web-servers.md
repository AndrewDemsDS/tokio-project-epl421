# Notes: "Learning Async Rust With Entirely Too Many Web Servers"

Ibraheem Ahmed, 11 August 2023. https://ibraheem.ca/posts/too-many-web-servers/
Code: https://github.com/ibraheemdev/too-many-web-servers

The article builds an HTTP server about ten times. Each version fixes a problem in the one
before it, ending with Tokio. The sequence fits our "history / why async exists" slides, and the
early versions can serve as the blocking baseline that the email's comparison asks for.

Rows 10 and 12 are checked against the repo code (`src/bin/graceful.rs`, `src/bin/tokio.rs`).
Row 11 (pinning) is prose only and was skimmed, so it is still marked (unverified). The repo has
no license: link to it, and write our own code instead of copying it into the submission zip.

## The progression

| # | Version | Primitives | What it shows |
|---|---|---|---|
| 1 | Simple | `std::net::TcpListener`, sequential `accept` | One connection at a time. `read`/`write` can be partial, so you loop. |
| 2 | Multithreaded | `std::thread::spawn` per connection | The server is I/O bound, so threads help. Hard to cancel a blocked thread or wait on "request OR timeout OR Ctrl+C". |
| 3 | Non-blocking | `set_nonblocking(true)`, `WouldBlock`, per-connection state enum | The program gets control back, but spinning on `WouldBlock` burns CPU and the loop turns into hand-written state machines. |
| 4 | Multiplexed | Linux `epoll` (the `epoll` crate) | The kernel reports which fds are ready, so no wasted syscalls (example: 10k connections, 500 ready). Still one core. |
| 5 | Futures | Custom `Future::poll(&mut self, Waker)`, `Waker` as a callback | A task is a value you can resume. The waker decouples tasks from epoll. |
| 6 | Reactor | thread-local epoll fd + `HashMap<RawFd, Waker>` | A background service drives epoll and wakes the right task. |
| 7 | Scheduler | run queue of `Arc<Mutex<dyn Future>>` | Scheduler plus reactor make a runtime. Tasks are polled only when woken. |
| 8 | Async server | `Main` and `Handler` tasks as enum state machines | Each connection owns its state. Spawning a task looks like spawning a thread. |
| 9 | Functional | `poll_fn`, `chain` combinator | The boilerplate state machines collapse into closures and combinators. |
| 10 | Graceful | hand-written `spawn_blocking`, `select`, `Counter` with `wait_for_zero`, `signal-hook` for SIGINT | On Ctrl+C it stops accepting, then waits for active connections to finish or 30 s, whichever comes first. The connection is shared through `Arc` across futures. |
| 11 | Back to reality (unverified) | real `std::future::Future` with `Context`, `Poll`, `Pin` | `Pin` exists because generated state machines can borrow from themselves. `async`/`await` writes the state machine for you. |
| 12 | Tokio | `#[tokio::main]`, `tokio::net`, `tokio::spawn`, `select!`, `tokio::signal::ctrl_c`, `tokio::time::sleep`, `Notify`, `AtomicUsize` | The same graceful server in 109 lines, against 465 for the hand-built runtime version. |

## Code size per version (repo, `src/bin/`)

simple 73, multithreaded 75, non_blocking 130, multiplexed 164, asynchronous 275, functional 319,
graceful 465, tokio 109 lines. A good slide: the hand-built async server grows to 465 lines, and
Tokio brings it back to near the size of the blocking one.

The Tokio version's shutdown logic, in outline: a `select!` loop races `listener.accept()` against
`ctrl_c()`. Each spawned connection task bumps an atomic counter and calls `notify_one()` when the
last one finishes. On Ctrl+C, a second `select!` waits for that notification or a 30 s
`sleep`. The same pattern fits our chat server (stop accepting, tell clients, drain, exit).

## Claims useful for the pros/cons slides

- Threads are cheaper than their reputation. The author says modern servers handle tens of
  thousands of threads.
- Threads fall short on control: you cannot force-cancel a thread, and waiting on
  several events at once is awkward with blocking I/O.
- Async gives back control over scheduling, cancellation and composition (`select`, timeouts).
  The cost is complexity: state machines, pinning, ownership across tasks.
- The article gives no benchmark numbers, so if we want numbers we have to measure them
  ourselves.

## How we could use it

- History slide: blocking, then threads, then epoll, then futures, then async/await, then Tokio.
- Code slides: short snippets from versions 1, 2 and 4 next to the Tokio version, to show how much
  the runtime hides.
- Demo comparison: a thread-per-client chat server against the Tokio one (connection count,
  memory, behavior on Ctrl+C).
- Bibliography: cite the article and the repo.
