use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let n: i32 = buf.trim().parse().unwrap();

    println!("{} {}", 2024 + ((n * 7) / 12), (n * 7) % 12 + 1);
}
