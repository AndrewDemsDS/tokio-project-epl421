// Runs the load tester against the baseline server, started inside the test.

use loadtest::{percentile, run, Config};
use std::net::TcpListener;
use std::thread;

fn start_baseline() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    thread::spawn(move || thread_chat::run(listener));
    addr
}

#[test]
fn percentile_picks_the_right_value() {
    let values: Vec<u64> = (1..=100).collect();
    assert_eq!(percentile(&values, 0.50), 50);
    assert_eq!(percentile(&values, 0.99), 99);
    assert_eq!(percentile(&[], 0.50), 0);
}

#[tokio::test]
async fn small_run_delivers_every_message() {
    let config = Config {
        addr: start_baseline(),
        clients: 50,
        senders: 5,
        messages: 20,
    };
    let report = run(&config).await;
    assert_eq!(report.connected, 50);
    assert_eq!(report.errors, 0);
    assert_eq!(
        report.lost, 0,
        "every client must get every other client's messages"
    );
    assert!(report.p99_us > 0);
}

#[tokio::test]
async fn closed_port_counts_errors_instead_of_crashing() {
    // Bind and drop a listener to get a port where nothing is listening.
    let addr = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    let config = Config {
        addr,
        clients: 10,
        senders: 2,
        messages: 5,
    };
    let report = run(&config).await;
    assert_eq!(report.connected, 0);
    assert_eq!(report.errors, 10);
}

// Multi-threaded like the real binary, so the connects really arrive at the same time.
#[tokio::test(flavor = "multi_thread")]
async fn a_thousand_clients_all_connect() {
    // 1,000 connects at once overflow the server's listen queue (128 for std).
    // The load tester must connect in batches so it measures the server, not that queue.
    let config = Config {
        addr: start_baseline(),
        clients: 1000,
        senders: 10,
        messages: 10,
    };
    let report = run(&config).await;
    assert_eq!(report.errors, 0);
    assert_eq!(report.lost, 0);
}
