use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let s = buf.split_ascii_whitespace().nth(1).unwrap();
    println!("{}", s.matches(&['a', 'i', 'u', 'e', 'o']).count());
}
