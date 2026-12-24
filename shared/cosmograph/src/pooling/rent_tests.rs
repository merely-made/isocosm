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
    let a = bill(&e, &g.rules, Some(&d), RESERVE, TISSUE, 20, 0).unwrap();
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
    let b = bill(&e, &g.rules, Some(&d), RESERVE, TISSUE, 20, 0).unwrap();
    assert_eq!(b.reserve[&PartId(0)], 20);
    assert!(b.tissue.is_empty() && b.short.is_empty());
}

#[test]
fn a_shortfall_weakens_output_without_locking_out_recovery() {
    let mut g = world();
    let mut e = member(&g);
    let poor = bill(&e, &g.rules, None, RESERVE, TISSUE, 20, 0).unwrap();
    let id = PartId(1);
    let capacity =
        |body: &Entity, rules: &Rules| systems::capacity(body.extent(id), &body.parts[&id], rules);
    assert_eq!(capacity(&e, &g.rules), 2);
    e.part_mut(&id).unwrap().nourishment = Some(poor.short[&id]);
    assert_eq!(capacity(&e, &g.rules), 0);
    let fed = bill(&e, &g.rules, None, RESERVE, TISSUE, 4, 0).unwrap();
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

fn fork(g: &Genesis) -> Entity {
    let mut e = member(g);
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
    e
}

#[test]
fn competing_tips_share_a_single_trunk_and_a_cut_blocks_both() {
    let g = world();
    let mut e = fork(&g);
    let asks = Amounts::from([(PartId(2), 3), (PartId(3), 3)]);
    let stock = Amounts::from([(PartId(0), 10)]);
    for severed in [false, true] {
        e.body.as_mut().unwrap().parts[1].severed = severed;
        let got = systems::nutrients(&e, &g.rules, &asks, &stock, 0).unwrap();
        let total: u64 = got.parts.values().sum();
        assert_eq!(total, if severed { 0 } else { 2 });
        assert_eq!(got.debits.get(&PartId(0)).copied().unwrap_or(0), total);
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

fn activate(g: &mut Genesis) {
    g.rules.continuity = Some(Continuity {
        version: 1,
        development: false,
        isolation_depth: None,
        work: true,
    });
}

#[test]
fn two_destinations_on_separate_bills_share_the_trunk_only_in_the_due_tick() {
    let mut g = world();
    let mut e = fork(&g);
    let stock = Amounts::from([(PartId(0), 20)]);
    let ask = |part, amount| Amounts::from([(PartId(part), amount)]);
    let legacy = systems::nutrients(&e, &g.rules, &ask(2, 6), &stock, 3).unwrap();
    assert!(legacy.routes.is_none());
    activate(&mut g);
    let preview = systems::nutrients(&e, &g.rules, &ask(2, 1), &stock, 3).unwrap();
    let first = systems::nutrients(&e, &g.rules, &ask(2, 1), &stock, 3).unwrap();
    assert_eq!(first.routes, preview.routes);
    assert!(e.work.is_none());
    let routes = first.routes.unwrap();
    assert_eq!(
        routes,
        (0..=2)
            .map(|part| RouteUse {
                part: PartId(part),
                tick: 3,
                amount: 1
            })
            .collect::<Vec<_>>()
    );
    e.work.get_or_insert_with(Default::default).routes = routes;
    let second = systems::nutrients(&e, &g.rules, &ask(3, 6), &stock, 3).unwrap();
    assert_eq!(second.parts[&PartId(3)], 1);
    assert_eq!(second.debits[&PartId(0)], 1);
    let routes = second.routes.unwrap();
    assert_eq!(
        routes.iter().map(|r| r.amount).collect::<Vec<_>>(),
        [2, 2, 1, 1]
    );
    e.work.as_mut().unwrap().routes = routes;
    let exhausted = systems::nutrients(&e, &g.rules, &ask(2, 6), &stock, 3).unwrap();
    assert!(exhausted.routes.is_none() && exhausted.debits.is_empty());
    let next = systems::nutrients(&e, &g.rules, &ask(3, 6), &stock, 6).unwrap();
    assert_eq!(next.parts[&PartId(3)], 2);
    let routes = next.routes.unwrap();
    assert_eq!(routes.len(), 3);
    assert!(
        routes
            .iter()
            .all(|r| r.tick == 6 && r.amount == 2 && r.part != PartId(2))
    );
}

#[test]
fn two_six_unit_jobs_finish_in_order_and_upkeep_spends_the_same_allowance() {
    let mut g = world();
    activate(&mut g);
    for upkeep in [0, 1] {
        let mut e = fork(&g);
        let mut stock = Amounts::from([(PartId(0), 20)]);
        let mut owed = [6, 6];
        let mut completed = [0, 0];
        for tick in 1..=7 {
            let mut deliver = |part, due| {
                let asks = Amounts::from([(PartId(part), due)]);
                let plan = systems::nutrients(&e, &g.rules, &asks, &stock, tick).unwrap();
                let delivered = plan.parts.values().sum::<u64>();
                if let Some(routes) = plan.routes {
                    e.work.get_or_insert_with(Default::default).routes = routes;
                }
                for (id, amount) in plan.debits {
                    *stock.get_mut(&id).unwrap() -= amount;
                }
                delivered
            };
            if tick == 1 {
                assert_eq!(deliver(1, upkeep), upkeep);
            }
            for job in 0..2 {
                if owed[job] > 0 {
                    owed[job] -= deliver(2 + job as u32, owed[job]);
                    if owed[job] == 0 {
                        completed[job] = tick;
                    }
                }
            }
        }
        assert_eq!(completed, [3 + upkeep, 6 + upkeep]);
        assert_eq!(stock[&PartId(0)], 8 - upkeep);
    }
}

#[test]
fn ordered_transport_replays_a_refusal_two_bills_and_a_reload() {
    use crate::{
        Command, Session,
        rules::{Amount, Effect},
        simulation::Receipt,
    };
    let mut g = world();
    activate(&mut g);
    let id = grazer(&g);
    let actor = g.population.lift(id).unwrap();
    let room = anatomy::room(actor, &g.rules, RESERVE);
    if room > 0 {
        anatomy::give(actor, &g.rules, RESERVE, room)
            .unwrap()
            .unwrap();
    }
    let rent = "body:upkeep-1";
    let mut blocked = g.rules.processes[rent].clone();
    blocked.id = "body:blocked".into();
    blocked.period = None;
    blocked.effects.push(Effect::Transfer {
        from: Binding::Actor,
        to: Binding::Place,
        account: TISSUE.into(),
        amount: Amount::Fixed(1_000_000),
    });
    g.rules.processes.insert(blocked.id.clone(), blocked);
    let pay = |s: &mut Session, p: &str| {
        let reply = s
            .command(Command::Act {
                actor: id,
                target: None,
                process: p.into(),
                cause: None,
            })
            .unwrap();
        serde_json::from_str::<Receipt>(&reply).unwrap().accepted()
    };
    let mut s = Session::new(g, Execution::Grouped).unwrap();
    let before = s.sim.matter();
    assert!(!pay(&mut s, "body:blocked"));
    assert!(s.sim.state().population.get(id).unwrap().work.is_none());
    let mut framed = s.sim.clone();
    framed.frame = Some(Default::default());
    let place = framed.state().population.get(id).unwrap().place;
    let stale = framed
        .stage((id, None), place, None, 1, framed.state().next_action)
        .unwrap();
    assert!(framed.fits(&stale));
    assert!(framed.apply(id, None, rent, None, 1).accepted());
    assert!(!framed.fits(&stale), "stale allowance must not land");
    assert!(framed.apply(id, None, rent, None, 1).accepted());

    assert!(pay(&mut s, rent));
    let mut split = Session::load_json(
        &serde_json::to_vec(&s.save()).unwrap(),
        Execution::Individuals,
    )
    .unwrap();
    assert_eq!(s.sim.state_hash(), split.sim.state_hash());
    assert!(pay(&mut s, rent));
    assert!(pay(&mut split, rent));
    assert_eq!(s.sim.matter(), before);
    let after = s.sim.state().population.get(id).unwrap();
    assert!(!after.work.as_ref().unwrap().routes.is_empty());
    assert_eq!(
        Some(after),
        framed.state().population.get(id),
        "reprice inside a pass"
    );
    assert_eq!(s.sim.state_hash(), split.sim.state_hash());
    let replay = Session::load(s.save(), Execution::Individuals).unwrap();
    assert_eq!(s.sim.state_hash(), replay.sim.state_hash());
}

#[test]
fn a_refused_or_planned_bill_does_not_spend_route_capacity() {
    use crate::rules::{Amount, Effect};
    let mut g = world();
    activate(&mut g);
    let id = grazer(&g);
    let actor = g.population.lift(id).unwrap();
    let room = anatomy::room(actor, &g.rules, RESERVE);
    if room > 0 {
        anatomy::give(actor, &g.rules, RESERVE, room)
            .unwrap()
            .unwrap();
    }
    let rent = "body:upkeep-1";
    let mut refused = g.rules.processes[rent].clone();
    refused.id = "body:refused-rent".into();
    refused.period = None;
    refused.effects.push(Effect::Transfer {
        from: Binding::Actor,
        to: Binding::Place,
        account: TISSUE.into(),
        amount: Amount::Fixed(1_000_000),
    });
    g.rules.processes.insert(refused.id.clone(), refused);
    for mode in [Execution::Individuals, Execution::Grouped] {
        let mut sim = Simulation::new(g.clone(), mode).unwrap();
        let before = sim.state().population.get(id).unwrap().clone();
        assert!(
            sim.demands(id, None, rent, 1, sim.state().next_action)
                .is_some()
        );
        assert_eq!(sim.state().population.get(id).unwrap(), &before);
        let blocked = sim.execute(id, None, "body:refused-rent", None);
        assert!(!blocked.accepted());
        assert_eq!(sim.state().population.get(id).unwrap(), &before);
        assert!(sim.execute(id, None, rent, None).accepted());
        let after = sim.state().population.get(id).unwrap();
        let routes = &after
            .work
            .as_ref()
            .expect("a successful remote charge")
            .routes;
        assert!(!routes.is_empty());
        assert!(
            routes
                .iter()
                .all(|r| r.tick == sim.state().tick && r.amount > 0)
        );
    }
}
