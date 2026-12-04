use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());

    let n: i32 = iter.next().unwrap();

    let mut out = String::new();
    for _ in 0..n {
        let (x1, y1, r1, x2, y2, r2) = (
            iter.next().unwrap(),
            iter.next().unwrap(),
            iter.next().unwrap(),
            iter.next().unwrap(),
            iter.next().unwrap(),
            iter.next().unwrap(),
        );

        let ans = if x1 == x2 && y1 == y2 {
            if r1 == r2 { -1 } else { 0 }
        } else {
            let d = (x1 - x2) * (x1 - x2) + (y1 - y2) * (y1 - y2);
            let l = (r1 - r2) * (r1 - r2);
            let r = (r1 + r2) * (r1 + r2);

            if l < d && d < r {
                2
            } else if l == d || d == r {
                1
            } else {
                0
            }
        };

        writeln!(&mut out, "{ans}").unwrap();
    }

    print!("{out}");
}
