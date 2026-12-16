use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    println!(
        "{}",
        buf.split_ascii_whitespace()
            .map(|x| x.parse::<i32>().unwrap())
            .sum::<i32>()
            * 5
    );
}
