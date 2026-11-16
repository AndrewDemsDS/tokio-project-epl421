// Usage: loadtest <addr> <clients> [senders=10] [messages=10]
// Example: loadtest 127.0.0.1:8080 1000

use loadtest::{run, Config, Report};

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: loadtest <addr> <clients> [senders=10] [messages=10]");
        std::process::exit(2);
    }
    let number = |i: usize, default: usize| {
        args.get(i)
            .map_or(default, |s| s.parse().expect("not a number"))
    };
    let config = Config {
        addr: args[1].clone(),
        clients: number(2, 0),
        senders: number(3, 10),
        messages: number(4, 10),
    };

    let report = run(&config).await;
    println!("{report:#?}");
    println!("{}", Report::csv_header());
    println!("{}", report.csv_row(&config));
}
