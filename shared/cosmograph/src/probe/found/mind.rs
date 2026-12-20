use super::super::{Mind, Need};
use crate::rules::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const STRAIN: &str = "mind:strain";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MindFounding {
    pub hungry: [u64; 2],
    pub low: [u64; 2],
    pub starving: [u64; 2],
    pub low_mood: [u64; 2],
    pub build: [u64; 2],
    pub bleed: [u64; 2],
    pub bearing: [i64; 2],
    pub lineage_bearing: [i64; 2],
    pub leaning_bearing: [i64; 2],
    pub rise: [i64; 2],
    pub lineage_rise: [i64; 2],
    pub leaning_rise: [i64; 2],
    pub stake: [i64; 2],
}

impl Default for MindFounding {
    fn default() -> Self {
        Self {
            hungry: [1, 3],
            low: [1, 3],
            starving: [2, 5],
            low_mood: Mind::LOW_MOOD,
            build: Mind::BUILD,
            bleed: Mind::BLEED,
            bearing: [4, 16],
            lineage_bearing: [-3, 3],
            leaning_bearing: [-2, 2],
            rise: [250, 750],
            lineage_rise: [-150, 150],
            leaning_rise: [-100, 100],
            stake: [-60, 60],
        }
    }
}

pub(super) struct Kind<'a> {
    pub identity: &'a str,
    pub body: &'a str,
    pub wants: Vec<Query>,
}

fn below(key: &str, amount: u64) -> Query {
    Query::Below {
        who: Binding::Actor,
        key: key.into(),
        amount,
    }
}

impl MindFounding {
    pub(super) fn valid(&self) -> bool {
        let plain = [
            self.hungry,
            self.low,
            self.starving,
            self.low_mood,
            self.build,
            self.bleed,
        ];
        let signed = [
            self.bearing,
            self.lineage_bearing,
            self.leaning_bearing,
            self.rise,
            self.lineage_rise,
            self.leaning_rise,
            self.stake,
        ];
        plain.iter().all(|r| r[0] <= r[1]) && signed.iter().all(|r| r[0] <= r[1])
    }

    pub(super) fn draw(&self, seed: u64, kinds: &[Kind], hunger: u64) -> (Mind, [Process; 2]) {
        let pick = |domain: &str, i: u64, r: [u64; 2]| {
            r[0] + crate::draw(seed, domain, &[i]) % (r[1] - r[0] + 1)
        };
        let signed = |domain: &str, i: u64, r: [i64; 2]| {
            let span = r[1].abs_diff(r[0]) + 1;
            r[0].saturating_add_unsigned(crate::draw(seed, domain, &[i]) % span)
        };
        let weight = |domain: &str, i: u64, r: [u64; 2]| -(pick(domain, i, r) as i64);
        let (low, starving) = (
            weight("mind-low", 0, self.low),
            weight("mind-starving", 0, self.starving),
        );
        let reserve = pick("mind-reserve", 0, [2, hunger.max(2)]);
        let mut needs = Vec::new();
        let mut bearing_traits = BTreeMap::new();
        let mut rise_traits = BTreeMap::new();
        for (i, k) in kinds.iter().enumerate() {
            let own = BTreeSet::from([k.identity.to_string()]);
            let wanting = k.wants.iter().enumerate().map(|(j, want)| {
                let w = weight("mind-want", j as u64, self.hungry);
                (want.clone(), w)
            });
            let reserves = [(below(k.body, reserve), low), (below(k.body, 2), starving)];
            for (query, weight) in wanting.collect::<Vec<_>>().into_iter().chain(reserves) {
                needs.push(Need {
                    traits: own.clone(),
                    query,
                    weight,
                });
            }
            let i = i as u64;
            let lineage = k.identity.to_string();
            bearing_traits.insert(
                lineage.clone(),
                signed("mind-lineage-bearing", i, self.lineage_bearing),
            );
            rise_traits.insert(lineage, signed("mind-lineage-rise", i, self.lineage_rise));
        }
        for (j, leaning) in ["leaning:contest", "leaning:scramble"].iter().enumerate() {
            let j = j as u64;
            let shift = signed("mind-leaning-bearing", j, self.leaning_bearing);
            bearing_traits.insert(leaning.to_string(), shift);
            let shift = signed("mind-leaning-rise", j, self.leaning_rise);
            rise_traits.insert(leaning.to_string(), shift);
        }
        let mind = Mind {
            strain: STRAIN.into(),
            needs,
            bearing: signed("mind-bearing", 0, self.bearing),
            bearing_traits,
            rise: signed("mind-rise", 0, self.rise),
            rise_traits,
            stake: signed("mind-stake", 0, self.stake),
            rate: None,
        };
        let processes = mind.strain_processes(
            pick("mind-low-mood", 0, self.low_mood),
            pick("mind-build", 0, self.build),
            pick("mind-bleed", 0, self.bleed),
        );
        (mind, processes)
    }
}
