// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::{Execution, Session, probe::BodyFounding, senses::Senses};

fn world(sensing: bool) -> (Session, Id, Id) {
    let mut g = BodyFounding {
        seed: 3,
        ..Default::default()
    }
    .generate()
    .unwrap()
    .genesis;
    g.rules.senses = sensing.then(Senses::default);
    let first = |line: &str| {
        *g.population
            .groups
            .iter()
            .find(|(_, c)| c.entity.lineage == line && c.entity.alive)
            .unwrap()
            .0
    };
    let (plant, grazer) = (first("lineage:0"), first("lineage:1"));
    (Session::new(g, Execution::Grouped).unwrap(), plant, grazer)
}

fn toggle(on: bool) -> Toggle {
    Toggle {
        function: "function:fix".into(),
        rhythm: Rhythm {
            cycle: 1,
            subdivisions: 3,
        },
        on,
        when: vec![Condition {
            reading: "sense:soil".into(),
            min: 0,
            max: u64::MAX,
        }],
    }
}

fn phrase() -> Phrase {
    Phrase::new(Meter {
        pulses_per_measure: 6,
        measures: 4,
    })
    .unwrap()
}

#[test]
fn a_phrase_repeats_against_current_senses_and_living_parts() {
    let (s, plant, grazer) = world(true);
    let mut p = phrase();
    let mut on = toggle(true);
    let soil = s.sim.sensed(plant, "sense:soil").unwrap();
    on.when[0].min = soil;
    on.when[0].max = soil;
    p.record(&s.sim, plant, 2, toggle(false)).unwrap();
    p.record(&s.sim, plant, 0, on).unwrap();
    let active = BTreeSet::from(["function:fix".into()]);
    let silent = BTreeSet::new();
    assert!(p.requests(&s.sim, plant, 0, &active).unwrap().is_empty());
    assert!(p.requests(&s.sim, grazer, 0, &silent).unwrap().is_empty());
    assert!(p.requests(&s.sim, plant, 1, &silent).unwrap().is_empty());
    assert!(!p.requests(&s.sim, plant, 2, &active).unwrap()[0].on);
    let saved = serde_json::to_vec(&p).unwrap();
    let copy: Phrase = serde_json::from_slice(&saved).unwrap();
    let restored = Session::load(s.save(), Execution::Individuals).unwrap();
    assert_eq!(
        copy.requests(&restored.sim, plant, 24, &silent).unwrap(),
        vec![Change {
            function: "function:fix".into(),
            on: true
        }]
    );

    let (unaware, other, _) = world(false);
    assert!(
        copy.requests(&unaware.sim, other, 26, &active)
            .unwrap()
            .is_empty()
    );
    let mut changed = s.sim.genesis().clone();
    let site = changed
        .population
        .get(plant)
        .unwrap()
        .resident_site()
        .unwrap();
    changed
        .sites
        .get_mut(&site)
        .unwrap()
        .accounts
        .insert("world:soil".into(), soil ^ 1);
    let sim = Simulation::new(changed, Execution::Grouped).unwrap();
    assert_ne!(sim.sensed(plant, "sense:soil"), Some(soil));
    assert!(copy.requests(&sim, plant, 24, &silent).unwrap().is_empty());
}

#[test]
fn two_and_three_share_a_grid_and_long_cycles_keep_their_phase() {
    let (s, plant, _) = world(true);
    let mut p = phrase();
    let other = functions(&s.sim, plant)
        .unwrap()
        .into_iter()
        .find(|k| k != "function:fix")
        .unwrap();
    let mut slow = toggle(true);
    slow.function = other.clone();
    slow.rhythm = Rhythm {
        cycle: 3,
        subdivisions: 2,
    };
    p.record(&s.sim, plant, 0, slow).unwrap();
    p.record(&s.sim, plant, 0, toggle(true)).unwrap();
    let requests = |pulse| p.requests(&s.sim, plant, pulse, &BTreeSet::new()).unwrap();
    assert_eq!(requests(0).len(), 2);
    assert_eq!(requests(24).len(), 1);
    assert_eq!(requests(72), requests(0));
    let mut short = toggle(true);
    short.function = other;
    short.rhythm.subdivisions = 2;
    let mut pair = phrase();
    pair.record(&s.sim, plant, 3, short).unwrap();
    pair.record(&s.sim, plant, 2, toggle(true)).unwrap();
    for i in 0..6 {
        assert_eq!(
            pair.requests(&s.sim, plant, i, &BTreeSet::new())
                .unwrap()
                .len(),
            usize::from(i == 2 || i == 3)
        );
    }
}

#[test]
fn invalid_demos_and_forged_saved_meters_are_refused() {
    let (s, plant, grazer) = world(true);
    let mut p = phrase();
    p.record(&s.sim, plant, 0, toggle(true)).unwrap();
    let before = p.clone();
    assert!(p.record(&s.sim, plant, 0, toggle(false)).is_err());
    assert!(p.record(&s.sim, plant, 1, toggle(false)).is_err());
    assert!(p.record(&s.sim, grazer, 2, toggle(true)).is_err());
    let mut impossible = toggle(true);
    impossible.when[0].reading = "sense:unknown".into();
    assert!(p.record(&s.sim, plant, 2, impossible).is_err());
    assert_eq!(before, p);
    for n in [0, 4, 7] {
        p.cues[0].toggle.rhythm.subdivisions = n;
        assert!(p.requests(&s.sim, plant, 0, &BTreeSet::new()).is_err());
    }
}
