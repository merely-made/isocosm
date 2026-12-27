use crate::{Execution, Founding, Simulation, rules::*, simulation::Outcome};
use std::collections::BTreeMap;

#[test]
fn an_act_that_would_make_matter_is_refused_and_changes_nothing() {
    let founding = Founding {
        seed: 5,
        sites: 2,
        population: 8,
        cohort_size: 4,
        lineages: 1,
        ..Default::default()
    };
    let mut sim = Simulation::new(founding.generate().unwrap(), Execution::Grouped).unwrap();
    let mut conjure = sim.genesis.rules.processes["sim:remember"].clone();
    conjure.id = "test:conjure".into();
    conjure.effects.push(Effect::Transform {
        who: Binding::Actor,
        take: BTreeMap::new(),
        give: BTreeMap::from([("world:soil".into(), 1)]),
        conversion: None,
    });
    let rules = &mut std::sync::Arc::make_mut(&mut sim.genesis).rules;
    rules.processes.insert(conjure.id.clone(), conjure);
    let hash = sim.state_hash();
    let groups = sim.state.population.groups.len();
    let r = sim.execute(3, None, "test:conjure", None);
    let refusal = "matter invariant would be violated";
    assert_eq!(r.outcome, Outcome::Refused(refusal.into()));
    assert_eq!(
        (r.matter_before, r.matter_after),
        (sim.matter(), sim.matter())
    );
    assert_eq!(sim.state_hash(), hash);
    assert_eq!(sim.state.population.groups.len(), groups);
    assert!(sim.state.notes.is_empty() && sim.state.events.is_empty());
}

#[test]
fn hazard_hit_and_location_use_the_same_site_slots_regardless_of_action_order() {
    use crate::harm::hazard;
    let mut g = Founding::starter(7);
    g.daily = Some(Default::default());
    g.real_time = true;
    let mut genesis = g.generate().unwrap();
    assert!(genesis.rules.site_hazards.is_some());
    assert_eq!(genesis.rules.processes[hazard::ID].period, Some(72));
    genesis.dynamics = Some(842);
    let mut sim = Simulation::new(genesis, Execution::Grouped).unwrap();
    let (&actor, group) = sim.state.population.groups.iter().find(|(_, g)| g.entity.kingdom == "kingdom:world").unwrap();
    let site = group.entity.place;
    let read = |sim: &Simulation, process: &str, act: u64, slot: u8| {
        let mut stage = sim.stage((actor, None), site, None, 1, act).unwrap();
        stage.process = process.into();
        let mut staged = super::Staged { sim, stage: &mut stage };
        let value = Expr::Draw { below: MAX_DRAW, slot };
        staged.effect(&Effect::Keep { name: "slot".into(), value }, process).unwrap();
        stage.kept["slot"] as u64
    };
    for slot in [0, 1] {
        let expected = hazard::draw(842, site, sim.state.tick, slot) % MAX_DRAW;
        for act in [4, 99] {
            assert_eq!(read(&sim, hazard::ID, act, slot), expected);
            assert_eq!(read(&sim, "other", act, slot), crate::draw(7, "amount", &[act, slot.into()]) % MAX_DRAW);
        }
    }
    std::sync::Arc::make_mut(&mut sim.genesis).rules.site_hazards = None;
    for slot in [0, 1] {
        assert_eq!(read(&sim, hazard::ID, 99, slot), crate::draw(7, "amount", &[99, slot.into()]) % MAX_DRAW);
    }
}
