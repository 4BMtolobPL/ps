use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();
    let (a, b, c, d) = {
        let mut iter = buf
            .split_ascii_whitespace()
            .map(|x| x.parse::<i32>().unwrap());
        (
            iter.next().unwrap(),
            iter.next().unwrap(),
            iter.next().unwrap(),
            iter.next().unwrap(),
        )
    };

    match (a + c).cmp(&(b + d)) {
        std::cmp::Ordering::Equal => println!("Either"),
        std::cmp::Ordering::Greater => println!("Yongdap"),
        std::cmp::Ordering::Less => println!("Hanyang Univ."),
    }
}
