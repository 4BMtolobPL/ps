use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();
    let (s, f) = {
        let mut iter = buf
            .split_ascii_whitespace()
            .map(|x| x.parse::<i32>().unwrap());
        (iter.next().unwrap(), iter.next().unwrap())
    };

    if s <= f {
        println!("high speed rail");
    } else {
        println!("flight");
    }
}
