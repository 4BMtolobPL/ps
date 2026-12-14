use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    match buf.trim() {
        "SONGDO" => println!("HIGHSCHOOL"),
        "CODE" => println!("MASTER"),
        "2023" => println!("0611"),
        "ALGORITHM" => println!("CONTEST"),
        _ => unreachable!(),
    }
}
