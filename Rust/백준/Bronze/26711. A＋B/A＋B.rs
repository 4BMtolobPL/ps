use std::fmt::Display;
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();
    let (a, b) = {
        let mut iter = buf.lines().map(BigInt::new);
        (iter.next().unwrap(), iter.next().unwrap())
    };

    println!("{}", add(a, b));
}

fn add(mut lhs: BigInt, mut rhs: BigInt) -> BigInt {
    if lhs.data.len() >= rhs.data.len() {
        lhs.add(&rhs);
        lhs
    } else {
        rhs.add(&lhs);
        rhs
    }
}

struct BigInt {
    data: Vec<u64>,
}

impl BigInt {
    fn new(s: &str) -> Self {
        let v: Vec<char> = s.chars().collect();
        let data = v
            .rchunks(18)
            .map(|chunk| chunk.iter().collect::<String>())
            .map(|s| s.parse().unwrap())
            .collect();

        Self { data }
    }

    fn add(&mut self, other: &Self) {
        let mut carry = 0;

        for i in 0..other.data.len() {
            self.data[i] += other.data[i] + carry;
            carry = self.data[i] / 1_000_000_000_000_000_000;
            self.data[i] %= 1_000_000_000_000_000_000;
        }

        for i in other.data.len()..self.data.len() {
            if carry == 0 {
                break;
            }

            if self.data[i] == 999_999_999_999_999_999 {
                self.data[i] = 0;
            } else {
                self.data[i] += 1;
                carry = 0;
            }
        }

        if carry != 0 {
            self.data.push(1);
        }
    }
}

impl Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut iter = self.data.iter().rev();

        write!(f, "{}", iter.next().unwrap()).unwrap();

        for i in iter {
            write!(f, "{:018}", i).unwrap();
        }

        Ok(())
    }
}
