// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Cases 1058, 1262, 1292, 1301, 1340. The gate here gives all members
//! the same seeded policy so that a movement can only be due to practice.

use super::{mechanics::critter, *};
use crate::{directing::policy::LineagePolicy, lineage::drift, schema::Learned};
use std::collections::BTreeMap;

const ACT: &str = "ecology:upkeep-1";

fn world(absorb: [u32; 2], mode: Execution) -> (Session, Key) {
    let learning = Learning {
        absorb, step: 3, youth: [1, 1], bound: 12, span: 100,
        ..Learning::default()
    };
    let (_, s) = fed_seed(|seed| build(seed, Setup { mode, ..Setup::new(Some(learning), 20) }, |g| {
        g.rules.directing.as_mut().unwrap().drift = true;
    }));
    let lineage = s.sim.state().population.get(critter(&s)).unwrap().lineage.clone();
    (s, lineage)
}

fn practice(s: &mut Session, line: &str) {
    let rows: Vec<_> = s.sim.state().population.groups.iter()
        .filter(|(_, g)| g.entity.alive && g.entity.lineage == line)
        .map(|(&id, g)| (id, g.count)).collect();
    assert!(!rows.is_empty());
    for (id, n) in rows {
        s.sim.learn_step(id, &[HUNGER as usize], n, true);
        s.sim.learn_from(id, n, ACT, true, true);
    }
}

fn policy(s: &Session, line: &str) -> LineagePolicy {
    s.sim.state().lineages[line].policy.clone().unwrap()
}

fn proposal(s: &Session, line: &str) -> LineagePolicy {
    drift::policy(&s.sim, line, 0).expect("fresh practice")
}

fn commit(s: &mut Session, line: &str) {
    let policy = proposal(s, line);
    s.command(Command::Policy { lineage: line.into(), policy }).unwrap();
}

#[test]
fn old_encodings_and_the_off_world_keep_individual_learning_and_birth_only() {
    let (mut s, line) = world([0, 1], Execution::Individuals);
    practice(&mut s, &line);
    let member = s.sim.state().population.get(critter(&s)).unwrap().learned.as_ref().unwrap();
    let child = Learning::default().handed(member, 0).unwrap();
    assert_eq!(child.weights[&HUNGER], 1);
    assert_eq!(child.acts[ACT], 1);
    assert!(!member.has_fresh() && !child.has_fresh());
    assert!(drift::policy(&s.sim, &line, 0).is_none());
    assert!(!serde_json::to_string(member).unwrap().contains("fresh"));
    let json = serde_json::to_string(&Learning::default()).unwrap();
    assert!(!json.contains("absorb"));
    assert_eq!(serde_json::from_str::<Learning>(&json).unwrap().absorb, [0, 1]);
    let json = serde_json::to_string(&policy(&s, &line)).unwrap();
    assert!(!json.contains("residue") && !json.contains("absorption") && !json.contains("acts"));
    assert_eq!(serde_json::from_str::<LineagePolicy>(&json).unwrap(), policy(&s, &line));
}

#[test]
fn personal_history_stays_and_practice_earns_once_including_fractional_credit() {
    for mode in [Execution::Individuals, Execution::Grouped] {
        let (mut s, line) = world([1, 12], mode);
        let id = critter(&s);
        let initial = policy(&s, &line);
        let drive = initial.drives[HUNGER as usize];
        for round in 1..=4 {
            practice(&mut s, &line);
            commit(&mut s, &line);
            let held = policy(&s, &line);
            let whole = i16::from(round >= 3);
            assert_eq!(held.drives[HUNGER as usize], drive + whole);
            assert_eq!(held.acts.get(ACT).copied().unwrap_or(0), whole);
            assert_eq!(held.absorption.as_ref().unwrap().count, round);
            let k = s.sim.state().population.get(id).unwrap().learned.as_ref().unwrap();
            assert_eq!(k.weights[&HUNGER], 3 * round as i32);
            assert_eq!(k.acts[ACT], 3 * round as i32);
            assert!(!k.has_fresh());
            assert!(drift::policy(&s.sim, &line, 0).is_none());
        }
        let held = policy(&s, &line);
        assert_eq!(held.residue, Default::default());
        let before = s.sim.act_bonuses(id)[ACT];
        s.sim.state.tick = 100;
        assert!(s.sim.act_bonuses(id)[ACT] < before);
        assert!(drift::policy(&s.sim, &line, 0).is_none(), "fading is not practice");
        s.sim.state.tick = 10_000;
        assert!(s.sim.act_bonuses(id)[ACT] > 0, "the baseline outlives the personal bonus");
        assert!(drift::policy(&s.sim, &line, 0).is_none());
    }
}

#[test]
fn stale_forged_and_legacy_commands_cannot_consume_or_reset_credit() {
    let (mut s, line) = world([1, 3], Execution::Individuals);
    let cmd = |policy| Command::Policy { lineage: line.clone(), policy };
    let initial = policy(&s, &line);
    practice(&mut s, &line);
    let stale = proposal(&s, &line);
    practice(&mut s, &line);
    let valid = proposal(&s, &line);
    let mut forged = valid.clone();
    forged.drives[HUNGER as usize] += 1;
    let mut bad_source = valid.clone();
    bad_source.absorption.as_mut().unwrap().evidence.clear();
    for bad in [stale, forged, bad_source] {
        let before = s.sim.state_hash();
        assert!(s.command(cmd(bad)).is_err());
        assert_eq!(before, s.sim.state_hash());
        assert_eq!(valid, proposal(&s, &line));
    }
    s.command(cmd(valid.clone())).unwrap();
    assert!(s.command(cmd(initial)).is_err());
    assert_eq!(policy(&s, &line), valid);
    assert!(drift::policy(&s.sim, &line, 0).is_none());
}

#[test]
fn inherited_signed_habits_are_not_new_learning_and_fade_cannot_create_credit() {
    let l = Learning { absorb: [1, 3], span: 1, ..Default::default() };
    let mut k = Learned { weights: BTreeMap::from([(0, -12)]), ..Default::default() };
    l.practice(&mut k.weights, &mut k.fresh_weights, 0, 3);
    assert_eq!(k.fresh_weights[&0], 3);
    let child = l.handed(&k, 0).unwrap();
    assert_eq!(child.weights[&0], -3);
    assert!(!child.has_fresh());
    assert!(!l.faded(&child, 1).has_fresh());
    l.practice(&mut k.weights, &mut k.fresh_weights, 0, -3);
    assert!(!k.has_fresh());
    l.practice(&mut k.weights, &mut k.fresh_weights, 0, 12);
    assert!(k.weights.is_empty() && !k.is_empty());
    assert!(l.faded(&k, 100).is_empty());
}

#[test]
fn a_pending_act_is_charged_once_at_expiry_and_a_full_weight_earns_nothing() {
    let (mut s, line) = world([1, 1], Execution::Individuals);
    let id = critter(&s);
    s.sim.learn_from(id, 1, ACT, false, false);
    s.sim.state.tick = 12;
    assert!(drift::policy(&s.sim, &line, 0).is_none());
    s.sim.state.tick = 13;
    commit(&mut s, &line);
    let held = s.sim.state().population.get(id).unwrap().learned.as_ref().unwrap();
    assert_eq!(held.acts[ACT], -3);
    assert!(held.pending.is_none() && !held.has_fresh());
    assert!(drift::policy(&s.sim, &line, 0).is_none());
    for _ in 0..5 { s.sim.learn_from(id, 1, ACT, true, true); }
    commit(&mut s, &line);
    s.sim.learn_from(id, 1, ACT, true, true);
    assert!(drift::policy(&s.sim, &line, 0).is_none(), "a saturated act is unchanged");
}

#[test]
fn logged_absorption_replays_and_only_subsequent_practice_earns_more() {
    for mode in [Execution::Individuals, Execution::Grouped] {
        let (mut s, line) = world([1, 3], mode);
        s.advance(6).unwrap();
        let mut reloaded = Session::load(s.save(), mode).unwrap();
        assert_eq!(proposal(&s, &line), proposal(&reloaded, &line));
        commit(&mut s, &line);
        commit(&mut reloaded, &line);
        let mut replay = Session::load_json(&serde_json::to_vec(&s.save()).unwrap(), mode).unwrap();
        assert_eq!(s.sim.state_hash(), replay.sim.state_hash());
        assert_eq!(s.sim.state_hash(), reloaded.sim.state_hash());
        assert!(drift::policy(&replay.sim, &line, 0).is_none());
        s.advance(6).unwrap();
        replay.advance(6).unwrap();
        assert_eq!(proposal(&s, &line), proposal(&replay, &line));
        commit(&mut replay, &line);
        assert_eq!(policy(&replay, &line).absorption.unwrap().count, 2);
        let restored = Session::load(replay.save(), mode).unwrap();
        assert_eq!(replay.sim.state_hash(), restored.sim.state_hash());
    }
}
