use std::collections::HashMap;
use std::fmt::Write;
use std::io::{Read, stdin};

fn main() {
    let map = HashMap::from([
        ("Algorithm", "204"),
        ("DataAnalysis", "207"),
        ("ArtificialIntelligence", "302"),
        ("CyberSecurity", "B101"),
        ("Network", "303"),
        ("Startup", "501"),
        ("TestStrategy", "105"),
    ]);

    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut out = String::new();
    for line in buf.lines().skip(1) {
        writeln!(out, "{}", map.get(line).unwrap()).unwrap();
    }

    print!("{out}");
}
