# Tokio: Asynchronous Systems Programming in Rust

EPL421 (University of Cyprus) group project, 2026, group G5: Andreas Demosthenous and
Konstantinos Theofilou.

A TCP chat server built with Tokio that serves many clients, compared against a
thread-per-client server, plus a 25 minute presentation in Greek.

## Quick start

Tested on Ubuntu 24.04. `install.sh` installs Rust 1.85+ with rustup if it is missing or too
old, then builds every program in release mode.

```sh
scripts/install.sh
scripts/run.sh                       # lists every program
scripts/run.sh hello                 # any slide example by name
scripts/run.sh chat-server           # Tokio chat server on 127.0.0.1:8080
nc 127.0.0.1 8080                    # connect as a chat client (one per terminal)
scripts/run.sh thread-chat           # thread-per-client server, same protocol
scripts/run.sh loadtest 127.0.0.1:8080 1000   # 1,000 clients against a running server
```

The chat protocol is in `PROTOCOL.md`. The live demo, step by step, is in
`chat-server/DEMO.md`.

## Contents

| Path | What |
|---|---|
| `slides/epl421-g5-tokio.pptx` | The presentation |
| `examples/basics/` | Slide examples part 1: async/await, runtime, tasks, timers, `spawn_blocking` |
| `examples/net/` | Slide examples part 2: `tokio::net`, channels, `select!`, shutdown |
| `chat-server/` | The Tokio chat server demo |
| `baseline/` | Thread-per-client chat server (no async), for comparison |
| `loadtest/` | Opens N clients against either server and measures it |
| `docs/results/` | Tokio vs threads measurements (slide 39), raw CSV and how they were taken |
| `scripts/` | `install.sh`, `run.sh`, `measure.sh`, `package.sh` (builds the submission zip) |

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
scripts/package.sh                   # writes epl421-g5-tokio.zip
scripts/test-clean-install.sh        # unpacks the zip on a fresh Ubuntu 24.04 (Docker)
```

## AI assistance

This project was prepared with AI assistance.
