use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    let (n, a, b): (i32, _, _) = {
        let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());
        (
            iter.next().unwrap(),
            iter.next().unwrap(),
            iter.next().unwrap(),
        )
    };

    if n <= b && b < a {
        println!("Subway");
    } else if n > b || a < b {
        println!("Bus");
    } else {
        println!("Anything");
    }
}
