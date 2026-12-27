#[path = "rhythm_paid/game.rs"]
mod game;
use cosmograph::{Command, Execution, Session, directing::rhythm::*, simulation::Outcome};
use game::*;
#[test]
fn the_native_pulse_pays_once_lunges_and_replays() {
    let mut g = game(3, 100);
    g.open();
    for n in 0..12 {
        g.session.perform(g.tap(n, [None, None])).unwrap();
    }
    let before = g.session.save();
    let actor = g.actors[0];
    let a = g.tap(12, [Some(1), None]);
    let report = g.session.perform(a.clone()).unwrap();
    assert_eq!(report.beats[&actor].sounded().count(), 2);
    assert!(matches!(
        report.sounds[&actor][STEP].result,
        Some(ResultOfPlay::Moved { cells: 1, .. })
    ));
    assert_eq!(
        report.sounds[&actor][STING].result,
        Some(ResultOfPlay::Applied(Outcome::Accepted))
    );
    assert_eq!(g.reserve(), [71, 73]);
    let accepted = g.session.sim.witness();
    assert!(g.session.perform(a.clone()).is_err());
    assert_eq!(accepted, g.session.sim.witness());
    let mut restored = Session::load(before, Execution::Grouped).unwrap();
    assert_eq!(restored.perform(a).unwrap(), report);
    assert_eq!(accepted, restored.sim.witness());
    let after = g.session.save();
    let restored =
        Session::load_json(&serde_json::to_vec(&after).unwrap(), Execution::Grouped).unwrap();
    assert_eq!(restored.performance().unwrap().unwrap(), report);
    assert_eq!(accepted, restored.sim.witness());
}

#[test]
fn a_tied_gap_uses_up_both_attempts_and_a_dodge_changes_both_distances() {
    for (distance, moves, gap) in [
        (3, [Some(1), Some(-1)], 1),
        (3, [Some(1), Some(1)], 1),
        (2, [Some(-1), Some(1)], 2),
    ] {
        let mut g = game(distance, 20);
        g.open();
        let before = g.session.sim.matter();
        let report = g.session.perform(g.tap(0, moves)).unwrap();
        for actor in g.actors {
            assert_eq!(
                report.sounds[&actor][STING].result,
                Some(ResultOfPlay::OutOfReach)
            );
            let step = &report.sounds[&actor][STEP];
            assert_eq!(step.effort, Some(Outcome::Accepted));
            assert_eq!(
                matches!(step.result, Some(ResultOfPlay::Blocked(_))),
                distance == 3 && moves[1] == Some(-1)
            );
        }
        assert_eq!(g.reserve(), [14, 14]);
        let [a, b] = g
            .actors
            .map(|id| g.session.sim.state().spatial_poses[&id].pose.at[0]);
        assert_eq!(a.abs_diff(b), gap + 2);
        assert_eq!(g.session.sim.matter(), before);
    }
}

#[test]
fn a_forged_price_and_a_lost_seat_do_not_charge_the_other_player() {
    let mut g = game(3, 20);
    let mut forged = g.score.clone();
    forged.voices.get_mut(STING).unwrap().effort = "test:sting".into();
    assert!(g.session.perform(Action::Open(forged)).is_err());
    g.open();
    let mut miss = g.tap(0, [Some(1), None]);
    let Action::Pulse(p) = &mut miss else {
        unreachable!()
    };
    p.inputs.get_mut(&g.seats[0]).unwrap().input_us = Some(0);
    let report = g.session.perform(miss).unwrap();
    assert_eq!(report.beats[&g.actors[0]].timing, Timing::Miss);
    assert_eq!(g.reserve(), [18, 18]);
    g.session
        .command(Command::Leave {
            participant: g.seats[1],
            critter: g.actors[1],
        })
        .unwrap();
    let before = g.session.save();
    assert!(g.session.perform(g.tap(1, [Some(1), None])).is_err());
    assert_eq!(g.session.save(), before);
}

#[test]
fn motion_in_water_needs_both_exchange_and_immersion_tolerance() {
    let mut g = game_at(3, 20, true);
    g.open();
    let actor = g.actors[0];
    let report = g.session.perform(g.tap(0, [Some(1), None])).unwrap();
    assert!(matches!(
        report.sounds[&actor][STEP].result,
        Some(ResultOfPlay::Moved { cells: 1, .. })
    ));
    assert_eq!(
        report.sounds[&actor][STING].result,
        Some(ResultOfPlay::Applied(Outcome::Accepted))
    );
    assert_eq!(g.reserve(), [15, 17]);
    let state = g.session.sim.state();
    let template = g
        .session
        .sim
        .genesis()
        .rules
        .spatial_templates
        .as_ref()
        .unwrap();
    let terrain = g
        .session
        .sim
        .site_geometry(0, &template.window, Default::default())
        .unwrap();
    let pose = &state.spatial_poses[&actor].pose;
    let member = state.population.get(actor).unwrap();
    let mut bottom_dweller = member.clone();
    bottom_dweller.traits.remove("support:buoyancy");
    let refusal = cosmograph::spatial::embodiment::check_member(
        &g.session.sim,
        &terrain.volume,
        &bottom_dweller,
        pose,
    )
    .unwrap_err();
    assert!(refusal.contains("suspension at rest"), "{refusal}");
    let grounded = cosmograph::spatial::embodiment::Grounding::new(&terrain.volume)
        .find_member(&bottom_dweller, pose.at, pose.yaw, [0; 3], &[], None)
        .unwrap();
    assert!(grounded.at[1] < pose.at[1]);
    cosmograph::spatial::embodiment::check_member(
        &g.session.sim,
        &terrain.volume,
        &bottom_dweller,
        &grounded,
    )
    .unwrap();
    for missing in ["exchange:water", "tolerance:immersion"] {
        let mut unfit = member.clone();
        unfit.traits.remove(missing);
        assert!(
            cosmograph::spatial::embodiment::check_member(
                &g.session.sim,
                &terrain.volume,
                &unfit,
                pose
            )
            .is_err()
        );
    }
}

#[test]
fn only_a_paid_reaching_contact_can_counter_the_opponent() {
    for both in [false, true] {
        let mut g = game(2, 20);
        let Play::Contact { counters, .. } = &mut g.score.voices.get_mut(STING).unwrap().play
        else {
            unreachable!()
        };
        counters.insert(STING.into());
        g.open();
        let mut action = g.tap(0, [Some(1), both.then_some(-1)]);
        let Action::Pulse(p) = &mut action else {
            unreachable!()
        };
        for input in p.inputs.values_mut() {
            input.direction = None;
        }
        let report = g.session.perform(action).unwrap();
        if both {
            for actor in g.actors {
                let contact = &report.sounds[&actor][STING];
                assert_eq!(contact.effort, Some(Outcome::Accepted));
                assert_eq!(contact.result, Some(ResultOfPlay::Countered));
            }
            assert_eq!(g.reserve(), [14, 14]);
        } else {
            assert_eq!(
                report.sounds[&g.actors[0]][STING].result,
                Some(ResultOfPlay::Applied(Outcome::Accepted))
            );
            assert_eq!(g.reserve(), [15, 17]);
        }
    }
}

#[test]
fn a_live_mute_overrides_a_recorded_cue_and_survives_resume() {
    let mut g = game(3, 20);
    g.open();
    let mut action = g.tap(0, [Some(1), None]);
    let Action::Pulse(p) = &mut action else {
        unreachable!()
    };
    p.inputs
        .get_mut(&g.seats[0])
        .unwrap()
        .toggles
        .insert(STING.into(), false);
    let report = g.session.perform(action).unwrap();
    let actor = g.actors[0];
    assert_eq!(report.beats[&actor].sounded().count(), 1);
    assert!(!report.sounds[&actor].contains_key(STING));
    assert_eq!(g.reserve(), [17, 18]);
    let mut resumed = Session::load(g.session.save(), Execution::Grouped).unwrap();
    let one = g.tap(1, [None, None]);
    let report = resumed.perform(one.clone()).unwrap();
    assert!(!report.sounds[&actor].contains_key(STING));
    let mut invalid = one;
    let Action::Pulse(p) = &mut invalid else {
        unreachable!()
    };
    p.inputs
        .get_mut(&g.seats[0])
        .unwrap()
        .toggles
        .insert(STING.into(), true);
    let before = g.session.save();
    assert!(g.session.perform(invalid).is_err());
    assert_eq!(g.session.save(), before);
}

#[test]
fn reversing_claimants_and_player_order_cannot_change_the_winner_or_debits() {
    for moves in [[Some(1), Some(-1)], [Some(1), None], [None, Some(-1)]] {
        let run = |reverse| {
            let mut g = ordered_game(3, 20, true, reverse);
            g.open();
            let report = g.session.perform(g.tap(0, moves)).unwrap();
            let poses = g
                .actors
                .map(|id| g.session.sim.state().spatial_poses[&id].pose.clone());
            (g.reserve(), poses, report.sounds)
        };
        assert_eq!(run(true), run(false));
    }
}

#[test]
fn conflicting_attempts_cannot_drain_shared_reserves_by_name_or_seat_order() {
    for (reserve, phase) in [(1, "upkeep"), (4, "effort")] {
        let mut g = game(3, reserve);
        g.open();
        let before = g.session.save();
        let state = g.session.sim.witness();
        let refusal = g
            .session
            .perform(g.tap(0, [Some(1), Some(-1)]))
            .unwrap_err();
        assert!(
            refusal.contains(&format!("competing {phase} reserves")),
            "{refusal}"
        );
        assert_eq!(g.session.sim.witness(), state);
        assert_eq!(g.session.save(), before);
    }
}

#[test]
fn only_paid_movement_beats_teach_and_replay_reads_the_credited_rule() {
    use cosmograph::directing::movement::{MovementRule, To};
    let mut g = recorded_game(3,100,false,false,true);
    g.open();
    let [actor, silent] = g.actors;
    let report = g.session.perform(g.tap(0,[Some(1),None])).unwrap();
    assert_eq!(report.movement[&actor].chosen,To::Cell([1,0,0]));
    assert!(!report.movement.contains_key(&silent));
    for n in 1..3 { g.session.perform(g.tap(n,[None,None])).unwrap(); }
    let Action::Pulse(mut pulse) = g.tap(3,[Some(1),None]) else { unreachable!() };
    pulse.inputs.get_mut(&g.seats[0]).unwrap().direction=None;
    let report=g.session.perform(Action::Pulse(pulse)).unwrap();
    assert_eq!(report.movement[&actor].chosen,To::Stay);
    let record=g.session.movement_record(actor).unwrap();
    assert_eq!(record.plays.len(),2);
    let rule=g.session.fit_movement(actor).unwrap().unwrap();
    let settings=Default::default();
    assert!(record.verify(&rule,&MovementRule::founded(&settings),&settings));
    assert!(g.session.fit_movement(actor).unwrap().is_none());
    let copy=Session::load(g.session.save(),Execution::Grouped).unwrap();
    assert_eq!(copy.sim.state_hash(),g.session.sim.state_hash());
    assert_eq!(copy.sim.movement_rule(actor),Some(rule));
}

#[test]
fn a_teachers_last_demonstration_is_recorded_before_succession() {
    let mut game = recorded_game(3, 100, false, false, true);
    game.open();
    let actor = game.actors[0];
    game.session.perform(game.tap(0, [Some(1), None])).unwrap();
    let session = &mut game.session;
    let plays = session.movement_record(actor).unwrap();
    assert_eq!(plays.plays.len(), 1);
    let before = session.entries.len();
    session.command(Command::Kill { entity: actor }).unwrap();
    assert_eq!(session.entries.len(), before + 2);
    let Command::Movement { member, record, .. } = &session.entries[before].command else {
        panic!("succession skipped a lesson");
    };
    assert_eq!(*member, Some(actor));
    assert_eq!(record.as_ref(), Some(&plays.digest()));
    assert!(session.movement_record(actor).unwrap().plays.is_empty());
    let restored = Session::load(session.save(), Execution::Grouped).unwrap();
    assert_eq!(restored.sim.state_hash(), session.sim.state_hash());
}
