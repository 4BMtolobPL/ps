use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());

    let n = iter.next().unwrap();

    let mut out = String::new();
    for i in 0..n {
        let (a, b) = (iter.next().unwrap(), iter.next().unwrap());
        writeln!(&mut out, "Case #{}: {a} + {b} = {}", i + 1, a + b).unwrap();
    }
    print!("{out}");
}
