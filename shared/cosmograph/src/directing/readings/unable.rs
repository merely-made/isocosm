use crate::{rules::Causation, schema::*, simulation::Simulation};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unable {
    pub process: Key,
    pub target: Option<Id>,
    pub why: String,
}

pub fn unable(sim: &Simulation, critter: Id) -> Vec<Unable> {
    let Some(place) = sim.body_at_start(critter).map(|e| e.place) else {
        return vec![];
    };
    let live = sim.live_nudges(critter, sim.state().tick);
    sim.genesis()
        .rules
        .processes
        .values()
        .filter(|p| p.causation == Causation::Choice && !sim.satisfied(critter, p))
        .filter_map(|p| {
            let (_, target) = sim.aim(critter, p, &live, place);
            let why = sim.infeasible(critter, target, p, place)?;
            Some(Unable { process: p.id.clone(), target, why: why.into_owned() })
        })
        .collect()
}
