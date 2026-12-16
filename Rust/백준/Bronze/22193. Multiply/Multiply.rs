use std::{
    fmt::Display,
    io::{Read, stdin},
    ops::Mul,
};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut iter = buf.split_whitespace();
    let n: u32 = iter.next().unwrap().parse().unwrap();
    let m: u32 = iter.next().unwrap().parse().unwrap();

    if n < 19 && m < 19 {
        let a: u64 = iter.next().unwrap().parse().unwrap();
        let b: u64 = iter.next().unwrap().parse().unwrap();
        println!("{}", (a as u128) * (b as u128));
    } else if m < 19 {
        let a: BigInt = BigInt::new(iter.next().unwrap());
        let b: u64 = iter.next().unwrap().parse().unwrap();
        println!("{}", a.mul_u64(b));
    } else if n < 19 {
        let a: u64 = iter.next().unwrap().parse().unwrap();
        let b: BigInt = BigInt::new(iter.next().unwrap());
        println!("{}", b.mul_u64(a));
    } else {
        let a: BigInt = BigInt::new(iter.next().unwrap());
        let b: BigInt = BigInt::new(iter.next().unwrap());

        println!("{}", a * b);
    }
}

#[derive(Debug)]
struct BigInt {
    data: Vec<u64>,
}

impl BigInt {
    fn new(s: &str) -> Self {
        let v: Vec<char> = s.chars().collect();
        let data: Vec<u64> = v
            .rchunks(18)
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

    fn mul_u64(&self, multiplier: u64) -> Self {
        let multiplier = multiplier as u128;
        let mut data = vec![];

        let mut carry = 0;
        for i in self.data.iter() {
            let r = (*i as u128) * multiplier + carry;
            data.push((r % 1_000_000_000_000_000_000) as u64);
            carry = r / 1_000_000_000_000_000_000;
        }

        Self { data }
    }
}

impl Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut iter = self.data.iter().rev();
        write!(f, "{}", iter.next().unwrap()).unwrap();
        for i in iter {
            write!(f, "{i:018}").unwrap();
        }

        Ok(())
    }
}

impl Mul for BigInt {
    type Output = Self;

    /// l * r + carry + out에 들어있던 값
    /// 999_999_999_999_999_999 * 999_999_999_999_999_999 + 999_999_999_999_999_999 + 999_999_999_999_999_999
    /// = 999_999_999_999_999_999_999_999_999_999_999_999
    /// carry는 반드시 999_999_999_999_999_999 보다 작거나 같다.
    fn mul(self, rhs: Self) -> Self::Output {
        let mut out: Vec<u64> = vec![0; self.data.len() + rhs.data.len()];
        for (l_index, l) in self.data.iter().enumerate() {
            let mut carry: u128 = 0;

            for (r_index, r) in rhs.data.iter().enumerate() {
                let sum = out[l_index + r_index] as u128 + (*l as u128 * *r as u128) + carry;

                out[l_index + r_index] = (sum % 1_000_000_000_000_000_000) as u64;
                carry = sum / 1_000_000_000_000_000_000;
            }

            if carry > 0 {
                // l_index + rhs.data.len()에는 처음 쓰기 일테니까 최대를 넘지 않겠지?
                out[l_index + rhs.data.len()] += carry as u64;
            }
        }

        let mut result = Self { data: out };

        result.trim_end();
        result
    }
}
