use std::fmt::Write;
use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let n = buf.trim().parse().unwrap();

    let mut out = String::new();
    for i in 1..=n {
        writeln!(&mut out, "Hello World, Judge {}!", i).unwrap();
    }

    print!("{out}");
}
