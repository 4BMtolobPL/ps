use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let (t, s) = {
        let mut iter = buf
            .split_ascii_whitespace()
            .map(|x| x.parse::<i32>().unwrap());
        (iter.next().unwrap(), iter.next().unwrap())
    };

    if (12..=16).contains(&t) && s == 0 {
        println!("320");
    } else {
        println!("280");
    }
}
