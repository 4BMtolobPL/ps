use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    if buf.split_ascii_whitespace().all(|c| c == "0" || c == "1") {
        println!("S");
    } else {
        println!("F");
    }
}
