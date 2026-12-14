use std::collections::HashMap;
use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut out = String::new();
    'outer: for line in buf.lines().skip(2).step_by(2) {
        let mut map = HashMap::new();
        let mut v = vec![];

        for mbti in line.split_ascii_whitespace() {
            let count = map.entry(mbti).or_insert(0);
            *count += 1;
            if *count >= 3 {
                writeln!(out, "0").unwrap();
                continue 'outer;
            }
            v.push(mbti);
        }

        let mut count = 8;

        for i in 0..(v.len() - 2) {
            for j in (i + 1)..(v.len() - 1) {
                for k in (j + 1)..v.len() {
                    count = count.min(get_distance(v[i], v[j], v[k]));

                    if count == 0 {
                        break;
                    }
                }
            }
        }

        writeln!(out, "{count}").unwrap();
    }

    print!("{out}");
}

fn get_distance(a: &str, b: &str, c: &str) -> usize {
    a.chars()
        .zip(b.chars())
        .zip(c.chars())
        .filter(|((a, b), c)| !(a == b && b == c))
        .count()
        * 2
}
