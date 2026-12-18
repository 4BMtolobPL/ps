use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut out = String::new();
    for i in buf.split_ascii_whitespace().skip(1) {
        writeln!(out, "{i} {i}").unwrap();
    }
    print!("{out}")
}
