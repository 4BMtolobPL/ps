use std::{fmt::Display, io::stdin, ops::Mul};

fn main() {
    let mut buf = String::new();
    stdin().read_line(&mut buf).unwrap();

    let (a, b) = {
        let mut iter = buf.split_ascii_whitespace().map(BigInt::new);
        (iter.next().unwrap(), iter.next().unwrap())
    };
    println!("{}", a * b);
}

#[derive(Debug)]
struct BigInt {
    data: Vec<u64>,
}

impl BigInt {
    fn new(s: &str) -> Self {
        let v: Vec<char> = s.chars().collect();
        let data: Vec<u64> = v
            .rchunks(19)
            .map(|chunk| chunk.iter().collect::<String>())
            .map(|s| s.parse().unwrap())
            .collect();
        Self { data }
    }

    fn trim_end(&mut self) {
        for i in (1..self.data.len()).rev() {
            if self.data[i] != 0 {
                break;
            }
            self.data.pop();
        }
    }
}

impl Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut iter = self.data.iter().rev();
        write!(f, "{}", iter.next().unwrap()).unwrap();
        for i in iter {
            write!(f, "{i:019}").unwrap();
        }

        Ok(())
    }
}

impl Mul for BigInt {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut out: Vec<u64> = vec![0; self.data.len() + rhs.data.len()];
        for (l_index, l) in self.data.iter().enumerate() {
            let mut carry: u128 = 0;

            for (r_index, r) in rhs.data.iter().enumerate() {
                let mul = *l as u128 * *r as u128;
                let sum = out[l_index + r_index] as u128 + mul + carry;
                // l * r + carry + out에 들어있던 값
                // 999_999_999 * 999_999_999 + 999_999_999 + 999_999_999 = 999_999_999_999_999_999
                // carry는 반드시 999_999_999보다 작거나 같다.

                out[l_index + r_index] = (sum % 10_000_000_000_000_000_000) as u64;
                carry = sum / 10_000_000_000_000_000_000;
            }

            while carry > 0 {
                out[l_index + rhs.data.len()] += (carry % 10_000_000_000_000_000_000) as u64;
                carry /= 10_000_000_000_000_000_000
            }
        }

        let mut result = Self { data: out };

        result.trim_end();
        result
    }
}
