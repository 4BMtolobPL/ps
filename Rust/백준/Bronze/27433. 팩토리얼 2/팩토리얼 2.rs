use std::io::stdin;

fn main() {
    let mut factorial = vec![1, 1];

    for i in 2..=20 {
        factorial.push(factorial[i - 1] * i);
    }

    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();
    let n: usize = buf.trim().parse().unwrap();

    println!("{}", factorial[n]);
}
