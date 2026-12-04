use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut v = vec![];

    for i in 0..10 {
        let first = i;
        let mut last = (first * i) % 10;
        let mut l = vec![first];

        while first != last {
            l.push(last);
            last = (last * i) % 10;
        }

        v.push(l);
    }

    v[0][0] = 10;

    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();
    let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());
    let n = iter.next().unwrap();

    let mut out = String::new();
    for _ in 0..n {
        let (a, b) = (iter.next().unwrap(), iter.next().unwrap());
        let ans = v[a % 10][(b - 1) % v[a % 10].len()];

        writeln!(&mut out, "{ans}").unwrap();
    }
    print!("{out}");
}
