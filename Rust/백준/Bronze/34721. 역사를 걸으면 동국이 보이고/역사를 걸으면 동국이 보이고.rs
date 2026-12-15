use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();
    let n: usize = buf.trim().parse().unwrap();

    print!("{}", "I love DGU\n".repeat(n));
}
