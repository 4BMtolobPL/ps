use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    let (a, b, c): (i32, _, _) = {
        let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());
        (
            iter.next().unwrap(),
            iter.next().unwrap(),
            iter.next().unwrap(),
        )
    };

    if a == b && b == c {
        println!("{}", 10000 + a * 1000);
    } else if a == b || a == c {
        println!("{}", 1000 + a * 100);
    } else if b == c {
        println!("{}", 1000 + b * 100);
    } else {
        println!("{}", a.max(b).max(c) * 100);
    }
}
