use cosmograph::{
    Execution, Founding, Session,
    lineage::continuity::BoundaryInput,
    schema::{Continuity, DescentScope},
    simulation::Genesis,
};

fn founders() -> (Genesis, u64) {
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
    let id = *g
        .population
        .groups
        .iter()
        .find(|(_, g)| g.entity.lineage == "lineage:0")
        .unwrap()
        .0;
    g.found_branch(id, "branch:hill".into()).unwrap();
    (g, id)
}

#[test]
fn v6_and_v7_without_continuity_migrate_to_the_same_snapshot() {
    let (g, _) = founders();
    let mut s = Session::new(g, Execution::Individuals).unwrap();
    s.advance(3).unwrap();
    let mut save = s.save();
    assert_eq!(save.version, 8);
    save.snapshot = None;
    save.version = 6;
    assert_eq!(
        cosmograph::digest(&save),
        "2afa926a1451aa8507c6a8b06b78396e3f77b4bdecf60075d7de41d6310a362d"
    );
    let bytes = serde_json::to_vec(&save).unwrap();
    let replay = Session::load_json(&bytes, Execution::Grouped).unwrap();
    assert_eq!(s.sim.witness(), replay.sim.witness());
    save.version = 7;
    let initial = Session::new(save.genesis.clone(), Execution::Grouped).unwrap();
    let next = initial.load_after(&save).unwrap();
    let reread = Session::load(save, Execution::Individuals).unwrap();
    assert_eq!(reread.save().version, 8);
    assert!(reread.sim.genesis().rules.continuity.is_none());
    assert_eq!(next.save(), reread.save());
    assert_eq!(reread.save(), replay.save());
}

#[test]
fn one_predecessor_two_disjoint_scopes_and_a_legacy_refusal() {
    let (mut g, id) = founders();
    g.rules.continuity = Some(Continuity::natural());
    let session = Session::new(g, Execution::Individuals).unwrap();
    let sim = &session.sim;
    let founder = sim.state().population.get(id).unwrap();
    let scope = founder.scope();
    let unassigned = DescentScope {
        lineage: scope.lineage.clone(),
        subclade: None,
    };
    let before = sim.state_hash();
    let a = BoundaryInput::read(sim, scope.clone(), 0).unwrap();
    let b = BoundaryInput::read(sim, unassigned, 0).unwrap();
    assert_eq!(a.weights().collect::<Vec<_>>(), [(id, 1)]);
    assert_eq!(a.members[0].ancestry.as_ref().unwrap().home, founder.place);
    assert!(!b.members.is_empty());
    assert!(
        b.members
            .iter()
            .all(|m| !(m.first..m.first + m.count).contains(&id))
    );
    assert_ne!(a.source, b.source);
    assert_eq!(before, sim.state_hash());
    assert!(BoundaryInput::read(sim, scope.clone(), sim.state().tick + 1).is_err());
    let mut save = session.save();
    assert_eq!(save.version, 8);
    assert!(save.snapshot.is_some());
    let current = save.clone();
    save.version = 7;
    save.snapshot = None;
    let grouped =
        Session::load_json(&serde_json::to_vec(&save).unwrap(), Execution::Grouped).unwrap();
    assert_eq!(a, BoundaryInput::read(&grouped.sim, scope, 0).unwrap());
    assert_eq!(grouped.save(), current);
    save.version = 6;
    assert!(Session::load(save, Execution::Grouped).is_err());
}

#[test]
fn settings_are_independent_and_cannot_inject_runtime_claims() {
    let (mut g, id) = founders();
    let mut rule = Continuity::natural();
    for (version, depth) in [(2, Some(3)), (1, Some(0))] {
        rule.version = version;
        rule.isolation_depth = depth;
        g.rules.continuity = Some(rule.clone());
        assert!(g.validate().is_err());
    }
    rule.development = false;
    rule.work = true;
    rule.isolation_depth = None;
    g.rules.continuity = Some(rule);
    let s = Session::new(g.clone(), Execution::Individuals).unwrap();
    assert!(s.sim.state().population.get(id).unwrap().ancestry.is_none());
    assert!(
        s.sim
            .state()
            .lineages
            .values()
            .all(|l| l.registry.is_none())
    );
    g.population.lift(id).unwrap().work = Some(Default::default());
    assert!(g.validate().is_err());
}
