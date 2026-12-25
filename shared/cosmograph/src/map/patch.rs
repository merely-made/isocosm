use crate::{schema::Id, simulation::Genesis};
use std::fmt;

const CONSONANTS: [&str; 24] = [
    "b", "d", "f", "g", "h", "j", "k", "l", "m", "n", "p", "r", "s", "t", "v", "w", "y", "z", "ch", "kh", "sh", "th", "dr", "br",
];
const VOWELS: [&str; 10] = ["a", "e", "i", "o", "u", "ae", "ai", "ei", "ou", "oa"];
const HARD: usize = 16;
const SOFT: usize = 4;
const WORDS: u64 = (HARD * SOFT * HARD) as u64;
const HALF: u32 = 15;
const MASK: u64 = (1 << HALF) - 1;
const ROUNDS: u64 = 4;
pub const PATCHES: u64 = 1 << (2 * HALF);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address(pub [String; 3]);

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c] = &self.0;
        write!(f, "{a} {b} {c}")
    }
}

impl std::str::FromStr for Address {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let mut words = text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(str::to_lowercase);
        match (words.next(), words.next(), words.next(), words.next()) {
            (Some(a), Some(b), Some(c), None) => Ok(Self([a, b, c])),
            _ => Err("a patch's address is three words".into()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Words {
    seed: u64,
    hard: [&'static str; HARD],
    soft: [&'static str; SOFT],
    turn: usize,
}

fn drawn<const N: usize>(seed: u64, domain: &str, from: &[&'static str]) -> [&'static str; N] {
    let mut pool = from.to_vec();
    std::array::from_fn(|i| pool.remove((crate::draw(seed, domain, &[i as u64]) % pool.len() as u64) as usize))
}

impl Words {
    #[must_use]
    pub fn of(seed: u64) -> Self {
        Self {
            seed,
            hard: drawn(seed, "patch:consonants", &CONSONANTS),
            soft: drawn(seed, "patch:vowels", &VOWELS),
            turn: (crate::draw(seed, "patch:turn", &[]) % SOFT as u64) as usize,
        }
    }

    #[must_use]
    pub fn word(&self, index: u64) -> String {
        let n = (index % WORDS) as usize;
        let (a, b, c) = (n / (HARD * SOFT), n / HARD % SOFT, n % HARD);
        let (hard, soft) = (&self.hard, &self.soft);
        [hard[a], soft[b], hard[c], soft[(a + c + self.turn) % SOFT], hard[(a + b + c) % HARD]].concat()
    }

    fn index(&self, word: &str) -> Option<u64> {
        (0..WORDS).find(|&n| self.word(n) == word)
    }

    fn mixed(&self, half: u64, round: u64) -> u64 {
        crate::draw(self.seed, "patch:address", &[round, half]) & MASK
    }

    #[must_use]
    pub fn address(&self, site: Id) -> Option<Address> {
        if site >= PATCHES {
            return None;
        }
        let (mut a, mut b) = (site >> HALF, site & MASK);
        for round in 0..ROUNDS {
            (a, b) = (b, a ^ self.mixed(b, round));
        }
        let at = a << HALF | b;
        Some(Address([at / WORDS / WORDS, at / WORDS, at].map(|n| self.word(n))))
    }

    #[must_use]
    pub fn site(&self, address: &Address) -> Option<Id> {
        let mut at = 0;
        for word in &address.0 {
            at = at * WORDS + self.index(word)?;
        }
        let (mut a, mut b) = (at >> HALF, at & MASK);
        for round in (0..ROUNDS).rev() {
            (a, b) = (b ^ self.mixed(a, round), a);
        }
        Some(a << HALF | b)
    }
}

impl Genesis {
    #[must_use]
    pub fn address(&self, site: Id) -> Option<Address> {
        self.contains_site(site).then(|| Words::of(self.seed).address(site)).flatten()
    }

    #[must_use]
    pub fn site_at(&self, address: &Address) -> Option<Id> {
        Words::of(self.seed).site(address).filter(|site| self.contains_site(*site))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_patch_has_its_own_address_and_the_address_finds_it() {
        let words = Words::of(1403);
        let far = PATCHES - 1;
        let sites = (0..2000).chain([1 << 14, 1 << 28, far]);
        let mut seen = BTreeSet::new();
        for site in sites {
            let address = words.address(site).unwrap();
            assert_eq!(words.site(&address), Some(site), "{address}");
            assert!(seen.insert(address));
        }
        assert_eq!(words.address(PATCHES), None);
    }

    #[test]
    fn one_wrong_letter_never_names_another_word() {
        let words = Words::of(7);
        let whole = |n: usize| {
            let (a, b, c) = (n / (HARD * SOFT), n / HARD % SOFT, n % HARD);
            [a, b, c, (a + b + c) % HARD]
        };
        let all: BTreeSet<String> = (0..WORDS).map(|n| words.word(n)).collect();
        assert_eq!(all.len() as u64, WORDS, "no word stands twice");
        for n in 0..WORDS as usize {
            for m in 0..n {
                let apart = whole(n).iter().zip(whole(m)).filter(|(x, y)| **x != *y).count();
                assert!(apart >= 2, "{} and {} are one sound apart", words.word(n as u64), words.word(m as u64));
            }
        }
    }

    #[test]
    fn worlds_speak_differently_and_neighbours_share_no_address() {
        let (a, b) = (Words::of(1403), Words::of(42));
        assert_ne!(a.address(0), b.address(0));
        let near: Vec<Address> = (0..4).map(|site| a.address(site).unwrap()).collect();
        assert!(near.windows(2).all(|w| w[0].0[0] != w[1].0[0] || w[0].0[1] != w[1].0[1]), "{near:?}");
    }

    #[test]
    fn an_address_reads_back_from_what_a_player_types() {
        let address = Words::of(42).address(77).unwrap();
        let [a, b, c] = &address.0;
        for typed in [format!("{a} {b} {c}"), format!("{a}.{b}.{c}"), format!("  {}-{b}-{c} ", a.to_uppercase())] {
            assert_eq!(typed.parse::<Address>().unwrap(), address);
        }
        assert!("two words".parse::<Address>().is_err());
    }
}
