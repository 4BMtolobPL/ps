use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut out = String::new();
    for i in 1..buf.lines().count() {
        writeln!(out, "Case {i}: Sorting... done!").unwrap();
    }
    print!("{out}");
}
