// Usage: loadtest <addr> <clients> [senders=10] [messages=10]
// Example: loadtest 127.0.0.1:8080 1000

use loadtest::{run, Config};

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: loadtest <addr> <clients> [senders=10] [messages=10]");
        std::process::exit(2);
    }
    // Argument number `i` as a number, or `default` if it was not given.
    let number = |i: usize, default: usize| match args.get(i) {
        Some(text) => text.parse().expect("not a number"),
        None => default,
    };
    let config = Config {
        addr: args[1].clone(),
        clients: args[2].parse().expect("not a number"),
        senders: number(3, 10),
        messages: number(4, 10),
    };

    let report = run(&config).await;
    println!("{report:#?}");
    // The same numbers as one CSV row. scripts/measure.sh reads the last line.
    println!("clients,senders,messages,connected,errors,lost,connect_ms,total_ms,p50_us,p99_us");
    println!(
        "{},{},{},{},{},{},{},{},{},{}",
        config.clients,
        config.senders,
        config.messages,
        report.connected,
        report.errors,
        report.lost,
        report.connect_ms,
        report.total_ms,
        report.p50_us,
        report.p99_us
    );
}
