use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let id = buf.trim();

    println!(":fan::fan::fan:\n:fan::{id}::fan:\n:fan::fan::fan:");
}
