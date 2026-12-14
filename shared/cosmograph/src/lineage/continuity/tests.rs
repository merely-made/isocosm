// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::{Execution, Founding, Session, band::Banding};

#[test]
fn unequal_histories_and_unspent_claims_never_fold_or_share_a_witness() {
    let mut g = Founding {
        seed: 7,
        sites: 3,
        population: 12,
        lineages: 1,
        cohort_size: 3,
        ecology: true,
        ..Default::default()
    }
    .generate()
    .unwrap();
    let member = g
        .population
        .groups
        .values()
        .find(|c| c.entity.lineage == "lineage:0")
        .unwrap()
        .entity
        .clone();
    g.population = Default::default();
    let first = g.population.insert(member, 4).unwrap();
    let mut rule = Continuity::natural();
    rule.work = true;
    g.rules.continuity = Some(rule);
    let mut sim = Session::new(g, Execution::Grouped).unwrap().sim;
    let scope = sim.state.population.get(first).unwrap().scope();
    let original = BoundaryInput::read(&sim, scope.clone(), 0).unwrap();
    let before = sim.state_hash();
    let e = sim.state.population.lift(first).unwrap();
    e.ancestry.as_mut().unwrap().births.push(BirthEvent {
        tick: 0,
        order: first,
    });
    assert_ne!(before, sim.state_hash());
    let next = sim.state_hash();
    let sibling = sim.state.population.lift(first + 1).unwrap();
    sibling.work = Some(Box::new(WorkState {
        last_rest: Some(0),
        ..Default::default()
    }));
    assert_ne!(next, sim.state_hash());
    sim.fold_bands(Banding { age_band: 20 });
    let current = BoundaryInput::read(&sim, scope, 0).unwrap();
    assert_ne!(original.source, current.source);
    assert_eq!(current.members.len(), 3);
    assert_eq!(current.weights().map(|(_, w)| w).sum::<u64>(), 4);
}
