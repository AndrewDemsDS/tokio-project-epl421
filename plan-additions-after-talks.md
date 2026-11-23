# Additions after talking to the professor

Written 2026-11-12, after Konstantinos spoke to the professor after class.

## What the professor asked for

- One or two slides as an **introduction to Rust**.
- Explain **what Tokio solves**. We already cover this (slides 2-4).
- Bring in ideas from **systems programming**. He named **`fork`** and **`dup`**.

## What we already have that counts as systems programming

Point these out on the slides, they cost nothing extra:

- Sockets are file descriptors.
- `TcpStream::try_clone()` is `dup()` underneath.
- Tokio is built on **epoll** (`epoll_create`, `epoll_ctl`, `epoll_wait`).
- The shutdown example and the chat server handle the **SIGINT** signal.

## New slides (about 3-4)

| Where in the deck | New slide | Suggested owner |
|---|---|---|
| After the title (slide 1) | Rust intro: ownership and borrowing, `Option`/`Result`, `match`, safe without a garbage collector (1-2 slides) | Andreas |
| Slide 2, the history (not a new slide) | Extend it to start from process per client (`fork`), then threads, epoll and Tokio. Optionally add the system calls and the cost per client of each | Andreas |
| Right before the Tokio echo (slide 13) | "The old way": the fork-per-client echo server, its code and output | Konstantinos |
| Same place | `dup`/`dup2`: `try_clone()` is `dup()`, and the `fork` + `dup2` trick that turns the socket into stdin/stdout (how `inetd` works). Warn that you must never `fork()` after starting the Tokio runtime | Konstantinos |

Message of the fork slides: fork per client works, is simple and isolates clients, but every
client costs a whole process and clients cannot easily talk to each other. Tokio keeps the simple
one-handler-per-client structure with tasks that cost a few hundred bytes.

## New program (1)

- [x] `examples/net/src/bin/fork_echo.rs`: fork-per-client echo server.
  - The parent accepts a client, calls `fork()`, closes its copy of the socket and goes back to
    accepting.
  - The child calls `dup2()` to put the socket on stdin and stdout, then copies stdin to stdout.
    It never touches the socket directly.
  - `SIGCHLD` is set to ignore so finished children are cleaned up (no zombies).
  - Run: `cargo run -p tokio-net --bin fork_echo`, test with `nc 127.0.0.1 8080`.
- It uses the `nix` crate for `fork`, `dup2` and `signal`. For now `nix` is listed directly in
  `examples/net/Cargo.toml`. The README rule is that dependencies go in
  `[workspace.dependencies]` in the root `Cargo.toml` on `main`, so move it there together.

## Slide count

The outline has 25 slides. With the additions it would be 28-30. The course page suggests 21-29,
so aim for about 28 by merging:

- Echo slides 13 and 14 into one (code and output side by side).
- Demo key-code slides 20 and 21 into one.

Keep the split at roughly 14-15 slides each so speaking time stays equal.

## To decide with Andreas

- [ ] Who takes the Rust intro, and adding fork to the history slide.
- [ ] Which slides to merge.
- [ ] Move `nix` into the root `Cargo.toml` on `main`.
- [ ] Update `docs/OUTLINE.md` on `main` with the new slides (and the slide 18 title: a
      `broadcast` shutdown channel, not `Notify`).

## Optional, only if there is time

- Add the fork server to the load test, so slide 23 compares processes vs threads vs Tokio tasks.
- `strace` output of the chat server showing `epoll_wait`, `accept4` and `epoll_ctl`.
- A variant where the child calls `exec` on `cat` after `dup2`, exactly like `inetd`.
