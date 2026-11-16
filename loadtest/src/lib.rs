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

impl Report {
    pub fn csv_header() -> &'static str {
        "clients,senders,messages,connected,errors,lost,connect_ms,total_ms,p50_us,p99_us"
    }

    pub fn csv_row(&self, c: &Config) -> String {
        format!(
            "{},{},{},{},{},{},{},{},{},{}",
            c.clients,
            c.senders,
            c.messages,
            self.connected,
            self.errors,
            self.lost,
            self.connect_ms,
            self.total_ms,
            self.p50_us,
            self.p99_us
        )
    }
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
async fn connect(addr: &str) -> Option<TcpStream> {
    let mut stream = timeout(Duration::from_secs(10), TcpStream::connect(addr))
        .await
        .ok()?
        .ok()?;
    // Only the welcome line matters here. Any "* ... joined" lines read ahead are fine to lose.
    let mut first = String::new();
    let mut reader = BufReader::new(&mut stream);
    timeout(Duration::from_secs(10), reader.read_line(&mut first))
        .await
        .ok()?
        .ok()?;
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
            let addr = config.addr.clone();
            connecting.push(tokio::spawn(async move { connect(&addr).await }));
        }
        for task in connecting {
            if let Ok(Some(stream)) = task.await {
                streams.push(stream);
            }
        }
    }
    let connected = streams.len();
    let errors = config.clients - connected;
    let connect_ms = start.elapsed().as_millis();

    // 2. and 3. Senders send, everyone receives.
    let senders = config.senders.min(connected);
    let total_sent = senders * config.messages;
    let mut clients = Vec::new();
    for (i, stream) in streams.into_iter().enumerate() {
        let is_sender = i < senders;
        let expected = if is_sender {
            total_sent - config.messages
        } else {
            total_sent
        };
        let messages = config.messages;
        clients.push(tokio::spawn(async move {
            client(stream, is_sender, messages, expected, start).await
        }));
    }

    let mut lost = 0;
    let mut times = Vec::new();
    for task in clients {
        if let Ok((client_lost, mut t)) = task.await {
            lost += client_lost;
            times.append(&mut t);
        }
    }
    times.sort_unstable();

    Report {
        connected,
        errors,
        lost,
        connect_ms,
        total_ms: start.elapsed().as_millis(),
        p50_us: percentile(&times, 0.50),
        p99_us: percentile(&times, 0.99),
    }
}

/// One client: send (if it is a sender), then read until it has every expected message.
/// Returns how many messages were lost and the delivery time of each one that arrived.
async fn client(
    stream: TcpStream,
    is_sender: bool,
    messages: usize,
    expected: usize,
    start: Instant,
) -> (usize, Vec<u64>) {
    // `writer` stays alive until the end: dropping it would tell the server we left.
    let (reader, mut writer) = stream.into_split();

    if is_sender {
        for _ in 0..messages {
            // The message carries the time it was sent, in microseconds since start.
            let line = format!("lt {}\n", start.elapsed().as_micros());
            if writer.write_all(line.as_bytes()).await.is_err() {
                break;
            }
        }
    }

    let mut lines = BufReader::new(reader).lines();
    let mut times = Vec::new();
    while times.len() < expected {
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
    (expected - times.len(), times)
}
