use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    let b: i32 = buf.trim().parse().unwrap();
    println!("{}", b / 11 * 10);
}
