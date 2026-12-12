use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    print!("{}", buf.to_ascii_uppercase());
}
