use std::io::stdin;

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    match buf.trim() {
        "NLCS" => println!("North London Collegiate School"),
        "BHA" => println!("Branksome Hall Asia"),
        "KIS" => println!("Korea International School"),
        "SJA" => println!("St. Johnsbury Academy"),
        _ => unreachable!(),
    }
}
