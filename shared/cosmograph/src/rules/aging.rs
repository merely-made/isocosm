use super::Aging;
use crate::schema::Tick;

const ONE: u128 = 1 << 63;
const PER: u128 = 1_000_000_000_000;
const YEARS: u32 = 4096;

fn times(a: u128, b: u128) -> u128 {
    (a * b) >> 63
}

fn power(mut base: u128, mut n: u64) -> u128 {
    let mut out = ONE;
    while n > 0 {
        if n & 1 == 1 {
            out = times(out, base);
        }
        base = times(base, base);
        n >>= 1;
    }
    out
}

impl Aging {
    pub fn falls_after(&self, age: Tick, u: u64) -> Option<Tick> {
        let year = self.year.max(1);
        let u = u128::from(u >> 1);
        let (mut alive, mut at) = (ONE, age.max(self.maturity));
        for _ in 0..YEARS {
            let years = (at - self.maturity) / year;
            let end = self.maturity + (years + 1) * year;
            let n = end - at;
            let odds = u128::from(self.per_tick(at).unwrap_or(0)).min(PER);
            if odds == 0 && self.per_million_per_year == 0 {
                return None;
            }
            let each = ONE - odds * ONE / PER;
            let left = times(alive, power(each, n));
            if left > u {
                alive = left;
                at = end;
                continue;
            }
            let (mut low, mut high) = (1, n);
            while low < high {
                let mid = low + (high - low) / 2;
                if times(alive, power(each, mid)) <= u {
                    high = mid;
                } else {
                    low = mid + 1;
                }
            }
            return Some(at + low - 1 - age);
        }
        None
    }
}
