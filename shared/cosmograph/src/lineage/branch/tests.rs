// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::{Command, Execution, Founding, Session, band::Banding, schema::{Learned, Pending}};

fn founders() -> (Genesis, Id) {
    let mut g = Founding {
        seed: 7, sites: 3, population: 12, lineages: 1,
        cohort_size: 3, ecology: true, ..Default::default()
    }.generate().unwrap();
    let source = g.population.groups.values()
        .find(|group| group.entity.lineage == "lineage:0").unwrap().entity.clone();
    g.population = Default::default();
    let id = g.population.insert(source, 7).unwrap();
    (g, id)
}

#[test]
fn a_founder_is_one_member_and_a_branch_is_not_a_species() {
    let (mut g, id) = founders();
    let original = serde_json::to_vec(&g).unwrap();
    assert!(g.found_branch(id + 1, "".into()).is_err());
    assert!(g.found_branch(id + 7, "branch:bog".into()).is_err());
    assert_eq!(serde_json::to_vec(&g).unwrap(), original);
    assert!(!String::from_utf8(original).unwrap().contains("Branched"));
    g.found_branch(id + 1, "branch:bog".into()).unwrap();
    assert!(g.found_branch(id + 1, "branch:hill".into()).is_err());
    assert!(g.population.get(id).unwrap().branch().is_none());
    assert!(g.population.get(id + 2).unwrap().branch().is_none());
    let branch = g.population.get(id + 1).unwrap().branch().unwrap().clone();
    let count = g.lineages.len();
    let mut broken = g.clone();
    let e = broken.population.lift(id + 1).unwrap();
    let Provenance::Branched { branch: wrong, .. } = &mut e.provenance else { unreachable!() };
    Arc::make_mut(wrong).origin = "lineage:missing".into();
    assert!(broken.validate().is_err());

    let mut s = Session::new(g, Execution::Individuals).unwrap();
    assert_eq!(s.sim.state().lineages.len(), count);
    let made = s.command(Command::Speciate { founder: id + 1, name: "ridge".into() }).unwrap();
    let founder = s.sim.state().population.get(id + 1).unwrap();
    assert_eq!(founder.branch(), Some(&branch));
    assert_eq!(founder.lineage, made);
    let mut child = founder.clone();
    child.inherit_birth();
    assert!(matches!(&child.provenance, Provenance::Branched { born, .. } if born == &made));
    assert_eq!(child.branch(), Some(&branch));
    validate(&child, &s.sim.state().lineages).unwrap();
    let replayed = Session::load_json(&serde_json::to_vec(&s.save()).unwrap(), Execution::Grouped).unwrap();
    assert_eq!(s.sim.state_hash(), replayed.sim.state_hash());
    assert_eq!(replayed.sim.state().population.get(id + 1).unwrap().branch(), Some(&branch));
}

#[test]
fn coarse_folding_keeps_branches_variants_and_their_own_reproductive_credit() {
    let (mut g, first) = founders();
    for offset in 0..6 {
        let name = if offset < 4 { "branch:hill" } else { "branch:bog" };
        g.found_branch(first + offset, name.into()).unwrap();
    }
    let mut s = Session::new(g, Execution::Grouped).unwrap();
    let p = &mut s.sim.state.population;
    for offset in [2, 3] {
        p.lift(first + offset).unwrap().drawn = Some(17);
    }
    super::super::offspring::record(&mut p.groups.get_mut(&(first + 2)).unwrap().offspring, 0);
    let before = selection(&s.sim, "lineage:0", 0);
    let totals = s.sim.state.population.totals().unwrap();
    assert_eq!(before.len(), 2);
    let hill = &before[&Branch { origin: "lineage:0".into(), key: "branch:hill".into() }];
    assert_eq!(hill.len(), 2);
    for (variant, reading) in hill {
        assert_eq!(reading.living, 2);
        assert_eq!(reading.offspring, u64::from(variant.drawn == Some(17)));
    }
    let band = Banding { age_band: 20 };
    s.sim.fold_bands(band);
    assert_eq!(s.sim.state.population.groups.len(), 4);
    assert_eq!(selection(&s.sim, "lineage:0", 0), before);
    let p = &mut s.sim.state.population;
    let id = *p.groups.iter().find(|(_, g)| g.entity.drawn == Some(17)).unwrap().0;
    p.lift(id + 1).unwrap();
    assert_eq!(selection(&s.sim, "lineage:0", 0), before);
    s.sim.fold_bands(band);
    assert_eq!(selection(&s.sim, "lineage:0", 0), before);
    assert_eq!(s.sim.state.population.totals().unwrap(), totals);
}

#[test]
fn pending_learning_survives_even_a_coarse_unbranched_fold() {
    let (g, id) = founders();
    let mut s = Session::new(g, Execution::Grouped).unwrap();
    let pending = Pending { act: "act:look".into(), since: 0 };
    let learned = Learned { pending: Some(pending), ..Default::default() };
    s.sim.state.population.lift(id + 1).unwrap().learned = Some(learned.clone());
    s.sim.fold_bands(Banding { age_band: 20 });
    let groups = &s.sim.state.population.groups;
    assert_eq!(groups.len(), 2);
    assert!(groups.values().any(|g| g.count == 1 && g.entity.learned.as_ref() == Some(&learned)));
    assert!(groups.values().any(|g| g.count == 6 && g.entity.learned.is_none()));
}
