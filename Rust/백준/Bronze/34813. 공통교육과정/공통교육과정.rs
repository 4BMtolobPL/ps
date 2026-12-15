use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    match buf.chars().next().unwrap() {
        'F' => println!("Foundation"),
        'C' => println!("Claves"),
        'V' => println!("Veritas"),
        'E' => println!("Exploration"),
        _ => unreachable!(),
    }
}
