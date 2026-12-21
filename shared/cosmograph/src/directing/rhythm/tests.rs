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

#[test]
fn a_tap_plays_each_enabled_due_voice_once_across_reload_and_rejects_a_lost_grant() {
    let (mut s, plant, _) = world(true);
    s.sim.state.population.lift(plant).unwrap().method = crate::schema::Method::Deliberative;
    let participant = s.sim.join().unwrap();
    s.sim.take(participant, plant).unwrap();
    let mut phrase = Phrase::new(Meter {
        pulses_per_measure: 12,
        measures: 4,
    })
    .unwrap();
    let mut short = toggle(true);
    short.rhythm.subdivisions = 4;
    let mut long = toggle(true);
    long.function = functions(&s.sim, plant)
        .unwrap()
        .into_iter()
        .find(|k| *k != short.function)
        .unwrap();
    phrase.record(&s.sim, plant, 0, short.clone()).unwrap();
    phrase.record(&s.sim, plant, 0, long.clone()).unwrap();
    long.on = false;
    phrase.record(&s.sim, plant, 24, long).unwrap();
    let tempo = Tempo {
        measure_us: 1_200_000,
        tolerance_us: 20_000,
        samples_per_second: 48_000,
    };
    let mut performance =
        Performance::begin(&s.sim, participant, plant, phrase, tempo, 1_000_000).unwrap();
    assert_eq!(
        performance
            .next_measure(Tempo {
                measure_us: 600_000,
                ..tempo
            })
            .unwrap(),
        12
    );
    let hit = |input_us, latency_us| Input {input_us, latency_us, ..Default::default()};
    for pulse in 0..12 {
        let tap = (pulse != 3).then_some(1_000_000 + pulse * 100_000 + 50_000);
        let beat = performance
            .admit(&s.sim, participant, pulse, &hit(tap, 50_000))
            .unwrap();
        assert_eq!(
            beat.due.len(),
            usize::from(pulse % 3 == 0) + usize::from(pulse % 4 == 0)
        );
        assert_eq!(
            beat.sounded().count(),
            if pulse == 3 { 0 } else { beat.due.len() }
        );
    }
    let saved = serde_json::to_vec(&performance).unwrap();
    let mut restored: Performance = serde_json::from_slice(&saved).unwrap();
    assert!(
        restored
            .admit(&s.sim, participant + 1, 12, &hit(Some(2_200_000), 0))
            .is_err()
    );
    assert!(
        restored
            .admit(&s.sim, participant, 11, &hit(Some(2_200_000), 0))
            .is_err()
    );
    assert_eq!(restored, performance);
    let beat = restored
        .admit(&s.sim, participant, 12, &hit(Some(2_250_000), 50_000))
        .unwrap();
    assert_eq!(beat.sample, 105_600);
    assert_eq!(beat.sounded().count(), 2);
    assert!(beat.changes.is_empty());
    assert!(
        restored
            .admit(&s.sim, participant, 12, &hit(Some(2_250_000), 50_000))
            .is_err()
    );
    for pulse in 13..24 {
        let beat = restored
            .admit(&s.sim, participant, pulse, &hit(Some(0), 0))
            .unwrap();
        assert_eq!(beat.at_us, 2_200_000 + (pulse - 12) * 50_000);
        assert_eq!(beat.timing, Timing::Miss);
        assert_eq!(beat.sounded().count(), 0);
    }
    let beat = restored
        .admit(&s.sim, participant, 24, &hit(Some(2_800_000), 0))
        .unwrap();
    assert_eq!(beat.sounded().collect::<Vec<_>>(), [&short.function]);
    s.sim.leave(participant, plant).unwrap();
    assert!(
        restored
            .admit(&s.sim, participant, 25, &hit(Some(2_850_000), 0))
            .is_err()
    );
    assert_eq!(restored.pulse(), 25);
}

#[test]
fn movement_changes_contact_without_retiming_the_note_or_recounting_the_group() {
    let (mut s, plant, grazer) = world(true);
    let population = living_members(&s.sim).unwrap();
    assert!(population > 0);
    let site = s.sim.state.population.get(plant).unwrap().place;
    let move_to = |s: &mut Session, actor: Id, x| {
        let life = s.sim.state.population.lift(actor).unwrap();
        life.place = site;
        s.sim.state.spatial_poses.insert(
            actor,
            crate::spatial::foraging::Resident {
                site,
                arrived: life.arrived,
                pose: crate::spatial::Pose {
                    at: [x, 0, 0],
                    ..Default::default()
                },
                travel: None,
            },
        );
    };
    let beat = Beat {
        actor: plant,
        pulse: 12,
        tick: s.sim.state.tick,
        at_us: 0,
        sample: 0,
        timing: Timing::Hit,
        changes: vec![],
        due: BTreeSet::from(["function:fix".into()]),
    };
    for (x, y, gap) in [(0, 2, 2), (1, 2, 1), (1, 3, 2), (0, 1, 1)] {
        move_to(&mut s, grazer, y);
        move_to(&mut s, plant, x);
        assert_eq!(
            beat.after_movement(&s.sim, grazer).unwrap(),
            Some([gap, 0, 0])
        );
        assert_eq!(living_members(&s.sim).unwrap(), population);
    }
    s.sim.state.population.lift(grazer).unwrap().alive = false;
    assert_eq!(beat.after_movement(&s.sim, grazer).unwrap(), None);
    assert_eq!(living_members(&s.sim).unwrap(), population - 1);
}

#[test]
fn dormant_or_grouped_lives_count_but_ground_and_player_seats_do_not() {
    let g = crate::Founding {
        population: 101,
        cohort_size: 100,
        ..Default::default()
    }
    .generate()
    .unwrap();
    let mut sim = Simulation::new(g, Execution::Grouped).unwrap();
    assert_eq!(living_members(&sim).unwrap(), 101);
    sim.join().unwrap();
    let member = sim
        .state
        .population
        .groups
        .iter()
        .find(|(_, group)| group.count == 100)
        .unwrap()
        .0
        + 1;
    sim.state.population.lift(member).unwrap().method = crate::schema::Method::Inert;
    assert_eq!(living_members(&sim).unwrap(), 101);
    sim.state.population.lift(member).unwrap().alive = false;
    assert_eq!(living_members(&sim).unwrap(), 100);
}

#[test]
fn a_tied_passage_cannot_be_won_by_input_order_or_a_second_claim() {
    let first = Beat {
        actor: 12,
        pulse: 12,
        tick: 4,
        at_us: 150_000,
        sample: 7200,
        timing: Timing::Hit,
        changes: vec![],
        due: BTreeSet::from(["function:swim".into(), "function:sting".into()]),
    };
    let second = Beat {
        actor: 5,
        ..first.clone()
    };
    let a = Swim {
        beat: &first,
        function: "function:swim",
        strength: 8,
    };
    let b = Swim { beat: &second, ..a };
    let tied = Passage::contest(1, &[a, b]).unwrap();
    assert_eq!(tied, Passage::contest(1, &[b, a]).unwrap());
    assert!(tied.admitted.is_empty());
    assert_eq!(tied.blocked, [5, 12].into());
    for beat in [&first, &second] {
        assert!(beat.sounded().any(|f| f == "function:sting"));
    }
    assert!(Passage::contest(1, &[a, a]).is_err());
    assert_eq!(
        Passage::contest(2, &[a, b]).unwrap().admitted,
        [5, 12].into()
    );
    assert_eq!(
        Passage::contest(1, &[a, Swim { strength: 9, ..b }])
            .unwrap()
            .admitted,
        [5].into()
    );
    let missed = Beat {
        timing: Timing::Miss,
        ..second.clone()
    };
    assert_eq!(
        Passage::contest(1, &[a, Swim { beat: &missed, ..b }])
            .unwrap()
            .admitted,
        [12].into()
    );
    let late = Beat {
        pulse: 13,
        ..second
    };
    assert!(Passage::contest(1, &[a, Swim { beat: &late, ..a }]).is_err());
}

#[test]
fn integer_window_endpoints_must_not_accept_one_tap_twice() {
    let tempo = Tempo {
        measure_us: 31,
        tolerance_us: 5,
        samples_per_second: 48000,
    };
    assert!(tempo.check(3).is_err());
    assert!(
        Tempo {
            measure_us: 33,
            ..tempo
        }
        .check(3)
        .is_ok()
    );
}
