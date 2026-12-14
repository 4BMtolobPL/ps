use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let (mut s, mut b, mut l, mut p) = (0, 0, 0, 0);

    for line in buf.lines().skip(1) {
        let mut iter = line.split_ascii_whitespace();
        let card = iter.next().unwrap();
        let count: i32 = iter.next().unwrap().parse().unwrap();

        match card {
            "STRAWBERRY" => s += count,
            "BANANA" => b += count,
            "LIME" => l += count,
            "PLUM" => p += count,
            _ => unreachable!(),
        }
    }

    if [s, b, l, p].contains(&5) {
        println!("YES");
    } else {
        println!("NO");
    }
}
