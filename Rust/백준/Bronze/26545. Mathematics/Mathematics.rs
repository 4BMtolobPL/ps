use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    println!(
        "{}",
        buf.split_ascii_whitespace()
            .skip(1)
            .map(|x| x.parse::<i32>().unwrap())
            .sum::<i32>()
    );
}
