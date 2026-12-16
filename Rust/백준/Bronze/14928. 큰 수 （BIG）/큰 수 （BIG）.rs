use std::{
    io::{Read, stdin},
    str::FromStr,
};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();
    let n: BigUInt = buf.trim().parse().unwrap();

    println!("{}", n.rem_u32(20000303));
}

struct BigUInt {
    data: Vec<u32>,
}

impl BigUInt {
    fn rem_u32(&self, divisor: u32) -> u32 {
        let divisor = divisor as u64;

        let mut iter = self.data.iter().rev();
        let mut left: u64 = *iter.next().unwrap() as u64;
        for i in iter {
            left = (left * 1_000_000_000 + (*i as u64)) % divisor;
        }

        left as u32
    }
}

#[derive(Debug)]
struct ParseBigUIntError;

impl FromStr for BigUInt {
    type Err = ParseBigUIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let v: Vec<char> = s.chars().collect();
        let data = v
            .rchunks(9)
            .map(|chunk| chunk.iter().collect::<String>())
            .map(|s| s.parse().unwrap())
            .collect();

        Ok(Self { data })
    }
}
