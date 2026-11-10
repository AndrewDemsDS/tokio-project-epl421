# Tokio history (slide 2)

Every fact below has its source next to it. Read on 2026-11-10.

## Timeline

| When | What | Source |
|---|---|---|
| Aug 2016 | Carl Lerche announces Tokio | Wikipedia (cites Lerche's Medium post, which we could not open) |
| 10 Jan 2017 | Tokio 0.1, "beta quality", built on futures. Signed by Carl Lerche, Alex Crichton, Aaron Turon | https://tokio.rs/blog/2017-01-tokio-0-1 |
| 7 Nov 2019 | `async`/`await` becomes stable in Rust 1.39 | https://blog.rust-lang.org/2019/11/07/Async-await-stable/ |
| 26 Nov 2019 | Tokio 0.2, rewritten around `async`/`await`, new scheduler | https://tokio.rs/blog/2019-11-tokio-0-2 |
| 15 Oct 2020 | Tokio 0.3, the 1.0 beta | https://tokio.rs/blog/2020-10-tokio-0-3 |
| 23 Dec 2020 | Tokio 1.0. Promise: 1.x maintained at least 5 years, no plans for 2.0 | https://tokio.rs/blog/2020-12-tokio-1-0 |
| 21 Oct 2026 | Latest release 1.54.1 | https://github.com/tokio-rs/tokio, Wikipedia |

## Short facts

- Name: "Tokyo" + "mio" (Wikipedia).
- Built on mio, a small crate over the OS event APIs: epoll (Linux), kqueue (BSD/macOS),
  IOCP (Windows). The Tokio README says mio "powers tokio". https://github.com/tokio-rs/tokio
- What is inside: a multi-threaded work-stealing scheduler, a reactor on the OS event queue,
  async TCP/UDP, timers, sync tools (channels, locks), a thread pool for blocking work.
- Platforms: Linux, Windows, macOS, FreeBSD, WebAssembly (Wikipedia).
- License: MIT.
- Releases: about one minor release a month. Minimum Rust version today: 1.85.
- Who uses it: Discord ("reduce tail latencies 5x"), AWS Lambda, Fly.io (Tokio 1.0 post).
  Deno runs on Tokio (Wikipedia).

## Could not confirm

- The text of the original August 2016 announcement (Medium blocked us).
