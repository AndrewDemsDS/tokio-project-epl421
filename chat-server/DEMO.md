# Live demo run sheet

About 3-4 minutes. It runs between slides 22 and 23 and ends by handing over to Andreas for
the load test.

What the audience should take away: one Tokio task per client, a broadcast channel for the
room, `select!` in every client task, and a clean shutdown on Ctrl+C.

## Before the presentation

- [ ] Build in release mode so nothing compiles during the demo, and so the load test measures
      optimized code:
      `cargo build --release -p chat-server`
      Rust is not installed system-wide on the NixOS laptop, so run it as
      `nix shell nixpkgs#cargo nixpkgs#rustc -c cargo build --release -p chat-server`.
      The built program then runs without Nix.
- [ ] Check that port 8080 is free: `ss -ltn | grep 8080` should print nothing.
- [ ] Open 4 terminals and arrange them so all four are visible, for example a 2x2 grid:

      +------------------+------------------+
      |  S: server       |  A: client       |
      +------------------+------------------+
      |  B: client       |  C: client       |
      +------------------+------------------+

- [ ] Make the font large enough for the back of the room.
- [ ] In each terminal, `cd` into the repo folder.
- [ ] Rehearse the whole thing once on the presentation machine.

## The demo

Lines starting with `>` are what you type. The other lines are what appears.

### 1. Start the server (terminal S)

```text
> ./target/release/chat-server
chat-server listening on 127.0.0.1:8080
```

Say: one program, one process. Every client that connects gets its own Tokio task, not its own
thread.

### 2. Connect three clients (A, B, C)

In A, B and C, one after another:

```text
> nc 127.0.0.1 8080
```

What appears:

| Terminal | Sees |
|---|---|
| A | `* welcome guest1`, then `* guest2 joined`, then `* guest3 joined` |
| B | `* welcome guest2`, then `* guest3 joined` |
| C | `* welcome guest3` |

Say: everyone gets a default name. The "joined" lines go through the broadcast channel to
everyone except the new client.

### 3. Pick nicknames (A and B)

```text
A> /nick kostas
B> /nick andreas
```

All three terminals see:

```text
* guest1 is now kostas
* guest2 is now andreas
```

Leave C as `guest3` to show the default name.

Say: the nickname list is shared between all tasks behind a Mutex, so two clients can never
end up with the same name.

### 4. Chat (A, then B)

```text
A> hello everyone
```

B and C see `kostas: hello everyone`. A sees nothing extra, because a message is not sent back
to whoever wrote it.

```text
B> hi kostas
```

A and C see `andreas: hi kostas`.

Say: each client task waits on two things at once with `select!`: a line from its own socket,
or a message from the room. Whichever comes first is handled.

### 5. Errors (C)

```text
C> /nick kostas
! nickname taken
C> /dance
! unknown command
```

Only C sees these. Errors go to that client alone.

### 6. Who is online (B)

```text
B> /list
* online: kostas andreas guest3
```

The order of the names can differ. The protocol allows any order.

### 7. A client disappears (C)

Press **Ctrl+C in terminal C**. This kills `nc` without sending `/quit`, like a laptop losing
Wi-Fi.

A and B see:

```text
* guest3 left
```

Say: the server notices the closed connection, frees the nickname and tells everyone. Nothing
crashes and nothing leaks.

Optionally, show it worked: `B> /list` now prints `* online: kostas andreas`.

### 8. Shut the server down (S)

Press **Ctrl+C in terminal S**.

```text
S: shutting down
A: * server shutting down
B: * server shutting down
```

The server has closed both connections, but `nc` keeps running until you type something or
press Ctrl+C. Press **Ctrl+C in A and B** to get the prompt back.

Optionally, show the exit code in terminal S:

```text
> echo $?
0
```

Say: Ctrl+C does not just kill the process. The server stops accepting, tells every client over
a shutdown channel, waits for them to close, and exits with code 0.

### 9. Hand over to Andreas

Andreas starts the Tokio server and his thread-per-client server and runs `loadtest` against
both. Slide 23 shows the comparison.

## If something goes wrong

| Problem | Fix |
|---|---|
| `Address already in use` | Something else is on 8080 (maybe the echo example). Stop it, or run `./target/release/chat-server 127.0.0.1:8081` and use `nc 127.0.0.1 8081` in the clients. |
| A client shows nothing after `nc` | Check that the server terminal is still running and the port matches. |
| `nc` does not exit after shutdown | Normal for this `nc`. Press Ctrl+C in it. |
| The build is missing | `nix shell nixpkgs#cargo nixpkgs#rustc -c cargo build --release -p chat-server` takes about 15 seconds once dependencies are downloaded. |

## Variant: clients on a second computer

Only if it has been rehearsed in the actual room. Campus Wi-Fi often blocks traffic between
devices, so keep the single-machine version ready as a fallback.

1. On the server machine, listen on every interface:
   `./target/release/chat-server 0.0.0.0:8080`
2. Find the server machine's LAN address with `ip addr`, for example `192.168.1.42`.
3. Allow port 8080 through the firewall. NixOS blocks it by default; add
   `networking.firewall.allowedTCPPorts = [ 8080 ];` to the system config and run
   `sudo nixos-rebuild switch`.
4. On the other computer: `nc 192.168.1.42 8080`. On Windows use WSL or `ncat`. Windows
   `telnet` also works, but it does not show what you type.

If the campus network blocks it, connect both laptops to a phone hotspot.
