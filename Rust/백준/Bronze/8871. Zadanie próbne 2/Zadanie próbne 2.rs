use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let n = buf.trim().parse::<u32>().unwrap() + 1;
    println!("{} {}", n * 2, n * 3);
}
