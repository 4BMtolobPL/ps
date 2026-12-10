use std::{fmt::Display, io::stdin};

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    let (a, b) = {
        let mut iter = buf.split_ascii_whitespace().map(BigInt::new);
        (iter.next().unwrap(), iter.next().unwrap())
    };
    println!("{}", a.add(&b));
}

struct BigInt {
    data: Vec<u32>,
}

impl BigInt {
    fn new(s: &str) -> Self {
        let v: Vec<char> = s.chars().collect();
        let data: Vec<u32> = v
            .rchunks(9)
            .map(|chunk| chunk.iter().collect::<String>())
            .map(|s| s.parse().unwrap())
            .collect();
        Self { data }
    }

    fn add(&self, other: &Self) -> Self {
        let (lhs, rhs) = {
            if self.data.len() >= other.data.len() {
                (self, other)
            } else {
                (other, self)
            }
        };
        let mut out = lhs.data.clone();

        let mut carry = 0;
        for i in 0..rhs.data.len() {
            out[i] += rhs.data[i] + carry;
            if out[i] > 999_999_999 {
                carry = 1;
                out[i] -= 1_000_000_000;
            } else {
                carry = 0;
            }
        }

        if carry > 0 {
            for item in out.iter_mut().skip(rhs.data.len()) {
                *item += carry;
                if *item > 999_999_999 {
                    carry = 1;
                    *item -= 1_000_000_000;
                } else {
                    carry = 0;
                    break;
                }
            }

            if carry > 0 {
                out.push(1);
            }
        }

        Self { data: out }
    }
}

impl Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut iter = self.data.iter().rev();
        write!(f, "{}", iter.next().unwrap()).unwrap();
        for i in iter {
            write!(f, "{i:09}").unwrap();
        }

        Ok(())
    }
}
