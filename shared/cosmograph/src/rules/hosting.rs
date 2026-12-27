use crate::{Result, rules::Rules, schema::{Key, Tick}};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hosting {
    pub period: Tick,
    pub rot: Key,
    pub feed: Key,
    pub leak: Key,
    pub enter: Key,
    pub take: [u32; 2],
    pub give: [u32; 2],
    pub send: [u32; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub die: Option<[u32; 2]>,
}

impl Default for Hosting {
    fn default() -> Self {
        Self {
            period: 6,
            rot: "gene:rot".into(),
            feed: "gene:feed".into(),
            leak: "gene:leak".into(),
            enter: "gene:enter".into(),
            take: [1, 10],
            give: [1, 20],
            send: [1, 10],
            die: None,
        }
    }
}

impl Hosting {
    pub const DIE: [u32; 2] = [1, 20];

    pub(crate) fn dying(&self, stock: u64, tick: Tick, site: u64, key: &str, member: Option<u64>) -> u64 {
        let Some([n, d]) = self.die else { return 0 };
        let top = u128::from(stock) * u128::from(n);
        let of = u128::from(d.max(1));
        let whole = top / of;
        let remainder = top % of;
        if remainder == 0 { return whole as u64; }
        let draw = match member {
            None => crate::draw(site, key, &[tick]),
            Some(id) => crate::draw(site, key, &[tick, id]),
        };
        (whole + u128::from(u128::from(draw) % of < remainder)) as u64
    }

    pub fn validate(&self, rules: &Rules) -> Result<()> {
        if self.period == 0 {
            return Err("hosting's period must last some ticks".into());
        }
        if [self.take, self.give, self.send].iter().chain(self.die.iter()).any(|[n, d]| *d == 0 || n > d) {
            return Err("hosting's shares need denominators and cannot exceed a whole".into());
        }
        if [&self.rot, &self.feed, &self.leak, &self.enter].iter().any(|key| !rules.traits.contains(*key)) {
            return Err("hosting's genes must be traits the world declares".into());
        }
        Ok(())
    }
}
