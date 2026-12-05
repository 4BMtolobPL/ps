use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());

    let (mut a, b): (i32, _) = (iter.next().unwrap(), iter.next().unwrap());

    let mut out = format!("{}.", a / b);
    let mut v = vec![];
    for _ in 0..1000 {
        if a % b == 0 {
            break;
        }
        a = (a % b) * 10;
        v.push((a / b).to_string());
    }
    out.push_str(&v.join(""));

    println!("{out}");
}
