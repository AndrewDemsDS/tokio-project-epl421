# Chat protocol

Both chat servers (`chat-server/`, Tokio, and `baseline/`, thread per client) implement this
protocol exactly, and `loadtest/` speaks it. That is what makes the comparison fair, and it lets
each of us build our side without waiting for the other.

Change this file only on `main` and only after both of us agree.

## Transport

- TCP, plain text, UTF-8.
- One message per line, terminated by `\n`. A trailing `\r` is stripped, so `nc` and `telnet`
  both work.
- Maximum line length 1024 bytes. A longer line gets `! line too long` and is dropped. The
  connection stays open.
- Default listen address `127.0.0.1:8080`. Both servers take an optional first argument to
  override it: `chat-server 0.0.0.0:9000`.

## Client to server

| Line | Meaning |
|---|---|
| `/nick <name>` | Set or change your nickname. 1-16 characters, letters, digits, `_` or `-`. |
| `/list` | Ask for the list of connected nicknames. |
| `/quit` | Leave. The server closes the connection. |
| anything else | A chat message, sent to everyone else. Empty lines are ignored. |

A client that never sends `/nick` is called `guest<N>`, where N is a counter starting at 1.

## Server to client

| Line | Meaning |
|---|---|
| `* <text>` | System message. |
| `<nick>: <text>` | Chat message from another client. |
| `! <text>` | Error for this client only. |

Exact system and error lines, so the load tester can parse them:

| Event | Line |
|---|---|
| On connect, to the new client | `* welcome guest<N>` |
| A client joins, to everyone else | `* <nick> joined` |
| A client leaves or disconnects, to everyone else | `* <nick> left` |
| Nickname change, to everyone | `* <old> is now <new>` |
| Reply to `/list` | `* online: <nick1> <nick2> ...` (space separated, any order) |
| Server shutting down (Ctrl+C), to everyone | `* server shutting down` |
| Nickname taken | `! nickname taken` |
| Invalid nickname | `! invalid nickname` |
| Unknown command (line starts with `/`) | `! unknown command` |
| Client fell behind and the server skipped lines for it | `! missed <n> messages` |

Chat messages go to every client except the sender.

A server may skip lines for a client that falls too far behind, instead of slowing everyone
down. It must then tell that client how many it skipped with `! missed <n> messages`. The Tokio
server does this when its broadcast channel (1024 lines) overflows. The thread server never skips.

## Shutdown

On SIGINT (Ctrl+C) the server stops accepting connections, sends `* server shutting down` to every
client, closes all connections, and exits with code 0 within 5 seconds.

## Example session

```text
$ nc 127.0.0.1 8080
* welcome guest1
/nick alice
* guest1 is now alice
* bob joined
bob: hi
hello bob
/list
* online: alice bob
/quit
```
