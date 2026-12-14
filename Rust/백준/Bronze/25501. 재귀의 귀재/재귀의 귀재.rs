use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut out = String::new();
    for line in buf.lines().skip(1) {
        let v: Vec<char> = line.chars().collect();

        let forward = v[..=(v.len() / 2)].iter();
        let backward = v[(v.len() / 2)..].iter().rev();

        let is_palindrome = if forward.zip(backward).all(|(l, r)| l == r) {
            1
        } else {
            0
        };

        let mut count = v
            .iter()
            .zip(v.iter().rev())
            .take((v.len() / 2) + 1)
            .take_while(|(a, b)| a == b)
            .count();

        if is_palindrome == 0 {
            count += 1;
        }

        writeln!(out, "{is_palindrome} {count}").unwrap();
    }
    print!("{out}");
}
