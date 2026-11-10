# Alternatives (slide 2) and async vs threads (slides 3-4, 23)

Read on 2026-11-10.

## Other ways to do the same thing

| Option | Status | One line | Source |
|---|---|---|---|
| Plain OS threads | part of Rust std | one thread per client. Simple, more memory per client | our baseline |
| async-std | discontinued, README says "use smol instead" | was "async version of std" | https://github.com/async-rs/async-std |
| smol | active | small runtime made of small crates | https://github.com/smol-rs/smol |
| glommio | active, Linux only | one thread per core, io_uring | https://github.com/DataDog/glommio |
| monoio | active | one thread per core, io_uring/epoll | https://github.com/bytedance/monoio |
| mio | active | the low-level layer under Tokio (epoll, kqueue, IOCP) | https://github.com/tokio-rs/mio |

The outline still names async-std as an alternative. Present it as "used to be the main
alternative, now discontinued".

## Async vs threads, in simple words

From the async book intro (https://rust-lang.github.io/async-book/) and the Tokio tutorial:

- Async switches between tasks inside your program, so the OS is not involved and switching is
  fast.
- A task costs far less memory than a thread (Tokio: 64 bytes per task).
- Good when there are many connections that mostly wait.
- Bad for heavy CPU work, and blocking calls inside async code freeze other tasks.
- Async Rust still has rough edges. The book names streams, async in traits, and async cleanup.

From "too many web servers" (`reference/too-many-web-servers.md`): threads are cheaper than
their reputation. Their weak spot is control: you can't cancel a blocked thread, and "wait for
data OR a timeout OR Ctrl+C" is hard. `select!` makes that easy.
