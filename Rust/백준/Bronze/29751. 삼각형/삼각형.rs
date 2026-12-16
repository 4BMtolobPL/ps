use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    let mut iter = buf
        .split_ascii_whitespace()
        .map(|x| x.parse::<f64>().unwrap());
    let w = iter.next().unwrap();
    let h = iter.next().unwrap();

    println!("{:.1}", w * h / 2.0);
}
