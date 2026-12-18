use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut iter = buf.lines().map(|line| {
        let (t, f, s, p, c): (u32, _, _, _, _) = {
            let mut iter = line.split_ascii_whitespace().map(|x| x.parse().unwrap());
            (
                iter.next().unwrap(),
                iter.next().unwrap(),
                iter.next().unwrap(),
                iter.next().unwrap(),
                iter.next().unwrap(),
            )
        };

        t * 6 + f * 3 + s * 2 + p + c * 2
    });

    println!("{} {}", iter.next().unwrap(), iter.next().unwrap());
}
