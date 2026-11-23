// Rust in one file: ownership, borrowing, Option, Result and match.

fn length(text: &str) -> usize {
    text.len() // borrows the text, does not take it
}

fn parse_port(text: &str) -> Result<u16, String> {
    match text.parse() {
        Ok(port) => Ok(port),
        Err(_) => Err(format!("not a port: {text}")),
    }
}

fn main() {
    let name = String::from("Tokio");
    // Borrow: `name` is still ours afterwards.
    let borrowed = length(&name);
    // Move: `moved` owns the text now, `name` is gone.
    let moved = name;
    // println!("{name}"); // would not compile: value moved
    println!("{moved} has {borrowed} letters");

    let ports = ["8080", "hello"];
    for p in ports {
        match parse_port(p) {
            Ok(port) => println!("port {port}"),
            Err(e) => println!("error: {e}"),
        }
    }

    // Some(value) or None, never null
    let first = ports.first();
    if let Some(p) = first {
        println!("first is {p}");
    }
}
