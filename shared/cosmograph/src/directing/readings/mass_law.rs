use crate::{ecology::mass_law, schema::*, simulation::Simulation};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub mass: u64,
    pub upkeep: u32,
    pub time: u32,
}

pub fn mass_law(sim: &Simulation) -> BTreeMap<Key, Row> {
    let g = sim.genesis();
    let Some(law) = g.founding.as_ref().and_then(|f| f.mass_law.as_ref()) else {
        return BTreeMap::new();
    };
    let Ok(masses) = mass_law::masses(&g.rules, &g.lineages) else {
        return BTreeMap::new();
    };
    let reference = law.reference.or_else(|| mass_law::median(&masses)).unwrap_or(1);
    masses
        .into_iter()
        .map(|(i, mass)| {
            let f = mass_law::factors(mass, reference, law.bounds);
            (format!("lineage:{i}"), Row { mass, upkeep: f.upkeep, time: f.time })
        })
        .collect()
}
