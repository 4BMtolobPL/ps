use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let n: usize = buf.trim().parse().unwrap();
    println!("{}{}", "V".repeat(n / 5), "I".repeat(n % 5));
}
