use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    match buf.chars().next().unwrap() {
        'N' | 'n' => println!("Naver D2"),
        _ => println!("Naver Whale"),
    }
}
