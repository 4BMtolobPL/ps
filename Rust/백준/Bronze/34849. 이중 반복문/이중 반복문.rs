use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let n: u32 = buf.trim().parse().unwrap();

    if n <= 10000 {
        println!("Accepted");
    } else {
        println!("Time limit exceeded");
    }
}
