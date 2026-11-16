# Tokio networking (Konstantinos, slides 13-22)

From the Tokio tutorial and docs.rs (tokio 1.54.1), read on 2026-11-10. Short code below is from
the Tokio docs (MIT license).

## TCP echo server (slides 13-14)

https://tokio.rs/tokio/tutorial/io

- `TcpListener::bind`, then loop on `accept()`, and `tokio::spawn` one task per client.
- `read` returning `Ok(0)` means the client left. If you don't stop there, the loop spins at
  100% CPU.
- Use `write_all`. Plain `write` may send only part of the buffer.

```rust
let (mut rd, mut wr) = socket.split();
io::copy(&mut rd, &mut wr).await?;
```

## Channels (slides 15-16)

https://tokio.rs/tokio/tutorial/channels

- `mpsc`: many senders, one receiver. A bounded channel makes senders wait when it is full.
- `broadcast`: every receiver gets every message. That is exactly the chat room.
- `recv()` returns `None` when all senders are gone.

```rust
let (tx, mut rx) = mpsc::channel(32);
let tx2 = tx.clone();
tokio::spawn(async move { tx.send("from first").await.unwrap(); });
tokio::spawn(async move { tx2.send("from second").await.unwrap(); });
while let Some(msg) = rx.recv().await { println!("GOT = {}", msg); }
```

Slow broadcast receivers (https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html): the
channel keeps a fixed number of messages. A receiver that falls behind gets
`Err(RecvError::Lagged(n))`, meaning it missed `n` messages, and then carries on.

## `select!` (slide 17)

https://tokio.rs/tokio/tutorial/select

Waits on several things at once and runs the branch that finishes first. The other branches are
dropped.

```rust
tokio::select! {
    Some(msg) = rx1.recv() => println!("{msg}"),
    Some(msg) = rx2.recv() => println!("{msg}"),
}
```

One rule matters for the chat server
(https://docs.rs/tokio/latest/tokio/macro.select.html). A branch that loses gets cancelled, so
only use operations that lose nothing when cancelled. Safe in `select!`: `accept()`,
`broadcast::Receiver::recv()`, `mpsc` `recv()`, `lines.next_line()`. Not safe: `read_line`,
`write_all`. Do the `write_all` inside the branch's body.

## Shared state (slide 20)

https://tokio.rs/tokio/tutorial/shared-state

A plain `std::sync::Mutex` is fine in async code, as long as you never hold the lock across an
`.await`.

## Graceful shutdown (slide 18)

https://tokio.rs/tokio/topics/shutdown

1. Notice it: `tokio::signal::ctrl_c().await`.
2. Tell the tasks: `select!` on Ctrl+C next to the normal work, or send a message on a channel.
3. Wait for them to finish.

## The chat server in one picture (slides 19-21)

Each client task runs this loop (our sketch, built from the rules above, not compiled yet):

```rust
let mut lines = BufReader::new(reader).lines();
loop {
    tokio::select! {
        line = lines.next_line() => match line? {
            Some(text) => { let _ = tx.send(text); }   // to everyone
            None => break,                             // client left
        },
        msg = rx.recv() => {                           // from everyone
            let text = msg?;
            writer.write_all(text.as_bytes()).await?;
        }
    }
}
```

The Tokio repo has a full chat example to compare against:
https://github.com/tokio-rs/tokio/blob/master/examples/chat.rs (MIT). It uses one `mpsc`
channel per client instead of a single `broadcast`.
