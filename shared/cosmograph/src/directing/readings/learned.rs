use crate::{schema::*, simulation::Simulation};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delta {
    pub member: Id,
    pub at: Tick,
    pub weights: Vec<(usize, i32)>,
    pub acts: Vec<(Key, i32)>,
    pub pending: Option<(Key, Tick)>,
}

pub fn learned(sim: &Simulation, member: Id) -> Option<Delta> {
    let e = sim.state().population.get(member)?;
    super::super::learn::rule(&sim.genesis().rules)?;
    let k = sim.learned_of(e).unwrap_or_default();
    Some(Delta {
        member,
        at: sim.state().tick,
        weights: k.weights.into_iter().map(|(k, w)| (k as usize, w)).collect(),
        acts: k.acts.into_iter().collect(),
        pending: k.pending.map(|p| (p.act, p.since)),
    })
}
