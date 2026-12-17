use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let (r, s): (u32, _) = {
        let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());
        (iter.next().unwrap(), iter.next().unwrap())
    };

    println!("{}", (r * 8) + (s * 3) - 28);
}
