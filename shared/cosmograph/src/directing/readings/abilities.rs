use crate::{matter::scruple, schema::*, simulation::Simulation};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ability {
    pub function: Key,
    pub cells: u32,
    pub borrowed: bool,
    pub from: BTreeSet<Key>,
}

fn donors(sim: &Simulation, own: &str, part: &Part) -> Option<BTreeSet<Key>> {
    let mix = scruple::of(part, &sim.genesis().rules).ok()?;
    let total: u128 = mix.values().map(|mg| u128::from(*mg)).sum();
    let theirs: u128 = mix.iter().filter(|(line, _)| *line != own).map(|(_, mg)| u128::from(*mg)).sum();
    (theirs * 2 > total).then(|| mix.into_keys().filter(|line| line != own).collect())
}

pub fn abilities(sim: &Simulation, critter: Id) -> Vec<Ability> {
    let Some(body) = sim.state().population.get(critter) else {
        return vec![];
    };
    let mut found = BTreeMap::<&Key, Ability>::new();
    for (_, part) in body.living() {
        let lent = donors(sim, &body.lineage, part);
        for function in &part.functions {
            let ability = found.entry(function).or_insert_with(|| Ability {
                function: function.clone(),
                cells: 0,
                borrowed: true,
                from: BTreeSet::new(),
            });
            ability.cells += part.cells.get(function).copied().unwrap_or(0);
            ability.borrowed &= lent.is_some();
            ability.from.extend(lent.iter().flatten().cloned());
        }
    }
    found.into_values().collect()
}
