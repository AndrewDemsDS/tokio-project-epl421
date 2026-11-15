//! Thread-per-client chat server: the blocking baseline we compare Tokio against.
//! Only the standard library: one OS thread per client, a shared list behind a Mutex.
//! Protocol: see PROTOCOL.md.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const MAX_LINE: usize = 1024;

/// One connected client, as seen by everyone else.
struct Client {
    nick: String,
    stream: TcpStream, // used for writing to this client
}

/// Everything the client threads share.
struct State {
    clients: HashMap<u64, Client>,
    next_id: u64, // also the number in "guest<N>"
}

type Shared = Arc<Mutex<State>>;

/// Accept clients forever, one thread each.
pub fn run(listener: TcpListener) {
    let state = Arc::new(Mutex::new(State {
        clients: HashMap::new(),
        next_id: 1,
    }));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let state = state.clone();
                thread::spawn(move || handle_client(stream, state));
            }
            Err(e) => {
                // For example "too many open files". Wait a moment and keep going.
                eprintln!("accept failed: {e}");
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

fn handle_client(stream: TcpStream, state: Shared) {
    let Ok(writer) = stream.try_clone() else {
        return;
    };
    // A client that stops reading must not freeze everyone: give up on it after 1 second.
    let _ = writer.set_write_timeout(Some(Duration::from_secs(1)));

    // Register the client and say hello.
    let id = {
        let mut s = state.lock().unwrap();
        let id = s.next_id;
        s.next_id += 1;
        let nick = format!("guest{id}");
        s.clients.insert(
            id,
            Client {
                nick: nick.clone(),
                stream: writer,
            },
        );
        send_to(&mut s, id, &format!("* welcome {nick}"));
        send_all(&mut s, Some(id), &format!("* {nick} joined"));
        id
    };

    // Read lines until the client quits or disconnects.
    let mut reader = BufReader::new(stream);
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        match reader.read_until(b'\n', &mut bytes) {
            Ok(0) | Err(_) => break, // disconnected
            Ok(_) => {}
        }
        // Invalid UTF-8 becomes '?'-like characters instead of an error.
        let text = String::from_utf8_lossy(&bytes);
        let line = text.trim_end_matches('\n').trim_end_matches('\r');

        let mut s = state.lock().unwrap();
        if !s.clients.contains_key(&id) {
            break; // we were dropped for being too slow
        }
        if line.len() > MAX_LINE {
            send_to(&mut s, id, "! line too long");
        } else if line.is_empty() {
            // ignore empty lines
        } else if line == "/quit" {
            break;
        } else if line == "/list" {
            let nicks: Vec<String> = s.clients.values().map(|c| c.nick.clone()).collect();
            send_to(&mut s, id, &format!("* online: {}", nicks.join(" ")));
        } else if line == "/nick" || line.starts_with("/nick ") {
            let new_nick = line.strip_prefix("/nick").unwrap().trim_start();
            change_nick(&mut s, id, new_nick);
        } else if line.starts_with('/') {
            send_to(&mut s, id, "! unknown command");
        } else {
            let nick = s.clients[&id].nick.clone();
            send_all(&mut s, Some(id), &format!("{nick}: {line}"));
        }
    }

    // Remove the client and tell the others.
    let mut s = state.lock().unwrap();
    if let Some(client) = s.clients.remove(&id) {
        send_all(&mut s, None, &format!("* {} left", client.nick));
    }
}

fn change_nick(s: &mut State, id: u64, new_nick: &str) {
    let valid = (1..=16).contains(&new_nick.len())
        && new_nick
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if !valid {
        send_to(s, id, "! invalid nickname");
        return;
    }
    let old_nick = s.clients[&id].nick.clone();
    if new_nick == old_nick {
        return; // nothing to do
    }
    if s.clients.values().any(|c| c.nick == new_nick) {
        send_to(s, id, "! nickname taken");
        return;
    }
    s.clients.get_mut(&id).unwrap().nick = new_nick.to_string();
    send_all(s, None, &format!("* {old_nick} is now {new_nick}"));
}

/// Send one line to one client, as a single write.
fn send_to(s: &mut State, id: u64, line: &str) {
    let message = format!("{line}\n");
    let ok = match s.clients.get_mut(&id) {
        Some(client) => client.stream.write_all(message.as_bytes()).is_ok(),
        None => true,
    };
    if !ok {
        drop_client(s, id);
    }
}

/// Send one line to every client, except `skip` if given. Each one gets a single write.
/// Clients we cannot write to are disconnected, and everyone else is told they left.
/// Those "left" lines go on a to-do list instead of a recursive call: when thousands of
/// clients vanish at once, recursion went thousands of calls deep and overflowed the stack.
fn send_all(s: &mut State, skip: Option<u64>, line: &str) {
    let mut to_send = vec![(skip, line.to_string())];
    while let Some((skip, line)) = to_send.pop() {
        let message = format!("{line}\n");
        let mut failed = Vec::new();
        for (id, client) in s.clients.iter_mut() {
            if Some(*id) != skip && client.stream.write_all(message.as_bytes()).is_err() {
                failed.push(*id);
            }
        }
        for id in failed {
            if let Some(client) = s.clients.remove(&id) {
                let _ = client.stream.shutdown(Shutdown::Both); // wakes up its reader thread
                to_send.push((None, format!("* {} left", client.nick)));
            }
        }
    }
}

/// Disconnect a client we could not write to, and tell the others.
fn drop_client(s: &mut State, id: u64) {
    if let Some(client) = s.clients.remove(&id) {
        let _ = client.stream.shutdown(Shutdown::Both); // wakes up its reader thread
        send_all(s, None, &format!("* {} left", client.nick));
    }
}
