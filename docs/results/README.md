# Results: Tokio vs thread per client (slide 28)

Measured on 2026-11-16 with `scripts/measure.sh`. Raw numbers are in `results.csv`, three runs
per row. The table shows the median.

- Machine: AMD Ryzen 7 8845HS (8 cores, 16 threads), 30 GB RAM, Linux 7.3, Rust 1.99.1.
- Tokio server: `chat-server` from `main` at commit `c3dc486` (sends `! missed <n> messages`
  to a client that falls behind).
- Thread server: `thread-chat` (`baseline/`).
- Load: `loadtest <addr> <clients>`. 10 clients send 10 messages each, and every client
  should receive all of them.

| | Tokio, 1,000 | Threads, 1,000 | Tokio, 10,000 | Threads, 10,000 |
|---|---|---|---|---|
| Server threads | 17 | 1,001 | 17 | 10,001 |
| Server memory | 13 MB | 16 MB | 96 MB | 139 MB |
| Time to connect everyone | 0.08 s | 0.8 s | 4.5 s | 69 s |
| Median delivery time | 30 ms | 174 ms | 1.2 s | 1.7 s |
| Messages lost | 146 of 99,900 | 0 | 422,112 of 999,900 | 0 |
| Ctrl+C | clean exit | process is killed | clean exit | process is killed |

## What it means

- Threads: one OS thread per client, so 10,000 clients means 10,001 threads. Every message
  is written to every client while one lock is held, so everyone waits for everyone.
- Tokio: 17 threads (one per CPU thread, plus one) carry all the clients. Connecting is
  about 15 times faster at 10,000 clients and delivery is about 1.5 times faster.
- Tokio lost messages. Cause, confirmed at 1,000 clients by logging every
  `RecvError::Lagged`: the `broadcast` channel holds 1,024 lines. At the end of the test
  thousands of clients leave at once, their `* <nick> left` lines fill the channel, and
  chat lines that some client tasks had not written out yet are overwritten. Those clients
  now get `! missed <n> messages`. We kept the channel at 1,024 on purpose: dropping keeps
  one slow client from stalling the room. The thread server never drops a line, but it
  makes everyone slower instead.
- Median delivery time counts only the messages that arrived. Tokio's total run time
  (about 10 s at 1,000 clients) is mostly the load tester waiting 10 s for the lost lines,
  so it is not in the table.
- Thread count is sampled every 0.2 s, which is why runs of 100 clients (under 0.1 s)
  are not in the table.
