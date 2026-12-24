use crate::Result;

#[inline]
pub(super) fn share(amount: u64, part: u64, whole: u64) -> u64 {
    if whole == 0 || part == 0 {
        return 0;
    }
    if part >= whole {
        return amount;
    }
    match amount.checked_mul(part) {
        Some(product) => product / whole,
        None => (u128::from(amount) * u128::from(part) / u128::from(whole)) as u64,
    }
}

#[inline]
pub(super) fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

/// `n * part / of`, the remainder settled by one draw on `key`.
#[inline]
pub(super) fn fraction(n: u64, part: u64, of: u64, key: u64) -> u64 {
    if n == 0 || part == 0 || of == 0 {
        return 0;
    }
    let p = u128::from(n) * u128::from(part);
    let of = u128::from(of);
    let whole = p / of;
    let up = u128::from(mix(key)) % of < p % of;
    u64::try_from(whole + u128::from(up)).unwrap_or(u64::MAX)
}

const UNIT: u128 = 1_000_000_000_000;

/// The members of `n` that a per-turn chance of `per_million` reaches in `times` turns.
pub(super) fn reached(n: u64, per_million: u64, times: u64, key: u64) -> u64 {
    if n == 0 || per_million == 0 || times == 0 {
        return 0;
    }
    if per_million >= 1_000_000 {
        return n;
    }
    let mut left = UNIT;
    let mut base = UNIT - UNIT / 1_000_000 * u128::from(per_million);
    let mut k = times;
    while k > 0 && left > 0 {
        if k & 1 == 1 {
            left = left * base / UNIT;
        }
        base = base * base / UNIT;
        k >>= 1;
    }
    let p = u128::from(n) * (UNIT - left);
    let up = u128::from(mix(key)) % UNIT < p % UNIT;
    u64::try_from(p / UNIT + u128::from(up)).unwrap_or(n).min(n)
}

#[derive(Default, Clone, Copy)]
pub(super) struct Claims {
    pub requested: u64,
    pub paid: u64,
    residual: u64,
}

impl Claims {
    pub fn ask(&mut self, amount: u64) -> Result<()> {
        self.requested = self.requested.checked_add(amount).ok_or("aggregate demand overflow")?;
        Ok(())
    }

    #[inline]
    pub fn award(&mut self, amount: u64, supply: u64) -> u64 {
        let grant = if self.requested <= supply {
            amount
        } else {
            let product = u128::from(amount) * u128::from(supply) + u128::from(self.residual);
            let divisor = u128::from(self.requested);
            self.residual = (product % divisor) as u64;
            (product / divisor) as u64
        };
        self.paid += grant;
        grant
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rival_claims_share_the_one_supply() {
        for supply in [0, 1, 5, 6, 7, u64::MAX] {
            let mut claims = Claims::default();
            for n in [3, 1, 2] {
                claims.ask(n).unwrap();
            }
            for n in [3, 1, 2] {
                assert!(claims.award(n, supply) <= n);
            }
            assert_eq!(claims.paid, supply.min(6));
        }
    }
    #[test]
    fn large_proportions_are_integer_exact() {
        assert_eq!(share(u64::MAX, 3, 5), (u64::MAX / 5) * 3);
        let mut claims = Claims::default();
        claims.ask(u64::MAX).unwrap();
        assert!(claims.ask(1).is_err());
        assert_eq!(claims.award(u64::MAX - 1, u64::MAX - 1), u64::MAX - 2);
        assert_eq!(claims.award(1, u64::MAX - 1), 1);
    }
    #[test]
    fn a_days_chance_compounds_the_turns_chance() {
        assert_eq!(reached(1_000_000, 500_000, 1, 0), 500_000);
        assert_eq!(reached(1_000_000, 500_000, 2, 0), 750_000);
        assert_eq!(reached(10, 1_000_000, 3, 0), 10);
        assert_eq!(reached(10, 0, 3, 0), 0);
        let most = reached(1_000_000, 25_000, 1440, 7);
        assert!(most > 999_990 && most <= 1_000_000);
        assert_eq!(fraction(10, 1440, 720, 3), 20);
        assert!([4, 5].contains(&fraction(3, 1440, 1000, 3)));
    }
}
