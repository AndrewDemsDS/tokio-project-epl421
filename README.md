# Tokio: Asynchronous Systems Programming in Rust

EPL421 (University of Cyprus) group project, 2026, group G5: Andreas Demosthenous and
Konstantinos Theofilou.

A TCP chat server built with Tokio that serves many clients, compared against a
thread-per-client server, plus a 25 minute presentation in Greek.

## Layout

| Path | What | Owner |
|---|---|---|
| `examples/basics/` | Feature examples part 1: async/await, runtime, tasks, timers, `spawn_blocking` | Andreas |
| `baseline/` | Thread-per-client chat server (no async) | Andreas |
| `loadtest/` | Opens N clients against either server and measures it | Andreas |
| `scripts/` | `install.sh`, `run.sh`, `package.sh` for the submission zip | Andreas |
| `examples/net/` | Feature examples part 2: `tokio::net`, channels, `select!`, shutdown | Konstantinos |
| `chat-server/` | The Tokio chat server demo | Konstantinos |
| `slides/` | One .pptx per person, joined at the end | both |
| `PROTOCOL.md` | The chat protocol both servers and the load tester follow | shared |
| `docs/OUTLINE.md` | Slide by slide plan with owners | shared |
| `REQUIREMENTS.md` | What the course asks for | shared |
| `resources/` | Source notes per slide group, bibliography | shared |
| `reference/` | Course template deck, course page snapshot, reading notes | shared |

## Who does what

- Andreas: [tasks/andreas.md](tasks/andreas.md), branch `andreas/basics-baseline`
- Konstantinos: [tasks/konstantinos.md](tasks/konstantinos.md), branch
  `konstantinos/net-chat-server`

## How we work

1. Work on your own branch and only touch the folders you own.
2. Shared files (root `Cargo.toml`, `PROTOCOL.md`, `docs/OUTLINE.md`, `REQUIREMENTS.md`) change
   only on `main`, after we both agree. Pull `main` into your branch when they change.
3. Add dependencies to `[workspace.dependencies]` in the root `Cargo.toml` (on `main`), then use
   `dep = { workspace = true }` in your crate.
4. Before opening a pull request: `cargo fmt`, `cargo clippy --workspace`, `cargo build
   --workspace`.
5. When both branches are done we merge them into `main`, take the measurements, join the
   slides, and build the zip.

## Build

```sh
cargo build --workspace
cargo run -p chat-server
nc 127.0.0.1 8080
```

## AI assistance

This project was prepared with AI assistance.
