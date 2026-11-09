# Andreas: Tokio basics, baseline server, load test, packaging

Branch: `andreas/basics-baseline`

You own these folders. Only change files here on your branch:

- `examples/basics/`
- `baseline/`
- `loadtest/`
- `scripts/`
- `slides/part-a.pptx`

Shared files (`Cargo.toml` at the root, `PROTOCOL.md`, `docs/OUTLINE.md`, `REQUIREMENTS.md`)
change only on `main`, after you both agree.

## 1. Feature examples, `examples/basics/`

One binary per slide, in `examples/basics/src/bin/<name>.rs`, run with
`cargo run -p tokio-basics --bin <name>`. Each one must be short enough for a slide (about 25
lines) and print output that you paste onto the slide.

- [ ] `hello`: `#[tokio::main]` hello world (slide 6)
- [ ] `lazy_futures`: a future does nothing until awaited, plus sequential vs concurrent awaits
      with `join!` (slide 7)
- [ ] `runtimes`: the same work on `multi_thread` and `current_thread`, printing thread ids
      (slide 8)
- [ ] `spawn`: `tokio::spawn`, `JoinHandle`, returning a value from a task (slide 9)
- [ ] `tasks_vs_threads`: spawn 10,000 tasks vs 10,000 OS threads, print time taken and peak
      memory (slide 10)
- [ ] `timers`: `sleep`, `timeout` that fires, `interval` ticks (slide 11)
- [ ] `blocking`: `std::thread::sleep` inside a task stalls other tasks, `spawn_blocking` fixes
      it (slide 12)

Add `tokio = { workspace = true }` to `examples/basics/Cargo.toml`.

## 2. Baseline server, `baseline/`

- [ ] A thread-per-client chat server using `std` for networking and threads (`std::net`, `std::thread`,
      `Arc<Mutex<...>>`). No Tokio, no async.
- [ ] It must follow `PROTOCOL.md` exactly, including `/nick`, `/list`, `/quit` and the system
      lines. The comparison is only fair if both servers do the same work.
- [ ] Ctrl+C: follow the protocol's shutdown rule as closely as `std` allows (for example with
      the `ctrlc` crate). If it can't do it cleanly, write down why. That difference is a point
      for slide 23.

## 3. Load tester, `loadtest/`

- [ ] `loadtest --addr 127.0.0.1:8080 --clients N --messages M` opens N connections, sets
      nicknames, sends M messages each, and checks that every client receives every other
      client's messages.
- [ ] Reports: connections that succeeded, total time, message latency (median and p99), and
      errors. Print one CSV line too, so results go straight into a table.
- [ ] Write it with Tokio, since it has to hold thousands of connections itself.
- [ ] A script or doc explaining how to read the server's thread count and memory while the test
      runs (`ps -o nlwp,rss -p <pid>`, or `/proc/<pid>/status`).

## 4. Measurements for slide 23

Once Konstantinos's `chat-server` is merged:

- [ ] Run both servers at 100, 1,000 and 10,000 clients (raise `ulimit -n` first).
- [ ] Record clients connected, threads, memory, median and p99 latency, and Ctrl+C behavior.
- [ ] Save the raw output to `docs/results/` and make the table for slide 23.

## 5. Packaging, `scripts/`

The email requires one zip with a shell script that installs and runs everything.

- [ ] `scripts/install.sh`: installs Rust with rustup if `cargo` is missing, then
      `cargo build --release --workspace`.
- [ ] `scripts/run.sh <what>`: runs `chat-server`, `baseline`, `loadtest`, or any example by name,
      with a usage message.
- [ ] `scripts/package.sh`: builds `epl421-g5-tokio.zip` with sources, scripts, `README.md` and
      `PROTOCOL.md`, but not `target/` or `reference/`.
- [ ] Test the zip on a clean Ubuntu container (`docker run --rm -it ubuntu:24.04`) before
      submission.

## 6. Slides 1-12 and 23, `slides/part-a.pptx`

Start from `reference/template-2023b-G2.pptx`, in Greek. See `docs/OUTLINE.md` for the content
of each slide. Useful sources: `reference/too-many-web-servers.md` for the history slide, the
Tokio tutorial (https://tokio.rs/tokio/tutorial), and the Tokio docs (https://docs.rs/tokio).

## Done when

- [ ] Every example builds and its output is on its slide.
- [ ] The baseline server passes the same `loadtest` run as the Tokio server.
- [ ] The zip installs and runs on clean Ubuntu.
- [ ] A pull request into `main` that touches only your folders.
