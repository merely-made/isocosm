use super::{Process, Query, Rules};
use crate::{Result, schema::{Entity, Key}};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const REFERENCE_SEED: u64 = 10;

const CROWD: u64 = 12;

fn crowd() -> u64 {
    CROWD
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dormancy {
    pub key: Key,
    pub upkeep: [u64; 2],
    pub wake: [u64; 2],
    pub season: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_ticks: Option<u64>,
    #[serde(default = "crowd")]
    pub crowd: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub renew: bool,
    pub seed: [u64; 2],
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub seeds: BTreeMap<Key, u64>,
}

impl Default for Dormancy {
    fn default() -> Self {
        Self {
            key: "stage:dormant".into(),
            upkeep: [1, 10],
            wake: [1, 4],
            season: 90 * 1440,
            season_ticks: None,
            crowd: CROWD,
            renew: false,
            seed: [5, 20],
            seeds: BTreeMap::new(),
        }
    }
}

impl Dormancy {
    #[must_use]
    pub fn flat() -> Self {
        Self { season_ticks: Some(40), renew: true, ..Self::default() }
    }

    #[must_use]
    pub fn crowding(&self, share: u64) -> u64 {
        (self.crowd.saturating_mul(share) / REFERENCE_SEED).max(1)
    }

    pub fn validate(&self, rules: &Rules) -> Result<()> {
        if [self.upkeep, self.wake].iter().any(|[n, d]| *d == 0 || n > d) {
            return Err("dormancy's shares need denominators and cannot exceed a whole".into());
        }
        if self.upkeep[0] == 0 {
            return Err("dormancy's upkeep cannot be nought of the active rate".into());
        }
        if self.season == 0 || self.season_ticks == Some(0) {
            return Err("dormancy's season must last some time".into());
        }
        if self.crowd == 0 {
            return Err("dormancy's crowding count cannot be nought".into());
        }
        if self.seed[0] == 0 || self.seed[0] > self.seed[1] {
            return Err("dormancy's seed range must be a nonempty range above nought".into());
        }
        if !rules.traits.contains(&self.key) {
            return Err("dormancy's trait must be one the world declares".into());
        }
        if self.seeds.values().any(|share| *share == 0) {
            return Err("dormancy's seed shares cannot be nought".into());
        }
        Ok(())
    }

    #[must_use]
    pub fn drawn(&self, seed: u64, index: u32) -> u64 {
        let [low, high] = self.seed;
        low + crate::draw(seed, "seed-share", &[u64::from(index)]) % (high - low + 1)
    }

    #[must_use]
    pub fn waking(light: u64, share: u64) -> u64 {
        light.saturating_mul(REFERENCE_SEED) / share.max(1)
    }

    #[must_use]
    pub fn wakes(&self) -> u32 {
        let [n, d] = self.wake;
        u32::try_from(n.saturating_mul(1_000_000) / d).unwrap_or(1_000_000)
    }
}

impl Rules {
    #[must_use]
    pub fn dormant(&self, e: &Entity) -> bool {
        self.dormancy.as_ref().is_some_and(|d| e.traits.contains(&d.key))
    }

    #[must_use]
    pub fn passes_dormant(&self, p: &Process) -> Option<&Key> {
        let key = &self.dormancy.as_ref()?.key;
        let wanted = |q: &Query| matches!(q, Query::Trait { who: super::Binding::Actor, key: k } if k == key);
        (!p.requires.iter().any(wanted)).then_some(key)
    }
}
