//! Thread-per-client chat server: the blocking baseline we compare Tokio against.
//! Only the standard library: one OS thread per client, a shared map behind a Mutex.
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
    closed: bool,      // a write failed and we closed the socket: do not write again
}

/// Every connected client, by id.
type Clients = HashMap<u64, Client>;

/// Accept clients forever, one thread each.
pub fn run(listener: TcpListener) {
    let shared = Arc::new(Mutex::new(Clients::new()));
    let mut next_id = 1; // also the number in "guest<N>"

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let id = next_id;
                next_id += 1;
                let shared = shared.clone();
                thread::spawn(move || handle_client(stream, id, shared));
            }
            Err(e) => {
                // For example "too many open files". Wait a moment and keep going.
                eprintln!("accept failed: {e}");
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

fn handle_client(stream: TcpStream, id: u64, shared: Arc<Mutex<Clients>>) {
    let Ok(writer) = stream.try_clone() else {
        return;
    };
    // A client that stops reading must not freeze everyone: give up on it after 1 second.
    let _ = writer.set_write_timeout(Some(Duration::from_secs(1)));

    // Register the client and say hello.
    let nick = format!("guest{id}");
    let client = Client {
        nick: nick.clone(),
        stream: writer,
        closed: false,
    };
    {
        let mut clients = shared.lock().unwrap();
        clients.insert(id, client);
        send_to(&mut clients, id, &format!("* welcome {nick}"));
        send_all(&mut clients, Some(id), &format!("* {nick} joined"));
    }

    // Handle one line at a time until the client quits or disconnects.
    for bytes in BufReader::new(stream).split(b'\n') {
        let Ok(bytes) = bytes else {
            break; // read error: same as a disconnect
        };
        // Invalid UTF-8 becomes '?'-like characters instead of an error.
        let text = String::from_utf8_lossy(&bytes);
        let line = text.trim_end_matches('\r');

        // "/nick alice" is the command "/nick" with the argument "alice".
        let (command, arg) = line.split_once(' ').unwrap_or((line, ""));

        let mut clients = shared.lock().unwrap();
        if clients[&id].closed {
            break; // we hung up on this client for being too slow
        } else if line.len() > MAX_LINE {
            send_to(&mut clients, id, "! line too long");
        } else if line.is_empty() {
            // ignore empty lines
        } else if line == "/quit" {
            break;
        } else if line == "/list" {
            let nicks: Vec<String> = clients.values().map(|c| c.nick.clone()).collect();
            send_to(&mut clients, id, &format!("* online: {}", nicks.join(" ")));
        } else if command == "/nick" {
            change_nick(&mut clients, id, arg.trim_start());
        } else if line.starts_with('/') {
            send_to(&mut clients, id, "! unknown command");
        } else {
            let nick = clients[&id].nick.clone();
            send_all(&mut clients, Some(id), &format!("{nick}: {line}"));
        }
    }

    // Remove the client and tell the others.
    let mut clients = shared.lock().unwrap();
    let client = clients.remove(&id).unwrap();
    send_all(&mut clients, None, &format!("* {} left", client.nick));
}

fn change_nick(clients: &mut Clients, id: u64, new_nick: &str) {
    let valid = (1..=16).contains(&new_nick.len())
        && new_nick
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    let old_nick = clients[&id].nick.clone();

    if !valid {
        send_to(clients, id, "! invalid nickname");
    } else if new_nick == old_nick {
        // nothing to do
    } else if clients.values().any(|c| c.nick == new_nick) {
        send_to(clients, id, "! nickname taken");
    } else {
        clients.get_mut(&id).unwrap().nick = new_nick.to_string();
        send_all(clients, None, &format!("* {old_nick} is now {new_nick}"));
    }
}

/// Send one line to one client.
fn send_to(clients: &mut Clients, id: u64, line: &str) {
    send(clients.get_mut(&id).unwrap(), &format!("{line}\n"));
}

/// Send one line to every client, except `skip` if given.
fn send_all(clients: &mut Clients, skip: Option<u64>, line: &str) {
    let message = format!("{line}\n");
    for (id, client) in clients.iter_mut() {
        if Some(*id) != skip {
            send(client, &message);
        }
    }
}

/// Write a whole line, "\n" included, in a single write, so it arrives in one piece.
fn send(client: &mut Client, message: &str) {
    if !client.closed && client.stream.write_all(message.as_bytes()).is_err() {
        // The client is gone, or was stuck for a whole second. Close its socket: that wakes
        // up its own thread, which then removes it like any other disconnect. Until then
        // we skip it, because when a load test ends thousands of clients are gone at once.
        let _ = client.stream.shutdown(Shutdown::Both);
        client.closed = true;
    }
}
