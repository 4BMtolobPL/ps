use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let lines = buf.lines().skip(1);

    let mut out = String::new();
    for line in lines {
        if line.len() >= 6 && line.len() <= 9 {
            writeln!(&mut out, "yes").unwrap();
        } else {
            writeln!(&mut out, "no").unwrap();
        }
    }

    print!("{out}");
}
