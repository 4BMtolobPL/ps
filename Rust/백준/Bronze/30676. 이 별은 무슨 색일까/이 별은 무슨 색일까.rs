use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    let n: i32 = buf.trim().parse().unwrap();

    if (380..425).contains(&n) {
        println!("Violet");
    } else if (425..450).contains(&n) {
        println!("Indigo")
    } else if (450..495).contains(&n) {
        println!("Blue")
    } else if (495..570).contains(&n) {
        println!("Green")
    } else if (570..590).contains(&n) {
        println!("Yellow")
    } else if (590..620).contains(&n) {
        println!("Orange")
    } else if (620..=780).contains(&n) {
        println!("Red")
    }
}
