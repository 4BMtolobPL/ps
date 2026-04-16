use std::io;
use std::io::Read;

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();

    let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());
    let n: usize = iter.next().unwrap();
    let sum: usize = iter.sum();

    if (n / 2) >= sum {
        println!("Junhee is not cute!");
    } else {
        println!("Junhee is cute!");
    }
}
