# Notes: "Learning Async Rust With Entirely Too Many Web Servers"

Ibraheem Ahmed, 11 August 2023. https://ibraheem.ca/posts/too-many-web-servers/
Code: https://github.com/ibraheemdev/too-many-web-servers

The article builds an HTTP server about ten times. Each version fixes a problem in the one
before it, ending with Tokio. The sequence fits our "history / why async exists" slides, and the
early versions can serve as the blocking baseline that the email's comparison asks for.

The last third of the page (graceful shutdown, pinning, async/await, the Tokio server) was only
skimmed. Points from that part are marked (unverified) until someone reads them in full.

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
| 10 | Graceful (unverified) | `select`, timer, active-connection counter | Ctrl+C and a 30 s timeout become easy to express. Ownership across futures gets awkward. |
| 11 | Back to reality (unverified) | real `std::future::Future` with `Context`, `Poll`, `Pin` | `Pin` exists because generated state machines can borrow from themselves. `async`/`await` writes the state machine for you. |
| 12 | Tokio (unverified) | `#[tokio::main]`, `tokio::spawn`, `select!`, `tokio::time::sleep`, `Notify` | The same graceful server in a few lines. |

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
