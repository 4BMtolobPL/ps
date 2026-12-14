use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    match buf.chars().next().unwrap() {
        'M' => println!("MatKor"),
        'C' => println!("CyKor"),
        'W' => println!("WiCys"),
        'A' => println!("AlKor"),
        '$' => println!("$clear"),
        _ => unreachable!(),
    }
}
