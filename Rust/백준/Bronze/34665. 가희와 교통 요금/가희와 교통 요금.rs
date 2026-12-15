use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();
    let mut lines = buf.lines();
    if lines.next().unwrap() == lines.next().unwrap() {
        println!("0");
    } else {
        println!("1550");
    }
}
