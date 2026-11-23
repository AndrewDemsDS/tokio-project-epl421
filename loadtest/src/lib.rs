//! Load tester for both chat servers (Tokio and thread-per-client).
//!
//! 1. Connect `clients` clients and wait for each one's welcome line.
//! 2. The first `senders` clients each send `messages` chat lines.
//! 3. Every client counts the lines it receives from the others and how long each took.
//!
//! Only a few clients send. If all 10,000 clients sent, the server would have to deliver
//! about a billion lines.

use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::time::timeout;

/// What to run.
pub struct Config {
    pub addr: String,
    pub clients: usize,
    pub senders: usize,
    pub messages: usize,
}

/// What happened.
#[derive(Debug)]
pub struct Report {
    pub connected: usize,
    pub errors: usize,
    pub lost: usize,      // messages that never arrived
    pub connect_ms: u128, // time to connect everyone
    pub total_ms: u128,   // time for the whole run
    pub p50_us: u64,      // median delivery time, microseconds
    pub p99_us: u64,      // 99th percentile delivery time
}

/// The value below which `p` (0.0 to 1.0) of the sorted values fall. 0 if empty.
pub fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = (p * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

/// Connect and wait for the server's welcome line.
async fn connect(addr: String) -> Option<TcpStream> {
    let mut stream = TcpStream::connect(addr).await.ok()?;
    // Only the welcome line matters here. Any "* ... joined" lines read ahead are fine to lose.
    let mut first = String::new();
    let mut reader = BufReader::new(&mut stream);
    reader.read_line(&mut first).await.ok()?;
    first.starts_with("* welcome").then_some(stream)
}

pub async fn run(config: &Config) -> Report {
    let start = Instant::now();

    // 1. Connect everyone, 100 at a time. If thousands connect at the same instant, the
    //    kernel's queue of waiting connections (128 for a std server) overflows, and we
    //    would be measuring that queue instead of the server.
    let mut streams = Vec::new();
    let mut left = config.clients;
    while left > 0 {
        let batch = left.min(100);
        left -= batch;
        let mut connecting = Vec::new();
        for _ in 0..batch {
            // Give up on a client after 10 seconds, so a server that stops answering
            // shows up as errors and not as a load tester that hangs.
            let one_client = timeout(Duration::from_secs(10), connect(config.addr.clone()));
            connecting.push(tokio::spawn(one_client));
        }
        for task in connecting {
            if let Ok(Ok(Some(stream))) = task.await {
                streams.push(stream);
            }
        }
    }
    let connected = streams.len();
    let errors = config.clients - connected;
    let connect_ms = start.elapsed().as_millis();

    // 2. and 3. The first `senders` clients send, everyone receives.
    let senders = config.senders.min(connected);
    let total_sent = senders * config.messages;
    let mut expected = 0;
    let mut clients = Vec::new();
    for (i, stream) in streams.into_iter().enumerate() {
        let to_send = if i < senders { config.messages } else { 0 };
        let to_receive = total_sent - to_send; // nobody gets their own messages back
        expected += to_receive;
        clients.push(tokio::spawn(client(stream, to_send, to_receive, start)));
    }

    let mut times = Vec::new();
    for task in clients {
        if let Ok(client_times) = task.await {
            times.extend(client_times);
        }
    }
    times.sort();

    Report {
        connected,
        errors,
        lost: expected - times.len(),
        connect_ms,
        total_ms: start.elapsed().as_millis(),
        p50_us: percentile(&times, 0.50),
        p99_us: percentile(&times, 0.99),
    }
}

/// One client: send `to_send` lines, then read until `to_receive` lines from the others
/// have arrived. Returns how long each of those took to arrive, in microseconds.
async fn client(
    mut stream: TcpStream,
    to_send: usize,
    to_receive: usize,
    start: Instant,
) -> Vec<u64> {
    for _ in 0..to_send {
        // The message carries the time it was sent, in microseconds since start.
        let line = format!("lt {}\n", start.elapsed().as_micros());
        // A failed write needs no handling here: it shows up as lost messages.
        let _ = stream.write_all(line.as_bytes()).await;
    }

    let mut lines = BufReader::new(stream).lines();
    let mut times = Vec::new();
    while times.len() < to_receive {
        // Give up if nothing arrives for 10 seconds.
        let Ok(Ok(Some(line))) = timeout(Duration::from_secs(10), lines.next_line()).await else {
            break;
        };
        // Chat lines look like "guest7: lt 123456". Skip system lines ("* ...").
        if let Some((_, sent)) = line.split_once(": lt ") {
            if let Ok(sent) = sent.parse::<u64>() {
                times.push(start.elapsed().as_micros() as u64 - sent);
            }
        }
    }
    times
}
