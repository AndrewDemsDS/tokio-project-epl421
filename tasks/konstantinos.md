# Konstantinos: Tokio networking, the chat server demo

Branch: `konstantinos/net-chat-server`

You own these folders. Only change files here on your branch:

- `examples/net/`
- `chat-server/`
- `slides/part-b.pptx`

Shared files (`Cargo.toml` at the root, `PROTOCOL.md`, `docs/OUTLINE.md`, `REQUIREMENTS.md`)
change only on `main`, after you both agree.

## 1. Feature examples, `examples/net/`

One binary per slide, in `examples/net/src/bin/<name>.rs`, run with
`cargo run -p tokio-net --bin <name>`. Each one must be short enough for a slide (about 25 lines)
and print output that you paste onto the slide.

- [ ] `echo`: async TCP echo server with `TcpListener` and one `tokio::spawn` per client. Show it
      with several `nc` clients at once (slides 13-14).
- [ ] `mpsc`: several producer tasks, one consumer (slide 15).
- [ ] `broadcast`: one sender, several receivers, plus what happens to a slow receiver
      (`RecvError::Lagged`) (slide 16).
- [ ] `select`: race a read against a timeout or a second channel with `select!` (slide 17).
- [ ] `shutdown`: `tokio::signal::ctrl_c` with `Notify` or a `broadcast` channel to stop worker
      tasks cleanly (slide 18).

Add `tokio = { workspace = true }` to `examples/net/Cargo.toml`.

## 2. The chat server, `chat-server/`

- [ ] Follow `PROTOCOL.md` exactly. Andreas's load tester and baseline server are written against
      it, so any difference breaks the comparison. If the protocol needs a change, agree it first
      and change it on `main`.
- [ ] Suggested design: one task per client, a `broadcast` channel for chat lines, and shared
      state (nicknames) in an `Arc<Mutex<HashMap<...>>>`. Each client task uses `select!` between
      reading its socket and receiving from the broadcast channel.
- [ ] `/nick`, `/list`, `/quit`, join/leave lines, `guest<N>` default names.
- [ ] Ctrl+C: stop accepting, send `* server shutting down`, close every client, exit 0 within
      5 seconds.
- [ ] Clients that disconnect without `/quit` must not crash or leak anything.
- [ ] Test by hand with 3 or more `nc 127.0.0.1 8080` terminals, then with `loadtest` once
      Andreas's branch is merged.
- [ ] Keep notes as you go for slide 22: what was easy, what was hard, hours spent. Count lines
      at the end with `wc -l chat-server/src/*.rs`.

## 3. Slides 13-22, 24, 25, `slides/part-b.pptx`

Start from `reference/template-2023b-G2.pptx`, in Greek. See `docs/OUTLINE.md` for the content
of each slide. Screenshots for slide 22 should show several clients in a split terminal. Useful
sources: the Tokio tutorial (https://tokio.rs/tokio/tutorial), especially the "Channels",
"Select" and "Graceful Shutdown" chapters, and the Tokio docs (https://docs.rs/tokio).

## 4. Live demo

- [ ] Write a short script for the live demo: start the server, connect 3 clients, chat, show
      `/list`, disconnect one, then Ctrl+C the server. Andreas then runs the load test.
- [ ] Rehearse it once on the machine you'll present from.

## Done when

- [ ] Every example builds and its output is on its slide.
- [ ] The chat server passes the `loadtest` run at 1,000 clients.
- [ ] A pull request into `main` that touches only your folders.
