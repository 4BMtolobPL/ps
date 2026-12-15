use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    if buf
        .split_ascii_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .sum::<i32>()
        <= 1500
    {
        println!("Yes");
    } else {
        println!("No");
    }
}
