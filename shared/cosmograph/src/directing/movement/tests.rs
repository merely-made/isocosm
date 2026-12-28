use super::*;

fn left_turn() -> Demonstration {
    let left = To::Cell([-1, 0, 0]);
    Demonstration::new(
        1,
        4,
        vec![
            Step::new(To::Stay).read(Input::Left, 0),
            Step::new(To::Cell([1, 0, 0])).read(Input::Left, 0),
            Step::new(left.clone()).read(Input::Left, 1),
        ],
        left,
    )
    .unwrap()
}

fn prefer(which: Input) -> MovementRule {
    MovementRule::written(
        &Settings::default(),
        &[Clause {
            when: None,
            prefer: which,
            weight: 100,
        }],
    )
    .unwrap()
}

#[test]
fn an_ordered_record_teaches_turns_without_inventing_a_rival() {
    let settings = Settings::default();
    let parent = MovementRule::founded(&settings);
    let mut record = Record {
        plays: vec![left_turn()],
    };
    let early = record.fit(&parent, &settings).unwrap();
    record.plays = (0..512)
        .map(|tick| Demonstration {
            tick,
            ..left_turn()
        })
        .collect();
    let rule = record.fit(&parent, &settings).unwrap();
    assert!(rule.direct[Input::Left as usize * 2] > early.direct[Input::Left as usize * 2]);
    assert_eq!(rule.direct[Input::Rivals as usize * 2], 0);
    assert_eq!(rule.direct[Input::RivalSlope as usize * 2], 0);
    assert!(record.verify(&rule, &parent, &settings));
    let outcomes = record.compare(&rule, 7).unwrap();
    assert_eq!(record.digest(), "47c280444fedfec15ee2dd5dc79b62e2fbc4d1900886671a5cc325a37e3451cd");
    assert_eq!(crate::digest(&rule), "adb11260629f8beaa21bd97408f8d7766b13043bde02701d87bb058fd0576d02");
    assert!(outcomes.matched > outcomes.trials * 95 / 100);
    assert!(record.compare(&parent, 7).unwrap().matched < outcomes.matched);
    let mut hidden = Step::new(To::Cell([-1, 0, 0]));
    assert_eq!(rule.score(&hidden), 0);
    hidden.inputs[Input::Left as usize] = Some(1);
    assert!(rule.score(&hidden) > 0);
    record.plays[0].chosen = To::Stay;
    assert!(!record.verify(&rule, &parent, &settings));
}

#[test]
fn writing_reloading_and_expanding_the_list_preserve_the_table() {
    let mut settings = Settings::default();
    let rule = MovementRule::written(
        &settings,
        &[
            Clause {
                when: Some((Input::FoodSlope, 1)),
                prefer: Input::Food,
                weight: 100,
            },
            Clause {
                when: None,
                prefer: Input::Ahead,
                weight: 80,
            },
        ],
    )
    .unwrap();
    let copy: MovementRule = serde_json::from_slice(&serde_json::to_vec(&rule).unwrap()).unwrap();
    let choices = vec![
        Step::new(To::Stay),
        Step::new(To::Cell([1, 0, 0])).read(Input::Ahead, 1),
        Step::new(To::Cell([0, 1, 0]))
            .read(Input::Food, 2)
            .read(Input::FoodSlope, 1),
    ];
    let mut situations = vec![Situation {
        name: "stronger smell".into(),
        choices,
    }];
    let table = rule.table(&situations).unwrap();
    assert_eq!(table["stronger smell"][0].0, To::Cell([0, 1, 0]));
    settings.extensions.push("new".into());
    copy.validate(&settings).unwrap();
    for step in &mut situations[0].choices {
        step.extension(&settings, "new", Some(500)).unwrap();
    }
    situations[0].choices.reverse();
    assert_eq!(table, copy.table(&situations).unwrap());
    assert_ne!(
        Standards::default().offer(&prefer(Input::Ahead)).unwrap(),
        Standards::default().offer(&prefer(Input::Stay)).unwrap()
    );
}

#[test]
fn scaling_ten_thousand_members_tracks_single_choices_and_survives_a_reordered_menu() {
    let settings = Settings::default();
    let mut choices = vec![Step::new(To::Stay)];
    for site in 1..=3 {
        choices.push(Step::new(To::Road {
            process: format!("move:{site}"),
            site,
        }));
    }
    let roads = Roads {
        rule: MovementRule::founded(&settings),
        choices,
    };
    let mut reversed = roads.choices.clone();
    reversed.reverse();
    for seed in [0, 1, 3, 42, 1403, 2026] {
        let count = 10000;
        let sample = roads.sample(&roads.choices, &settings, seed, 1, 1, count, 17, seed);
        assert_eq!(sample.values().sum::<u64>(), count);
        assert_eq!(
            sample,
            roads.sample(&reversed, &settings, seed, 1, 1, count, 17, seed)
        );
        let mut actual = BTreeMap::new();
        for member in (1..=count).rev() {
            let to = roads
                .rule
                .choose(seed, member, 17, &reversed)
                .unwrap()
                .to
                .clone();
            *actual.entry(to).or_insert(0u64) += 1;
        }
        assert_eq!(
            actual,
            roads.sample(
                &roads.choices,
                &Settings {
                    sample: 10000,
                    ..settings.clone()
                },
                seed,
                1,
                1,
                count,
                17,
                seed
            )
        );
        for (to, n) in actual {
            let error = n.abs_diff(sample.get(&to).copied().unwrap_or(0));
            assert!(
                error * error * 64 <= 9 * n * (count - n),
                "{seed} {to:?} {n} {sample:?}"
            );
        }
    }
}

#[test]
fn played_starters_found_the_whole_repertoire_and_legacy_recipes_stay_opted_out() {
    use crate::{Execution, Founding, Session};
    let mut starter = Founding::starter(3);
    let genesis = starter.generate().unwrap();
    let settings = genesis.rules.directing_ref().movement.as_ref().unwrap();
    let rule = MovementRule::founded(settings);
    let moving: Vec<_> = genesis.lineages.values().filter(|l| l.decides.is_some()).collect();
    assert!(moving.len() > 1);
    assert!(moving.iter().all(|l| l.movement.as_ref() == Some(&rule)));
    let session = Session::new(genesis, Execution::Grouped).unwrap();
    let save = session.save();
    assert_eq!(Session::load(save.clone(), Execution::Grouped).unwrap().save(), save);
    starter.movement = None;
    let legacy = serde_json::to_value(&starter).unwrap();
    assert!(legacy.get("movement").is_none());
    let before: Founding = serde_json::from_value(legacy).unwrap();
    let past = before.generate().unwrap();
    assert!(past.rules.directing_ref().movement.is_none());
    assert!(past.lineages.values().all(|l| l.movement.is_none()));
    let session = Session::new(past, Execution::Grouped).unwrap();
    let save = session.save();
    assert_eq!(Session::load(save.clone(), Execution::Grouped).unwrap().save(), save);
}
