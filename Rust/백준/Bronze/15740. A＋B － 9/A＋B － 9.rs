use std::{
    fmt::Display,
    io::{Read, stdin},
    ops::Add,
    str::FromStr,
};

fn main() {
    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let mut iter = buf.split_ascii_whitespace().map(|x| x.parse().unwrap());

    let (a, b): (BigInt, _) = (iter.next().unwrap(), iter.next().unwrap());

    println!("{}", a + b);
}

#[derive(Debug, PartialEq)]
struct BigInt {
    v: Vec<u8>,
    is_positive: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct ParseBigIntError;

impl FromStr for BigInt {
    type Err = ParseBigIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let is_positive = !s.starts_with('-');

        let v = s
            .trim_start_matches(['+', '-'])
            .as_bytes()
            .iter()
            .map(|x| x - 48)
            .collect();
        Ok(Self { v, is_positive })
    }
}

impl Add for BigInt {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let (bigger, smaller) = match self.partial_cmp(&rhs).unwrap() {
            std::cmp::Ordering::Equal | std::cmp::Ordering::Greater => (self, rhs),
            std::cmp::Ordering::Less => (rhs, self),
        };

        let is_positive = bigger.is_positive;

        let n = bigger.v.len();

        let mut out = vec![];
        if bigger.is_positive == smaller.is_positive {
            let mut bigger_iter = bigger.v.iter().rev();
            let mut smaller_iter = smaller.v.iter().rev();
            let mut carry = 0;

            for _ in 0..n {
                let l: u8 = *bigger_iter.next().unwrap_or(&0);
                let r: u8 = *smaller_iter.next().unwrap_or(&0);
                let sum = l + r + carry;
                carry = sum / 10;
                out.push(sum % 10);
            }

            if carry != 0 {
                out.push(carry);
            }
        } else {
            let mut bigger_iter = bigger.v.iter().rev();
            let mut smaller_iter = smaller.v.iter().rev();
            let mut carry = 0;

            for _ in 0..n {
                let l: i8 = *bigger_iter.next().unwrap_or(&0) as i8;
                let r: i8 = *smaller_iter.next().unwrap_or(&0) as i8;
                let sum = l + 10 - r + carry;
                carry = if l >= r - carry { 0 } else { -1 };
                out.push((sum % 10) as u8);
            }
        }

        let mut end_zero_index = out.len();

        while end_zero_index > 1 && out[end_zero_index - 1] == 0 {
            end_zero_index -= 1;
        }

        Self {
            v: out[..end_zero_index].iter().rev().copied().collect(),
            is_positive,
        }
    }
}

impl PartialOrd for BigInt {
    /// 부호 관계 없이 v만 비교
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if self.v.len() != other.v.len() {
            return self.v.len().partial_cmp(&other.v.len());
        }

        for (l, r) in self.v.iter().zip(other.v.iter()) {
            if l == r {
                continue;
            } else {
                return l.partial_cmp(r);
            }
        }

        Some(std::cmp::Ordering::Equal)
    }
}

impl Display for BigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if !self.is_positive && !(self.v.len() == 1 && self.v[0] == 0) {
            write!(f, "-").unwrap();
        };
        write!(
            f,
            "{}",
            self.v.iter().map(|x| (x + 48) as char).collect::<String>()
        )
    }
}
