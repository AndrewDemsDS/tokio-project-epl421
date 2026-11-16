// Tests for the thread-per-client server against PROTOCOL.md.
// Each test starts its own server on a free port, then talks to it like `nc` would.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

/// Start a fresh server on a free port and return its address.
fn start_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    thread::spawn(move || thread_chat::run(listener));
    addr
}

/// A test client: send lines, read lines.
struct Client {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl Client {
    fn connect(addr: &str) -> Client {
        let stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let writer = stream.try_clone().unwrap();
        Client {
            reader: BufReader::new(stream),
            writer,
        }
    }

    fn send(&mut self, line: &str) {
        self.writer
            .write_all(format!("{line}\n").as_bytes())
            .unwrap();
    }

    /// Read one line without the trailing newline. Panics after 2 seconds.
    fn recv(&mut self) -> String {
        let mut line = String::new();
        self.reader
            .read_line(&mut line)
            .expect("no line within 2 s");
        line.trim_end_matches('\n').to_string()
    }

    /// True if nothing arrives within 300 ms.
    fn is_silent(&mut self) -> bool {
        self.reader
            .get_ref()
            .set_read_timeout(Some(Duration::from_millis(300)))
            .unwrap();
        let mut line = String::new();
        let silent = self.reader.read_line(&mut line).is_err();
        self.reader
            .get_ref()
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        silent
    }
}

#[test]
fn new_clients_get_guest_names() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    assert_eq!(a.recv(), "* welcome guest1");
    let mut b = Client::connect(&addr);
    assert_eq!(b.recv(), "* welcome guest2");
}

#[test]
fn others_see_join_and_messages_but_sender_does_not() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    let mut b = Client::connect(&addr);
    b.recv();
    assert_eq!(a.recv(), "* guest2 joined");

    a.send("hi");
    assert_eq!(b.recv(), "guest1: hi");
    assert!(a.is_silent(), "sender must not get its own message");
}

#[test]
fn nick_change_is_announced_to_everyone() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    let mut b = Client::connect(&addr);
    b.recv();
    a.recv(); // guest2 joined

    a.send("/nick alice");
    assert_eq!(a.recv(), "* guest1 is now alice");
    assert_eq!(b.recv(), "* guest1 is now alice");
}

#[test]
fn bad_nicks_are_rejected() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    a.send("/nick alice");
    a.recv();
    let mut b = Client::connect(&addr);
    b.recv();

    b.send("/nick alice");
    assert_eq!(b.recv(), "! nickname taken");
    b.send("/nick a b");
    assert_eq!(b.recv(), "! invalid nickname");
    b.send("/nick abcdefghijklmnopq"); // 17 characters
    assert_eq!(b.recv(), "! invalid nickname");
}

#[test]
fn list_shows_everyone() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    let mut b = Client::connect(&addr);
    b.recv();

    b.send("/list");
    let reply = b.recv();
    assert!(reply.starts_with("* online: "), "got {reply}");
    assert!(
        reply.contains("guest1") && reply.contains("guest2"),
        "got {reply}"
    );
}

#[test]
fn unknown_command_is_an_error() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    a.send("/foo");
    assert_eq!(a.recv(), "! unknown command");
}

#[test]
fn windows_line_endings_work() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    a.writer.write_all(b"/foo\r\n").unwrap();
    assert_eq!(a.recv(), "! unknown command");
}

#[test]
fn long_line_is_rejected_and_connection_stays_open() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    let mut b = Client::connect(&addr);
    b.recv();
    a.recv(); // guest2 joined

    a.send(&"x".repeat(1500));
    assert_eq!(a.recv(), "! line too long");
    a.send("ok");
    assert_eq!(b.recv(), "guest1: ok");
}

#[test]
fn invalid_utf8_does_not_break_the_connection() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    a.writer.write_all(b"\xff\xfe\n").unwrap();
    a.send("/foo");
    assert_eq!(a.recv(), "! unknown command");
}

#[test]
fn quit_and_disconnect_are_announced() {
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    let mut b = Client::connect(&addr);
    b.recv();
    let c = Client::connect(&addr);
    a.recv(); // guest2 joined
    a.recv(); // guest3 joined

    b.send("/quit");
    assert_eq!(a.recv(), "* guest2 left");

    drop(c); // closes the socket without /quit
    assert_eq!(a.recv(), "* guest3 left");
}

#[test]
fn a_client_that_never_reads_does_not_block_others() {
    let addr = start_server();
    let _stuck = Client::connect(&addr); // never reads anything
    let mut sender = Client::connect(&addr);
    sender.recv();
    let mut reader = Client::connect(&addr);
    reader.recv();
    sender.recv(); // reader joined

    let line = "y".repeat(200);
    let writer = thread::spawn(move || {
        for _ in 0..50_000 {
            sender.send(&line);
        }
        sender
    });
    // The server may drop the stuck client and announce "* guest1 left": skip system lines.
    let mut received = 0;
    while received < 50_000 {
        let got = reader.recv();
        if !got.starts_with("* ") {
            assert!(got.ends_with(&"y".repeat(200)), "got {got}");
            received += 1;
        }
    }
    writer.join().unwrap();
}

#[test]
fn each_line_arrives_in_one_piece() {
    // The server should write "text\n" with one write, not "text" and then "\n".
    use std::io::Read;
    let addr = start_server();
    let mut a = Client::connect(&addr);
    a.recv();
    let mut b = Client::connect(&addr);
    b.recv();
    a.recv(); // guest2 joined

    let mut raw = b.reader.into_inner();
    for i in 0..20 {
        a.send(&format!("message {i}"));
        let mut buf = [0u8; 256];
        let n = raw.read(&mut buf).unwrap();
        assert!(
            buf[..n].ends_with(b"\n"),
            "got a partial line: {:?}",
            &buf[..n]
        );
    }
}
