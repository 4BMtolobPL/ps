use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let x: i32 = buf.trim().parse().unwrap();

    if x >= 6 {
        println!("Success!");
    } else {
        println!("Oh My God!");
    }
}
