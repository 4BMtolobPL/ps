use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    let n: i32 = buf.trim().parse().unwrap();

    if n == 0 {
        println!("YONSEI");
    } else {
        println!("Leading the Way to the Future");
    }
}
