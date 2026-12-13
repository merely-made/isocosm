// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::{
    Execution, Founding, Simulation,
    geometry::{Body, Frame},
    probe::BodyFounding,
    rules::Carriage,
    simulation::{Genesis, Outcome},
};

const RESERVE: &str = "reserve:1";
const TISSUE: &str = "tissue:1";

fn world() -> Genesis {
    let mut g = BodyFounding {
        absence: [0, 0],
        ..Default::default()
    }
    .generate()
    .unwrap()
    .genesis;
    g.rules.local_reserve = true;
    g.rules.carriage = Some(Carriage { per_cell: 2 });
    g
}

fn grazer(g: &Genesis) -> Id {
    g.population
        .groups
        .iter()
        .find(|(_, group)| group.entity.lineage == "lineage:1")
        .unwrap()
        .0
        .to_owned()
}

fn member(g: &Genesis) -> Entity {
    let mut e = g.population.get(grazer(g)).unwrap().clone();
    let mut parts = Vec::new();
    for (i, f) in ["function:store", "function:contract"]
        .into_iter()
        .enumerate()
    {
        let frame = Frame {
            parent: (i > 0).then_some(PartId(0)),
            half_extent: [2, 2, 2],
            situs: Some([0, i as u8, 0]),
            ..Default::default()
        };
        let mut p = Part::default();
        p.cells.insert(f.into(), 1);
        p.functions.insert(f.into());
        p.matter.insert(TISSUE.into(), 20);
        if i == 0 {
            p.matter.insert(RESERVE.into(), 20);
        }
        parts.push((frame, p));
    }
    e.embody(Body::of(parts).unwrap());
    e
}

#[test]
fn fused_and_unfused_have_the_same_mass_but_different_bills() {
    let g = world();
    let e = member(&g);
    let mut d = g.lineages[&e.lineage].development.clone().unwrap();
    d.recipe.tagmata[0].pool = None;
    let a = bill(&e, &g.rules, Some(&d), RESERVE, TISSUE, 20).unwrap();
    assert_eq!(a.reserve[&PartId(0)], 12);
    assert_eq!(a.tissue, Amounts::from([(PartId(1), 8)]));
    assert_eq!(
        a.short[&PartId(1)],
        Nourishment {
            due: 10,
            received: 2
        }
    );
    d.recipe.tagmata[0].pool = Some(1);
    let b = bill(&e, &g.rules, Some(&d), RESERVE, TISSUE, 20).unwrap();
    assert_eq!(b.reserve[&PartId(0)], 20);
    assert!(b.tissue.is_empty() && b.short.is_empty());
}

#[test]
fn a_shortfall_weakens_output_without_locking_out_recovery() {
    let mut g = world();
    let mut e = member(&g);
    let poor = bill(&e, &g.rules, None, RESERVE, TISSUE, 20).unwrap();
    let id = PartId(1);
    let capacity =
        |body: &Entity, rules: &Rules| systems::capacity(body.extent(id), &body.parts[&id], rules);
    assert_eq!(capacity(&e, &g.rules), 2);
    e.part_mut(&id).unwrap().nourishment = Some(poor.short[&id]);
    assert_eq!(capacity(&e, &g.rules), 0);
    let fed = bill(&e, &g.rules, None, RESERVE, TISSUE, 4).unwrap();
    assert!(fed.short.is_empty());
    e.part_mut(&id).unwrap().nourishment = fed.short.get(&id).copied();
    assert_eq!(capacity(&e, &g.rules), 2);
    g.rules.local_reserve = false;
    e.part_mut(&id).unwrap().nourishment = Some(poor.short[&id]);
    assert_eq!(capacity(&e, &g.rules), 2);
}

#[test]
fn staged_upkeep_conserves_matter_and_the_two_executions_agree() {
    let mut g = world();
    let id = grazer(&g);
    let actor = g.population.groups.get_mut(&id).unwrap().entity_mut();
    for (_, p) in actor.parts_mut() {
        p.matter.remove(RESERVE);
    }
    let mut results = Vec::new();
    for mode in [Execution::Individuals, Execution::Grouped] {
        let mut sim = Simulation::new(g.clone(), mode).unwrap();
        let balance = |sim: &Simulation| {
            let e = sim.state().population.get(id).unwrap();
            let tissue = anatomy::held(e, &sim.genesis().rules, TISSUE);
            let reserve = anatomy::held(e, &sim.genesis().rules, RESERVE);
            (
                tissue + reserve,
                sim.state().sites[&e.place].accounts["world:soil"],
            )
        };
        let before = balance(&sim);
        assert_eq!(
            sim.execute(id, None, "body:upkeep-1", None).outcome,
            Outcome::Accepted
        );
        let after = balance(&sim);
        assert!(after.0 < before.0);
        assert_eq!(before.0 - after.0, after.1 - before.1);
        let body = sim.state().population.get(id).unwrap();
        assert!(body.living().any(|(_, p)| p.nourishment.is_some()));
        results.push((after, body.clone()));
    }
    assert_eq!(results[0], results[1]);
}

#[test]
fn opt_in_requires_store_backed_upkeep_and_a_positive_cell_rate() {
    assert!(
        !serde_json::to_string(&Founding::default())
            .unwrap()
            .contains("local_reserve")
    );
    assert!(
        Founding {
            local_reserve: Some(2),
            ..Default::default()
        }
        .generate()
        .is_err()
    );
    let mut g = world();
    g.rules.carriage = None;
    assert!(g.validate().is_err());
    g.rules.carriage = Some(Carriage { per_cell: 0 });
    assert!(g.validate().is_err());
}

#[test]
fn generated_bodied_world_time_plants_use_the_configured_capacity() {
    use crate::ecology::{Rates, Web};
    let mut f = Founding {
        sites: 4,
        population: 60,
        cohort_size: 1,
        lineages: 5,
        ecology: true,
        ecology_rates: Rates::WorldTime,
        web: Web::Diets,
        bodies: Some(crate::bodied::Bodies::default()),
        local_reserve: Some(3),
        ..Default::default()
    };
    let g = f.generate().unwrap();
    assert!(g.rules.local_reserve);
    assert_eq!(g.rules.carriage.unwrap().per_cell, 3);
    let (&id, _) = g
        .population
        .groups
        .iter()
        .find(|(_, group)| {
            group
                .entity
                .living()
                .any(|(_, part)| part.matter.keys().any(|k| k.starts_with("reserve:")))
        })
        .expect("plant with actual stored reserve");
    let mut sim = Simulation::new(g, Execution::Individuals).unwrap();
    let plant = sim.state().population.get(id).unwrap();
    let process = format!(
        "ecology:upkeep-{}",
        plant.lineage.strip_prefix("lineage:").unwrap()
    );
    let before = sim.matter();
    assert_eq!(
        sim.execute(id, None, &process, None).outcome,
        Outcome::Accepted
    );
    assert_eq!(sim.matter(), before);
    f.experimental_food_contract = true;
    assert!(f.generate().is_err());
    f.experimental_food_contract = false;
    f.ecology_rates = Rates::A1;
    assert!(f.generate().is_err());
}

#[test]
fn ordinary_cost_does_not_reprice_rent_and_shortage_replays() {
    use crate::{Command, Session};
    let mut g = world();
    let id = grazer(&g);
    let mut extra = g.rules.processes["body:upkeep-1"].clone();
    extra.id = "body:other-cost".into();
    extra.period = None;
    g.rules.processes.insert(extra.id.clone(), extra);
    let actor = g.population.groups.get_mut(&id).unwrap().entity_mut();
    for (_, p) in actor.parts_mut() {
        p.matter.remove(RESERVE);
    }
    let mut session = Session::new(g, Execution::Individuals).unwrap();
    let act = |name: &str| Command::Act {
        actor: id,
        target: None,
        process: name.into(),
        cause: None,
    };
    let before = anatomy::held(
        session.sim.state().population.get(id).unwrap(),
        &session.sim.genesis().rules,
        TISSUE,
    );
    session.command(act("body:other-cost")).unwrap();
    let body = session.sim.state().population.get(id).unwrap();
    assert!(anatomy::held(body, &session.sim.genesis().rules, TISSUE) < before);
    assert!(body.living().all(|(_, p)| p.nourishment.is_none()));
    session.command(act("body:upkeep-1")).unwrap();
    assert!(
        session
            .sim
            .state()
            .population
            .get(id)
            .unwrap()
            .living()
            .any(|(_, p)| p.nourishment.is_some())
    );
    let saved = serde_json::to_vec(&session.save()).unwrap();
    let loaded = Session::load_json(&saved, Execution::Grouped).unwrap();
    assert_eq!(loaded.sim.state_hash(), session.sim.state_hash());
}

#[test]
fn competing_tips_share_a_single_trunk_and_a_cut_blocks_both() {
    let g = world();
    let mut e = member(&g);
    let parts = [None, Some(0), Some(1), Some(1)]
        .into_iter()
        .enumerate()
        .map(|(i, parent)| {
            let frame = Frame {
                parent: parent.map(PartId),
                half_extent: [2, 2, 2],
                ..Default::default()
            };
            let mut part = Part::default();
            let key = if i == 0 {
                "function:store"
            } else {
                "function:contract"
            };
            part.cells.insert(key.into(), if i == 1 { 1 } else { 4 });
            part.functions.insert(key.into());
            (frame, part)
        });
    e.embody(Body::of(parts).unwrap());
    let asks = Amounts::from([(PartId(2), 3), (PartId(3), 3)]);
    let stock = Amounts::from([(PartId(0), 10)]);
    for severed in [false, true] {
        e.body.as_mut().unwrap().parts[1].severed = severed;
        let mut debits = Amounts::new();
        let got = systems::nutrients(&e, &g.rules, &asks, &stock, &mut debits).unwrap();
        let total: u64 = got.parts.values().sum();
        assert_eq!(total, if severed { 0 } else { 2 });
        assert_eq!(debits.get(&PartId(0)).copied().unwrap_or(0), total);
    }
}

#[test]
fn an_empty_store_and_no_store_are_different_in_the_same_world() {
    let mut g = world();
    let id = grazer(&g);
    let other = *g
        .population
        .groups
        .iter()
        .find(|(key, group)| **key != id && group.entity.lineage == "lineage:1")
        .expect("a second grazer")
        .0;
    for who in [id, other] {
        let e = g.population.lift(who).unwrap();
        let frames: Vec<_> = e.parts.keys().map(|&id| (id, e.extent(id))).collect();
        for (id, half) in frames {
            let p = e.part_mut(&id).unwrap();
            p.matter.remove(RESERVE);
            if who == other
                && let Some(n) = p.cells.remove(anatomy::STORE)
            {
                p.functions.remove(anatomy::STORE);
                p.functions.insert("function:contract".into());
                *p.cells.entry("function:contract".into()).or_default() += n;
                crate::mosaic::sync(p, half);
            }
        }
    }
    let mut sim = Simulation::new(g, Execution::Individuals).unwrap();
    for who in [id, other] {
        let tissue = |s: &Simulation| {
            anatomy::held(
                s.state().population.get(who).unwrap(),
                &s.genesis().rules,
                TISSUE,
            )
        };
        let before = tissue(&sim);
        let total = sim.matter();
        assert_eq!(
            sim.execute(who, None, "body:upkeep-1", None).outcome,
            Outcome::Accepted
        );
        assert!(tissue(&sim) < before);
        assert_eq!(sim.matter(), total);
        let body = sim.state().population.get(who).unwrap();
        assert_eq!(
            body.living().any(|(_, p)| p.nourishment.is_some()),
            who == id
        );
    }
}
