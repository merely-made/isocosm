use super::{Binding, Causation, Effect, Process, Query};
use crate::{generate::process, schema::*};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Need {
    pub traits: BTreeSet<Key>,
    pub query: Query,
    pub weight: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mind {
    pub strain: Key,
    pub needs: Vec<Need>,
    pub bearing: i64,
    pub bearing_traits: BTreeMap<Key, i64>,
    pub rise: i64,
    pub rise_traits: BTreeMap<Key, i64>,
    pub stake: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<Rate>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rate {
    pub low_mood: u64,
    pub build: u64,
    pub bleed: u64,
}

impl Mind {
    pub fn bodily(&self) -> bool {
        self.needs.iter().all(|n| {
            matches!(
                n.query,
                Query::Below { who: Binding::Actor, .. }
                    | Query::Account { who: Binding::Actor, .. }
                    | Query::Wounded { who: Binding::Actor, .. }
                    | Query::HoldsBelow { who: Binding::Actor, .. }
            )
        })
    }

    pub const LOW_MOOD: [u64; 2] = [1, 4];
    pub const BUILD: [u64; 2] = [1, 3];
    pub const BLEED: [u64; 2] = [1, 3];

    pub fn strain_processes(&self, low_mood: u64, build: u64, bleed: u64) -> [Process; 2] {
        let low = -(low_mood as i64);
        let mut builds = process(
            "mind:strain",
            Causation::Transition,
            vec![Effect::Transform {
                who: Binding::Actor,
                take: BTreeMap::new(),
                give: BTreeMap::from([(self.strain.clone(), build)]),
                conversion: None,
            }],
        );
        builds.requires.push(Query::MoodBelow { amount: low });
        let mut bleeds = process(
            "mind:relief",
            Causation::Transition,
            vec![Effect::Ease {
                who: Binding::Actor,
                key: self.strain.clone(),
                amount: bleed.into(),
            }],
        );
        bleeds.requires.extend([
            Query::Mood { at_least: low },
            Query::Account {
                who: Binding::Actor,
                key: self.strain.clone(),
                at_least: 1,
            },
        ]);
        for p in [&mut builds, &mut bleeds] {
            p.period = Some(1);
            p.priority = 2;
        }
        [builds, bleeds]
    }
}
