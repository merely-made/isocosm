use super::*;
use cosmograph::Session;

fn transfer(from: Binding, to: Binding, amount: u64) -> Effect {
    Effect::Transfer {
        from,
        to,
        account: "world:soil".into(),
        amount: amount.into(),
    }
}

fn land(count: u64, supply: u64, quantity: u64) -> Genesis {
    let mut gather = due(
        "test:gather",
        0,
        vec![Query::Alive(Binding::Actor)],
        vec![transfer(Binding::Place, Binding::Actor, quantity)],
    );
    gather.causation = Causation::Transition;
    let mut g = cohort(vec![gather]);
    g.rules.limits.entities = count + 1;
    g.population.groups.get_mut(&1).unwrap().count = count;
    g.population.next_id = count + 1;
    g.sites
        .get_mut(&0)
        .unwrap()
        .accounts
        .insert("world:soil".into(), supply);
    g
}

#[test]
fn shortage_and_surplus_match_each_member_including_the_unspent_remainder() {
    for supply in [0, 1, 2, 3, 4, 5, 6, 10] {
        let g = land(3, supply, 2);
        let mut fine = Session::new(g.clone(), Execution::Individuals).unwrap();
        let mut grouped = Session::new(g.clone(), Execution::Grouped).unwrap();
        let start = grouped.sim.budget().total();
        let reference = fine.advance(1).unwrap();
        let work = grouped.advance(1).unwrap();
        assert_eq!(
            fine.sim.entity_witness(),
            grouped.sim.entity_witness(),
            "stock {supply}"
        );
        assert_eq!(work.accepted, reference.accepted);
        assert_eq!(work.blocked, reference.blocked);
        assert!(work.evaluations < reference.evaluations);
        assert_eq!(grouped.sim.budget().total(), start);
        assert_eq!(
            grouped.sim.state().sites[&0].accounts["world:soil"],
            supply - 3 * (supply / 3).min(2)
        );
        let mut split = g;
        split.population.lift(2).unwrap();
        let mut split = Session::new(split, Execution::Grouped).unwrap();
        split.advance(1).unwrap();
        assert_eq!(split.sim.entity_witness(), grouped.sim.entity_witness());
    }
}

#[test]
fn a_trillion_claimants_make_one_demand_and_one_settlement() {
    let n = 1_000_000_000_000;
    let mut g = land(n, n + 2, 2);
    g.rules.limits.events_per_advance = 2;
    let mut session = Session::new(g.clone(), Execution::Grouped).unwrap();
    let before = session.sim.budget().total();
    let work = session.advance(1).unwrap();
    assert_eq!(
        (work.evaluations, work.represented, work.accepted),
        (2, n, n)
    );
    assert_eq!(session.sim.state().sites[&0].accounts["world:soil"], 2);
    assert_eq!(session.sim.budget().total(), before);
    let loaded = Session::load(session.save(), Execution::Grouped).unwrap();
    assert_eq!(loaded.sim.witness(), session.sim.witness());
    g.rules.limits.events_per_advance = 1;
    let mut short = Session::new(g, Execution::Grouped).unwrap();
    let prior = short.sim.witness();
    assert!(short.advance(1).unwrap_err().contains("operation budget"));
    assert_eq!(short.sim.witness(), prior);
}

#[test]
fn a_failed_shared_plan_respects_the_limit_before_collecting_a_trillion_rows() {
    let mut g = land(1_000_000_000_000, 10, 1);
    g.rules.processes.get_mut("test:gather").unwrap().note = true;
    g.rules.limits.events_per_advance = 3;
    let mut s = Session::new(g, Execution::Grouped).unwrap();
    let before = s.sim.witness();
    assert!(s.advance(1).unwrap_err().contains("demands"));
    assert_eq!(s.sim.witness(), before);
}

#[test]
fn a_condition_and_its_nutrient_return_are_each_counted_once() {
    let mut g = land(3, 7, 1);
    let gather = g.rules.processes.get_mut("test:gather").unwrap();
    gather.effects = vec![
        transfer(Binding::Actor, Binding::Place, 1),
        Effect::Condition {
            key: "test:fertility".into(),
            delta: 2,
        },
    ];
    g.rules.conditions.insert("test:fertility".into());
    let mut fine = Session::new(g.clone(), Execution::Individuals).unwrap();
    let mut grouped = Session::new(g, Execution::Grouped).unwrap();
    fine.advance(1).unwrap();
    let work = grouped.advance(1).unwrap();
    assert_eq!(work.accepted, 3);
    assert_eq!(work.evaluations, 1);
    let site = &grouped.sim.state().sites[&0];
    assert_eq!(site.conditions["test:fertility"], 6);
    assert_eq!(site.accounts["world:soil"], 10);
    assert_eq!(fine.sim.entity_witness(), grouped.sim.entity_witness());
}
