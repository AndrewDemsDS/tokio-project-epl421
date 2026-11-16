// The old way, before Tokio: a fork-per-client echo server (no async, no threads).
// The parent accepts and forks. The child uses dup2 to turn the socket into its
// stdin and stdout, then just copies stdin to stdout, like `cat`.
// Run: cargo run -p tokio-net --bin fork_echo
// Test: nc 127.0.0.1 8080 (open several terminals at once)
use std::io::{self, Write};
use std::net::TcpListener;
use std::os::fd::AsRawFd;

use nix::sys::signal::{signal, SigHandler, Signal};
use nix::unistd::{dup2, fork, ForkResult};

fn main() -> io::Result<()> {
    // Ignore SIGCHLD so the kernel cleans up finished children (no zombies).
    unsafe { signal(Signal::SIGCHLD, SigHandler::SigIgn) }.expect("signal failed");

    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!(
        "[parent {}] listening on 127.0.0.1:8080",
        std::process::id()
    );

    for stream in listener.incoming() {
        let stream = stream?;
        match unsafe { fork() }.expect("fork failed") {
            ForkResult::Parent { child } => {
                println!("[parent] client handed to child {child}");
                drop(stream); // the child has its own copy, close ours
            }
            ForkResult::Child => {
                dup2(stream.as_raw_fd(), 0).expect("dup2 stdin"); // socket is now stdin
                dup2(stream.as_raw_fd(), 1).expect("dup2 stdout"); // and stdout
                drop(stream); // fds 0 and 1 keep the connection open

                // stdout is the socket now, so log to stderr (still the terminal).
                log(format!("[child {}] serving a client", std::process::id()));
                io::copy(&mut io::stdin(), &mut io::stdout())?; // until the client hangs up
                io::stdout().flush()?;
                log(format!(
                    "[child {}] client left, exiting",
                    std::process::id()
                ));
                std::process::exit(0);
            }
        }
    }
    Ok(())
}

// One write per line, so lines from different children never get mixed together.
fn log(line: String) {
    let _ = io::stderr().write_all(format!("{line}\n").as_bytes());
}
