use super::*;
use crate::{Execution, Founding, Session, band::Banding};

#[test]
fn an_outside_arrival_founds_its_home_without_a_generation_or_exchange() {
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
    for group in g.population.groups.values_mut() {
        group.entity_mut().place = 0;
    }
    g.rules.continuity = Some(Continuity::natural());
    let mut s = Session::new(g, Execution::Grouped).unwrap();
    let id = s.sim.state().population.next_id;
    let outsider = crate::arrival::Arrival {
        lineage: "lineage:0".into(),
        site: 1,
        method: Method::Reactive,
        accounts: Ledger::new(),
        traits: BTreeSet::new(),
        skills: BTreeMap::new(),
        disposition: [0; 5],
        character: None,
    };
    s.command(crate::Command::Arrive(outsider)).unwrap();
    let member = s.sim.state().population.get(id).unwrap();
    assert_eq!(
        member.ancestry,
        Some(Ancestry {
            home: 1,
            births: vec![]
        })
    );
    let local = s.sim.state().lineages["lineage:0"]
        .registry
        .as_ref()
        .unwrap()
        .local(None)
        .unwrap();
    assert_eq!(local.isolation.established[&1].order, id);
    assert!(local.isolation.exchanges.is_empty());
    let loaded = Session::load(s.save(), Execution::Individuals).unwrap();
    assert_eq!(loaded.sim.state_hash(), s.sim.state_hash());
}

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
