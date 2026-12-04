use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());
    let n: i64 = iter.next().unwrap();
    let m = iter.next().unwrap();

    if n == m {
        println!("1");
    } else {
        println!("0");
    }
}
