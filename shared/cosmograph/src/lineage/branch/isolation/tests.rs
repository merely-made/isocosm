// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::{
    Execution, Founding, Session,
    schema::{Continuity, Journey, WorkState},
};
use Denominator::{BornSince, Living};

fn event(order: Id) -> BirthEvent {
    // All generations can occur in one tick; sibling order is not depth.
    BirthEvent { tick: 3, order }
}

fn colonized(sites: Id) -> Isolation {
    let established = (0..sites).map(|home| (home, event(0))).collect();
    Isolation {
        established,
        exchanges: vec![],
    }
}

fn family(home: Id, orders: &[Id]) -> Ancestry {
    Ancestry {
        home,
        births: orders.iter().copied().map(event).collect(),
    }
}

fn row(a: Ancestry, count: u64) -> MemberRow {
    MemberRow {
        first: 0,
        count,
        offspring: 0,
        ancestry: Some(a),
    }
}

fn view<'a>(history: &'a Isolation, rows: &[MemberRow], depth: u16) -> Evidence<'a> {
    Evidence::new(history, String::new(), rows, depth).unwrap()
}

#[test]
fn siblings_and_long_chains_agree_with_full_parentage() {
    let mut history = colonized(2);
    let parent = family(0, &[]);
    let siblings: Vec<_> = (1..=10)
        .map(|n| record(&mut history, &parent, Some(0), event(n), 3))
        .collect();
    assert!(siblings.iter().all(|a| a.births.len() == 1));
    let grandchild = record(&mut history, &siblings[9], None, event(11), 3);
    assert_eq!(grandchild, family(0, &[10, 11]), "journeys retain home");
    assert!(history.exchanges.is_empty());
    for depth in [1, 2, 3, 9] {
        let mut line = parent.clone();
        let mut full = Vec::new();
        for n in 1..=24 {
            line = record(&mut history, &line, Some(0), event(n), depth);
            full.push(event(n));
            let expected = &full[full.len().saturating_sub(usize::from(depth))..];
            assert_eq!(&line.births, expected);
            let e = view(&history, &[row(line.clone(), 1)], depth);
            for after in 0..=n {
                let all = full.iter().filter(|&&b| b > event(after)).count();
                assert_eq!(
                    e.active[&0].count(event(after)).majority(Living),
                    all >= usize::from(depth)
                );
            }
        }
    }
}

#[test]
fn founders_and_post_exchange_births_have_distinct_denominators() {
    let mut history = colonized(2);
    let rows: Vec<_> = (0..2)
        .flat_map(|home| {
            [
                row(family(home, &[]), 10),
                row(family(home, &[1]), 4),
                row(family(home, &[2, 3, 4]), 6),
            ]
        })
        .collect();
    let reading = view(&history, &rows, 3);
    let pair = reading.pair(0, 1).unwrap();
    assert_eq!(
        pair.counts,
        [Count {
            living: 20,
            born_since: 10,
            qualified: 6
        }; 2]
    );
    assert!(!pair.separated(Living), "6/20");
    assert!(pair.separated(BornSince), "6/10");
    assert_eq!(reading.components(Living), [vec![0, 1]]);
    assert_eq!(reading.components(BornSince), [vec![0], vec![1]]);

    // Only the living members born strictly after the most recent
    // exchange belong in the second denominator, not all non-founders.
    record(&mut history, &family(1, &[]), Some(0), event(4), 3);
    let pair = view(&history, &rows, 3).pair(0, 1).unwrap();
    assert_eq!(
        pair.counts,
        [Count {
            living: 20,
            born_since: 0,
            qualified: 0
        }; 2]
    );
    assert!(!pair.separated(BornSince));
    assert!(!pair.separated(Living));
}

#[test]
fn strict_majority_on_each_side_not_reproductive_weight_or_a_mean() {
    let history = colonized(2);
    let mut rows = [
        row(family(0, &[1, 2, 3]), 6),
        row(family(0, &[3]), 4),
        row(family(1, &[4, 5, 6]), 5),
        row(family(1, &[6]), 5),
    ];
    rows[2].offspring = 500;
    let before = view(&history, &rows, 3);
    let pair = before.pair(1, 0).unwrap();
    assert_eq!(pair.homes, [0, 1]);
    assert_eq!(
        pair.counts.map(|c| (c.qualified, c.living)),
        [(6, 10), (5, 10)]
    );
    assert!(!pair.separated(Living));
    assert_eq!(before.components(Living), [vec![0, 1]]);
    assert!(
        view(&history, &rows, 1)
            .pair(0, 1)
            .unwrap()
            .separated(Living)
    );
    rows[2].count = 6;
    rows[3].count = 4;
    assert_eq!(
        view(&history, &rows, 3).components(Living),
        [vec![0], vec![1]]
    );
    assert_eq!(view(&history, &rows, 4).components(Living), [vec![0, 1]]);
    assert!(before.pair(0, 0).is_none());
    assert!(before.pair(1, 9).is_none());
}

#[test]
fn only_the_migrants_two_homes_reset_even_in_one_tick_and_across_reload() {
    let mut history = colonized(3);
    let parent = family(0, &[1, 2, 3]);
    let rows: Vec<_> = (0..3).map(|h| row(family(h, &[4, 5, 6]), 5)).collect();
    // Each child could scatter to a different residence; only the parent's
    // actual breeding site enters the event.
    for order in 7..=16 {
        let child = record(&mut history, &parent, Some(0), event(order), 3);
        assert_eq!(child.home, 0);
    }
    assert_eq!(view(&history, &rows, 3).components(Living).len(), 3);
    let migrant = record(&mut history, &parent, Some(1), event(17), 3);
    assert_eq!(migrant.home, 1);
    assert_eq!(parent.home, 0);
    let reset = view(&history, &rows, 3);
    assert_eq!(reset.pair(0, 1).unwrap().after, event(17));
    assert_eq!(reset.components(Living), [vec![0, 1], vec![2]]);
    assert!(reset.pair(1, 2).unwrap().separated(Living));
    let migrant = record(&mut history, &migrant, Some(0), event(18), 3);
    assert_eq!(
        history.exchanges,
        [Exchange {
            homes: [0, 1],
            last: event(18)
        }]
    );
    let f1 = record(&mut history, &migrant, Some(0), event(19), 3);
    let f2 = record(&mut history, &f1, Some(0), event(20), 3);
    let other = row(family(1, &[19, 20, 21]), 1);
    let before = view(&history, &[row(f2.clone(), 1), other.clone()], 3);
    assert!(
        !before.pair(0, 1).unwrap().separated(Living),
        "reset is not a generation"
    );
    let bytes = serde_json::to_vec(&(&history, &f2)).unwrap();
    let (mut resumed, child): (Isolation, Ancestry) = serde_json::from_slice(&bytes).unwrap();
    let f3 = record(&mut history, &f2, Some(0), event(22), 3);
    assert_eq!(record(&mut resumed, &child, Some(0), event(22), 3), f3);
    assert_eq!(resumed, history);
    assert!(
        view(&resumed, &[row(f3, 1), other], 3)
            .pair(0, 1)
            .unwrap()
            .separated(Living)
    );
}

#[test]
fn exchanges_through_a_third_home_keep_the_component_whole() {
    let mut history = colonized(4);
    let rows: Vec<_> = (0..3)
        .map(|home| row(family(home, &[1, 2, 3]), 2))
        .collect();
    let migrant = family(2, &[1, 2, 3]);
    record(&mut history, &migrant, Some(0), event(4), 3);
    record(&mut history, &migrant, Some(1), event(5), 3);
    let bridged = view(&history, &rows, 3);
    assert!(bridged.pair(0, 1).unwrap().separated(Living));
    assert_eq!(bridged.components(Living), [vec![0, 1, 2]]);
    assert!(bridged.pair(0, 3).is_none(), "extinct homes have no voice");
    let later: Vec<_> = (0..3)
        .map(|home| row(family(home, &[6, 7, 8]), 2))
        .collect();
    assert_eq!(
        view(&history, &later, 3).components(Living),
        [vec![0], vec![1], vec![2]]
    );
    history.established.insert(2, event(7));
    assert_eq!(
        view(&history, &later, 3).components(Living),
        [vec![0, 1, 2]]
    );
}

#[test]
fn scoped_reading_ignores_visits_residence_and_time_in_both_modes() {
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
    let source = g
        .population
        .groups
        .values()
        .find(|g| g.entity.lineage == "lineage:0")
        .unwrap()
        .entity
        .clone();
    g.population = Default::default();
    for site in 0..3 {
        let id = g.population.insert(source.clone(), 1).unwrap();
        g.population.lift(id).unwrap().place = site;
        if site == 2 {
            g.found_branch(id, "branch:marsh".into()).unwrap();
        }
    }
    let scope = DescentScope {
        lineage: "lineage:0".into(),
        subclade: None,
    };
    let off = Session::new(g.clone(), Execution::Individuals).unwrap();
    assert!(read(&off.sim, scope.clone(), 0).is_err());
    g.rules.continuity = Some(Continuity::natural());
    let mut readings = Vec::new();
    for mode in [Execution::Individuals, Execution::Grouped] {
        let mut sim = Session::new(g.clone(), mode).unwrap().sim;
        let initial = read(&sim, scope.clone(), 0).unwrap();
        assert_eq!(initial.components(Living), [vec![0, 1]]);
        let before = initial.pair(0, 1).unwrap();
        let digest = initial.source().to_owned();
        sim.state.tick += 100;
        let first = *sim.state.population.groups.keys().next().unwrap();
        let actor = sim.state.population.lift(first).unwrap();
        actor.journey = Some(Journey {
            from: 0,
            to: 1,
            departed: 100,
            arrives: 104,
            border: None,
        });
        actor.work = Some(Box::new(WorkState {
            last_rest: Some(100),
            ..Default::default()
        }));
        let mut newborn = actor.clone();
        newborn.inherit_birth();
        assert!(newborn.work.is_none());
        assert!(actor.work.is_some());
        let travel = read(&sim, scope.clone(), 0).unwrap();
        assert_eq!(travel.pair(0, 1), Some(before));
        assert_ne!(travel.source(), digest);
        let actor = sim.state.population.lift(first).unwrap();
        actor.journey = None;
        actor.place = 1;
        let visited = read(&sim, scope.clone(), 0).unwrap();
        assert_eq!(visited.pair(0, 1), Some(before));
        readings.push((visited.source().to_owned(), before));
    }
    assert_eq!(readings[0], readings[1]);
}

#[test]
fn sparse_and_dense_costs_retain_only_actual_resets() {
    use std::{hint::black_box, time::Instant};
    for n in [16, 64, 256] {
        let mut history = colonized(n);
        let rows: Vec<_> = (0..n)
            .map(|home| row(family(home, &[1, 2, 3]), 4))
            .collect();
        for dense in [false, true] {
            if dense {
                let mut order = 4;
                for left in 0..n {
                    for right in (left + 1)..n {
                        record(
                            &mut history,
                            &family(left, &[]),
                            Some(right),
                            event(order),
                            3,
                        );
                        order += 1;
                    }
                }
            }
            let pairs = n * (n - 1) / 2;
            assert_eq!(
                history.exchanges.len() as u64,
                if dense { pairs } else { 0 }
            );
            let bytes = serde_json::to_vec(&(&history, &rows)).unwrap().len();
            let mut times = Vec::new();
            for rep in 0..8 {
                let started = Instant::now();
                let groups = black_box(view(&history, &rows, 3).components(Living));
                let elapsed = started.elapsed().as_micros();
                assert_eq!(groups.len() as u64, if dense { 1 } else { n });
                if rep != 0 {
                    times.push(elapsed);
                }
            }
            times.sort_unstable();
            eprintln!(
                "homes={n} members={} rows={} pairs={pairs} resets={} evidence_json={bytes} component_median_us={}",
                4 * n,
                rows.len(),
                history.exchanges.len(),
                times[3]
            );
        }
    }
}
