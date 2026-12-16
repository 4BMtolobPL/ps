use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();
    let n: u32 = buf.trim().parse().unwrap();

    println!("{}", n.pow(3));
}
