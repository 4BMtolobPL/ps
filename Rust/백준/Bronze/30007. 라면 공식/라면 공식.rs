use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut out = String::new();
    for line in buf.lines().skip(1) {
        let mut iter = line
            .split_ascii_whitespace()
            .map(|x| x.parse::<i32>().unwrap());
        let a = iter.next().unwrap();
        let b = iter.next().unwrap();
        let x = iter.next().unwrap();

        writeln!(out, "{}", a * (x - 1) + b).unwrap();
    }
    print!("{out}");
}
