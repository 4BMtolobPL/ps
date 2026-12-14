use std::fmt::Write;
use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let n = buf.trim().parse().unwrap();

    let sum: u32 = (1..=n).sum();

    let mut out = String::new();
    writeln!(&mut out, "{sum}").unwrap();
    writeln!(&mut out, "{}", sum.pow(2)).unwrap();
    writeln!(&mut out, "{}", (1..=n).map(|x| x.pow(3)).sum::<u32>()).unwrap();

    print!("{out}");
}
