use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let lines = buf.lines().skip(1);

    let mut out = String::new();

    for line in lines {
        let mut iter = line.split(',');

        let (a, b): (i32, i32) = (
            iter.next().unwrap().parse().unwrap(),
            iter.next().unwrap().parse().unwrap(),
        );
        writeln!(&mut out, "{}", a + b).unwrap();
    }
    print!("{out}");
}
