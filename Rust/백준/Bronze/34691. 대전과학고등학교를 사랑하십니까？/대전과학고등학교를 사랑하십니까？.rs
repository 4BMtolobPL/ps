use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut out = String::new();
    for line in buf.lines() {
        match line {
            "animal" => writeln!(out, "Panthera tigris").unwrap(),
            "flower" => writeln!(out, "Forsythia koreana").unwrap(),
            "tree" => writeln!(out, "Pinus densiflora").unwrap(),
            "end" => break,
            _ => unreachable!(),
        }
    }
    print!("{out}");
}
