use std::fmt::Write;
use std::io;
use std::io::Read;

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();

    let mut out = String::new();
    for line in buf.lines() {
        if line == "#" {
            break;
        }

        let mut sum = 0;
        let mut m = 1;
        for c in line.chars().rev() {
            let a = match c {
                '-' => 0,
                '\\' => 1,
                '(' => 2,
                '@' => 3,
                '?' => 4,
                '>' => 5,
                '&' => 6,
                '%' => 7,
                '/' => -1,
                _ => unreachable!(),
            };

            sum += a * m;
            m *= 8;
        }

        writeln!(&mut out, "{sum}").unwrap();
    }

    print!("{out}");
}
