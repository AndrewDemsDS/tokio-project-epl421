// Tokio chat server. Speaks the protocol in PROTOCOL.md.
// Run: cargo run -p chat-server [addr]   (default 127.0.0.1:8080)
//
// Design: one task per client. Chat lines go through one broadcast channel that every
// client task subscribes to. Nicknames live in shared state behind a Mutex. Each client
// task uses select! to wait for a line from its socket, a broadcast message, or shutdown.
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout, Duration};

const MAX_LINE: usize = 1024;

/// A line for the room. `from` is the client it must not be sent back to (0 = send to all).
#[derive(Clone)]
struct Msg {
    from: u64,
    text: String,
}

struct State {
    nicks: HashSet<String>,
    next_guest: u64,
}

struct Shared {
    state: Mutex<State>,
    chat: broadcast::Sender<Msg>,
    shutdown: broadcast::Sender<()>,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:8080".to_string());
    let listener = TcpListener::bind(&addr).await?;
    println!("chat-server listening on {addr}");

    let shared = Arc::new(Shared {
        state: Mutex::new(State {
            nicks: HashSet::new(),
            next_guest: 1,
        }),
        chat: broadcast::channel(1024).0,
        shutdown: broadcast::channel(1).0,
    });

    let mut clients = JoinSet::new();
    let mut next_id = 1;
    let ctrl_c = tokio::signal::ctrl_c();
    tokio::pin!(ctrl_c);

    loop {
        tokio::select! {
            res = listener.accept() => match res {
                Ok((socket, _)) => {
                    // Name, subscribe and announce here, in one step, not inside the task.
                    // That way a client only hears "joined" for clients that came after it,
                    // and a client accepted just before Ctrl+C still hears about the shutdown.
                    let id = next_id;
                    next_id += 1;
                    let nick = new_guest_nick(&shared);
                    let chat_rx = shared.chat.subscribe();
                    let shutdown_rx = shared.shutdown.subscribe();
                    let _ = shared.chat.send(Msg {
                        from: id,
                        text: format!("* {nick} joined"),
                    });
                    clients.spawn(client(socket, id, nick, shared.clone(), chat_rx, shutdown_rx));
                }
                Err(e) => {
                    // For example "too many open files". Back off instead of spinning.
                    eprintln!("accept error: {e}");
                    sleep(Duration::from_millis(100)).await;
                }
            },
            Some(_) = clients.join_next() => {} // reap finished client tasks
            _ = &mut ctrl_c => break,
        }
    }

    println!("shutting down");
    drop(listener); // stop accepting
    let _ = shared.shutdown.send(());
    // Give clients up to 4 seconds to get the message and close, then exit anyway.
    let _ = timeout(Duration::from_secs(4), async {
        while clients.join_next().await.is_some() {}
    })
    .await;
    Ok(())
}

/// Picks the next free guest<N> name and reserves it.
fn new_guest_nick(shared: &Shared) -> String {
    let mut st = shared.state.lock().unwrap();
    let nick = loop {
        let n = format!("guest{}", st.next_guest);
        st.next_guest += 1;
        if !st.nicks.contains(&n) {
            break n; // skip a guestN that someone already took with /nick
        }
    };
    st.nicks.insert(nick.clone());
    nick
}

async fn client(
    socket: TcpStream,
    id: u64,
    mut nick: String,
    shared: Arc<Shared>,
    chat_rx: broadcast::Receiver<Msg>,
    shutdown_rx: broadcast::Receiver<()>,
) {
    let result = session(socket, id, &shared, &mut nick, chat_rx, shutdown_rx).await;

    // Runs however the session ended: /quit, disconnect, error or shutdown.
    shared.state.lock().unwrap().nicks.remove(&nick);
    let shutting_down = matches!(result, Ok(true));
    if !shutting_down {
        let _ = shared.chat.send(Msg {
            from: id,
            text: format!("* {nick} left"),
        });
    }
}

/// Talks to one client. Returns Ok(true) if it ended because the server is shutting down.
async fn session(
    socket: TcpStream,
    id: u64,
    shared: &Shared,
    nick: &mut String,
    mut chat_rx: broadcast::Receiver<Msg>,
    mut shutdown_rx: broadcast::Receiver<()>,
) -> std::io::Result<bool> {
    let (rd, mut wr) = socket.into_split();
    let mut reader = BufReader::new(rd);

    send(&mut wr, &format!("* welcome {nick}")).await?;

    let mut buf = Vec::new();
    let mut discarding = false; // inside a too-long line, skipping until its newline

    loop {
        // Never buffer more than MAX_LINE plus "\r\n".
        let mut limited = (&mut reader).take((MAX_LINE + 2 - buf.len()) as u64);

        tokio::select! {
            res = limited.read_until(b'\n', &mut buf) => {
                if res? == 0 {
                    return Ok(false); // client closed the connection
                }
                if buf.last() != Some(&b'\n') {
                    // No newline yet. Either more is coming or we hit the size limit.
                    if buf.len() >= MAX_LINE + 2 {
                        if !discarding {
                            send(&mut wr, "! line too long").await?;
                        }
                        discarding = true;
                        buf.clear();
                    }
                    continue;
                }
                let raw = std::mem::take(&mut buf);
                if discarding {
                    discarding = false; // this was the tail of a too-long line
                    continue;
                }
                let text = String::from_utf8_lossy(&raw);
                let line = text.strip_suffix('\n').unwrap_or(&text);
                let line = line.strip_suffix('\r').unwrap_or(line); // one trailing \r, for telnet
                if line.len() > MAX_LINE {
                    send(&mut wr, "! line too long").await?;
                } else if !handle_line(line, id, shared, nick, &mut wr).await? {
                    return Ok(false); // /quit
                }
            }
            msg = chat_rx.recv() => match msg {
                Ok(m) if m.from != id => send(&mut wr, &m.text).await?,
                Ok(_) => {} // our own line
                // We fell behind and the channel dropped n lines for us. Say so.
                Err(RecvError::Lagged(n)) => {
                    send(&mut wr, &format!("! missed {n} messages")).await?
                }
                Err(RecvError::Closed) => return Ok(true),
            },
            _ = shutdown_rx.recv() => {
                send(&mut wr, "* server shutting down").await?;
                return Ok(true);
            }
        }
    }
}

/// Handles one complete line from the client. Returns Ok(false) on /quit.
async fn handle_line(
    line: &str,
    id: u64,
    shared: &Shared,
    nick: &mut String,
    wr: &mut OwnedWriteHalf,
) -> std::io::Result<bool> {
    if line.is_empty() {
        return Ok(true); // empty lines are ignored
    }
    if !line.starts_with('/') {
        let text = format!("{nick}: {line}");
        let _ = shared.chat.send(Msg { from: id, text }); // a chat message
        return Ok(true);
    }

    let (cmd, arg) = match line.split_once(' ') {
        Some((cmd, arg)) => (cmd, arg.trim()),
        None => (line, ""),
    };

    match cmd {
        "/quit" => return Ok(false),
        "/list" => {
            let online = {
                let st = shared.state.lock().unwrap();
                st.nicks.iter().cloned().collect::<Vec<_>>().join(" ")
            };
            send(wr, &format!("* online: {online}")).await?;
        }
        "/nick" => {
            let error = {
                let mut st = shared.state.lock().unwrap();
                if !valid_nick(arg) {
                    Some("! invalid nickname")
                } else if arg == nick.as_str() {
                    None // already called that, nothing to do
                } else if st.nicks.contains(arg) {
                    Some("! nickname taken")
                } else {
                    st.nicks.remove(nick.as_str());
                    st.nicks.insert(arg.to_string());
                    let text = format!("* {nick} is now {arg}");
                    let _ = shared.chat.send(Msg { from: 0, text }); // to everyone, us included
                    *nick = arg.to_string();
                    None
                }
            }; // lock released here, before any .await
            if let Some(error) = error {
                send(wr, error).await?;
            }
        }
        _ => send(wr, "! unknown command").await?,
    }
    Ok(true)
}

fn valid_nick(name: &str) -> bool {
    (1..=16).contains(&name.len())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

async fn send(wr: &mut OwnedWriteHalf, line: &str) -> std::io::Result<()> {
    wr.write_all(format!("{line}\n").as_bytes()).await
}
