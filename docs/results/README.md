# Results: Tokio vs thread per client (slide 23)

Measured on 2026-11-15 with `scripts/measure.sh`. Raw numbers are in `results.csv`, three runs
per row. The table shows the median.

- Machine: AMD Ryzen 7 8845HS (8 cores, 16 threads), 30 GB RAM, Linux 7.3, Rust 1.99.1.
- Tokio server: `chat-server` from `konstantinos/net-chat-server` at commit `164b1c5`.
- Thread server: `thread-chat` (`baseline/`).
- Load: `loadtest <addr> <clients>`. 10 clients send 10 messages each, and every client
  should receive all of them.

| | Tokio, 1,000 | Threads, 1,000 | Tokio, 10,000 | Threads, 10,000 |
|---|---|---|---|---|
| Server threads | 17 | 1,001 | 17 | 10,001 |
| Server memory | 13 MB | 16 MB | 96 MB | 138 MB |
| Time to connect everyone | 0.09 s | 1.1 s | 4.0 s | 73 s |
| Median delivery time | 40 ms | 239 ms | 1.1 s | 2.4 s |
| Messages lost | 168 of 99,900 | 0 | 608,671 of 999,900 | 0 |
| Ctrl+C | clean exit in 3 ms | process is killed | clean exit in 3 ms | process is killed |

## What it means

- Threads: one OS thread per client, so 10,000 clients means 10,001 threads. Every message
  is written to every client while one lock is held, so everyone waits for everyone.
- Tokio: 17 threads (one per CPU thread, plus one) carry all the clients. Connecting is
  about 18 times faster at 10,000 clients and delivery is about twice as fast.
- Tokio lost messages. Our guess, not yet confirmed: the server's `broadcast` channel keeps
  1,024 messages, and a client that falls further behind skips the rest
  (`RecvError::Lagged`). The server ignores that error, so the lines are gone. The thread
  server never drops a line, but it makes everyone slower instead.
- Thread count is sampled every 0.2 s, which is why runs of 100 clients (under 0.1 s)
  are not in the table.
