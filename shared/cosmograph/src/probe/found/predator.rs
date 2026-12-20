use super::contested::{below, keeping, own, store};
use crate::{generate::process, rules::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PredatorFounding {
    pub hunters: [u64; 2],
    pub bite: [u64; 2],
    pub appetite: [u64; 2],
    pub fat: [u64; 2],
}

impl Default for PredatorFounding {
    fn default() -> Self {
        Self {
            hunters: [12, 48],
            bite: [2, 6],
            appetite: [2, 12],
            fat: [0, 48],
        }
    }
}

pub(super) struct Hunters {
    pub lineage: u32,
    pub per_site: u64,
    pub bite: u64,
    pub appetite: u64,
    pub fat: [u64; 2],
}

pub(super) fn fat(lineage: u32) -> crate::schema::Key {
    store(lineage, 2)
}

impl PredatorFounding {
    pub(super) fn valid(&self) -> bool {
        let ranges = [self.hunters, self.bite, self.appetite];
        ranges.iter().all(|r| r[0] <= r[1] && r[0] > 0) && self.fat[0] <= self.fat[1]
    }

    pub(super) fn draw(&self, pick: impl Fn(&str, [u64; 2]) -> u64, lineage: u32) -> Hunters {
        Hunters {
            lineage,
            per_site: pick("probe-hunters", self.hunters),
            bite: pick("probe-bite", self.bite),
            appetite: pick("probe-appetite", self.appetite),
            fat: self.fat,
        }
    }
}

impl Hunters {
    pub(super) fn identity(&self) -> String {
        format!("ability:probe-{}", self.lineage)
    }

    pub(super) fn processes(&self) -> Vec<Process> {
        let i = self.lineage;
        let body = store(i, 0);
        let mut hunt = process(
            &format!("probe:hunt-{i}"),
            Causation::Choice,
            vec![Effect::Eat {
                from: Binding::Target,
                amount: self.bite.into(),
                into: body.clone(),
                of: vec![],
                whole: false,
            }],
        );
        hunt.requires.extend([
            own(i),
            below(&body, self.appetite),
            Query::Holds {
                who: Binding::Target,
                at_least: self.bite,
            },
        ]);
        hunt.target = Some(Target {
            same_place: true,
            alive: Some(true),
            lineage: None,
            among: (0..i).map(|j| format!("lineage:{j}")).collect(),
            weighted: true,
        });
        hunt.period = Some(1);
        let [upkeep, starve] = keeping(i);
        vec![upkeep, starve, hunt]
    }
}
