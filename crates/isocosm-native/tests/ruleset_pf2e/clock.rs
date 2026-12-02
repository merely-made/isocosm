// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{DWARF_FIGHTER, click, founded, state, table};
use chirograph::{IntentInvocation, IntentResult, ProjectionSnapshot};
use cosmograph::{Execution, Session};
use cosmograph_host::world::{CommitGate, World};
use cosmograph_overlay::{
    Intent, ParticipantHandle, Seat, Tick,
    vtt::{TimeIntent, VttIntent, VttIntentEnvelope},
};
use graphshell_endpoint::{IntentSink, ProjectionCatalog, ProjectionSource};
use isocosm_native::{
    AUTHORING, SHEETS, TABLE, VttEndpoint,
    native::GameBindings,
    ruleset::{SECTION, State, elapsed_clock},
};
use isonetry::family::{FamilyHost, FamilyReplica, SessionId};
use std::{cell::Cell, collections::BTreeMap, rc::Rc};

fn solo(unit: u64) -> (World, ParticipantHandle, u64, String) {
    let table::Table {
        world, dm, bodies, ..
    } = table::configured_table(1, false, |genesis| {
        genesis.rules.tick_microseconds = Some(unit)
    });
    founded(&world, "pf2e-srd");
    let body = bodies[0];
    let site = world
        .read(|session| {
            session
                .sim
                .state()
                .population
                .get(body)
                .unwrap()
                .resident_site()
                .unwrap()
        })
        .unwrap();
    let sheet = format!("sheet:{body}");
    let mut gm = VttEndpoint::open(&world, dm, Seat::Dm).unwrap();
    assert_eq!(
        click(&mut gm, &sheet, "vtt.sheet-create"),
        IntentResult::Accepted
    );
    for choice in DWARF_FIGHTER {
        assert_eq!(
            click(&mut gm, &sheet, &format!("vtt.draft-{choice}")),
            IntentResult::Accepted
        );
    }
    assert_eq!(
        click(&mut gm, &sheet, "vtt.draft-finish"),
        IntentResult::Accepted
    );
    (world, dm, site, sheet)
}

fn projection(endpoint: &mut VttEndpoint, session: &str) -> ProjectionSnapshot {
    let request = endpoint
        .describe()
        .projections
        .into_iter()
        .find(|offer| offer.request.session.0 == session)
        .unwrap()
        .request;
    endpoint.snapshot(request).unwrap()
}

fn request(snapshot: &ProjectionSnapshot, card: &str, intent: &str) -> IntentInvocation {
    let target = snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .find(|(_, item)| {
            snapshot.scene.tables.sources[item.source.0 as usize]
                .as_ref()
                .unwrap()
                .id
                == card
        })
        .unwrap_or_else(|| panic!("missing card {card}"))
        .0;
    IntentInvocation {
        session: snapshot.session.clone(),
        target,
        observed_epoch: snapshot.scene.epoch,
        observed_revision: snapshot.scene.revision,
        intent: intent.into(),
        payload: vec![],
    }
}

fn table_request(endpoint: &mut VttEndpoint, card: &str, intent: &str) -> IntentInvocation {
    request(&projection(endpoint, TABLE), card, intent)
}

fn start(gm: &mut VttEndpoint, site: u64) {
    for (card, intent) in [
        (
            format!("pf2e-encounter-site:{site}"),
            "vtt.pf2e-start-encounter",
        ),
        (
            format!("pf2e-encounter-roster:{site}"),
            "vtt.pf2e-confirm-encounter",
        ),
    ] {
        let invoke = table_request(gm, &card, intent);
        assert_eq!(gm.invoke(invoke).unwrap(), IntentResult::Accepted);
    }
}

fn read_clock(world: &World) -> (u64, u64, Option<u32>) {
    world
        .read_sections(|session, sections| {
            let state = State::read(sections).unwrap().unwrap();
            let clock = elapsed_clock(session, Some(&state)).unwrap();
            (
                clock.tick,
                clock.remainder_microseconds,
                state.encounter.map(|e| e.round),
            )
        })
        .unwrap()
}

#[test]
fn pending_downtime_and_stale_solo_turns_cannot_advance_the_clock() {
    let (world, dm, site, sheet) = solo(60_000_000);
    let mut host = FamilyHost::new(SessionId(*b"pf2e-clock-tests"), world).unwrap();
    let checkpoint = host.checkpoint().unwrap();
    host.drain_records();
    let mut gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let mut other = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let empty = table_request(&mut gm, "roster", "vtt.roster-empty");
    assert_eq!(gm.invoke(empty).unwrap(), IntentResult::Accepted);
    let propose = table_request(&mut gm, "time", "vtt.propose-1");
    assert_eq!(gm.invoke(propose).unwrap(), IntentResult::Accepted);
    let pending = host
        .read(|_, sections| {
            GameBindings::decode(&sections["vtt"])
                .unwrap()
                .downtime()
                .values()
                .next()
                .unwrap()
                .witness
                .event
        })
        .unwrap();
    let proposal = format!("proposal:{}", pending.0);
    let pending_advance = table_request(&mut other, &proposal, "vtt.advance");
    assert!(
        projection(&mut other, TABLE)
            .presentation
            .offers_for(pending_advance.target)
            .unwrap()
            .iter()
            .any(|offer| offer
                .semantics
                .actions
                .iter()
                .any(|action| action.intent.0 == "vtt.advance"))
    );

    start(&mut gm, site);
    let initial = host.world().save().unwrap();
    let sequence = host.sequence();
    let tick = host.world().cut().unwrap().tick;
    assert!(matches!(
        other.invoke(pending_advance).unwrap(),
        IntentResult::Stale { .. }
    ));
    for (card, intent) in [
        ("time", "vtt.propose-1"),
        (proposal.as_str(), "vtt.advance"),
    ] {
        let hidden = table_request(&mut gm, card, intent);
        assert!(
            matches!(gm.invoke(hidden).unwrap(), IntentResult::Rejected { ref reason }
            if reason.contains("not disclosed"))
        );
    }
    let authoring = projection(&mut gm, AUTHORING);
    for intent in [
        TimeIntent::Downtime { ticks: 1 },
        TimeIntent::Advance { downtime: pending },
    ] {
        let mut direct = request(&authoring, "authoring", "vtt.apply");
        direct.payload = chirograph::wire::encode(&VttIntentEnvelope {
            participant: dm,
            tick: Tick(tick),
            intent: Intent::Game(VttIntent::Time(intent)),
        })
        .unwrap();
        assert!(
            matches!(gm.invoke(direct).unwrap(), IntentResult::Rejected { ref reason }
            if reason.contains("encounter rounds own the clock")),
            "raw input must reach native admission"
        );
    }
    assert_eq!(host.world().save().unwrap(), initial);
    assert_eq!(host.sequence(), sequence);

    let turn = "vtt.pf2e-end-turn";
    let before = host.world().cut().unwrap();
    let here = request(&projection(&mut gm, SHEETS), &sheet, turn);
    let there = request(&projection(&mut other, SHEETS), &sheet, turn);
    assert_eq!(gm.invoke(here.clone()).unwrap(), IntentResult::Accepted);
    assert_eq!(
        host.world().cut().unwrap(),
        before,
        "a sub-tick round changes only the edition section"
    );
    assert_eq!(read_clock(host.world()), (tick, 6_000_000, Some(2)));
    let once = host.world().save().unwrap();
    let once_sequence = host.sequence();
    for (endpoint, mut repeat) in [(&mut gm, here), (&mut other, there)] {
        let IntentResult::Stale {
            current_revision, ..
        } = endpoint.invoke(repeat.clone()).unwrap()
        else {
            panic!("the old End turn disclosure was spent")
        };
        repeat.observed_revision = current_revision;
        assert!(
            matches!(endpoint.invoke(repeat).unwrap(), IntentResult::Stale { .. }),
            "the new revision alone cannot dispatch an older action disclosure"
        );
    }
    assert_eq!(host.world().save().unwrap(), once);
    assert_eq!(host.sequence(), once_sequence);
    let mut replica = FamilyReplica::install(checkpoint, &[], Execution::Individuals).unwrap();
    for record in host.drain_records() {
        replica.apply(record).unwrap();
    }
    assert_eq!(replica.snapshot().unwrap().save, once);
}

struct RejectRound(Cell<bool>);

impl CommitGate for RejectRound {
    fn before_publish(
        &self,
        before: &Session,
        _: &BTreeMap<String, Vec<u8>>,
        _: u64,
        candidate: &Session,
        candidate_sections: &BTreeMap<String, Vec<u8>>,
        _: u64,
    ) -> Result<(), String> {
        assert_eq!(candidate.sim.state().tick, before.sim.state().tick + 1);
        let state = State::read(candidate_sections)?.unwrap();
        assert_eq!(state.elapsed_remainder_microseconds, 2_000_000);
        assert_eq!(state.encounter.unwrap().round, 4);
        if self.0.get() {
            return Err("test refused round publication".into());
        }
        Ok(())
    }
}

#[test]
fn legacy_encounter_resumes_and_a_failed_round_rolls_back_both_parts_of_time() {
    let (world, dm, site, sheet) = solo(4_000_000);
    let mut gm = VttEndpoint::open(&world, dm, Seat::Dm).unwrap();
    start(&mut gm, site);
    drop(gm);
    let mut legacy = world.save().unwrap();
    let mut section: serde_json::Value = serde_json::from_slice(&legacy.sections[SECTION]).unwrap();
    assert!(section.get("elapsed_remainder_microseconds").is_none());
    section["encounter"]["round"] = 3.into();
    section["log"].as_array_mut().unwrap().last_mut().unwrap()["action"] = "StartEncounter".into();
    legacy
        .sections
        .insert(SECTION.into(), serde_json::to_vec(&section).unwrap());

    let resumed = World::resume(legacy, Execution::Individuals).unwrap();
    let mut gm = VttEndpoint::open(&resumed, dm, Seat::Dm).unwrap();
    let before = resumed.save().unwrap();
    let (tick, _, _) = read_clock(&resumed);
    assert_eq!(
        read_clock(&resumed),
        (tick, 0, Some(3)),
        "legacy rounds do not create retroactive elapsed time"
    );
    let gate = Rc::new(RejectRound(Cell::new(true)));
    resumed.install_commit_gate(gate.clone()).unwrap();
    let end = request(&projection(&mut gm, SHEETS), &sheet, "vtt.pf2e-end-turn");
    assert_eq!(
        gm.invoke(end.clone()).unwrap(),
        IntentResult::Rejected {
            reason: "test refused round publication".into()
        }
    );
    assert_eq!(resumed.save().unwrap(), before);
    assert_eq!(read_clock(&resumed), (tick, 0, Some(3)));

    gate.0.set(false);
    assert_eq!(gm.invoke(end).unwrap(), IntentResult::Accepted);
    assert_eq!(read_clock(&resumed), (tick + 1, 2_000_000, Some(4)));
    drop(gm);
    let reopened = World::resume(resumed.save().unwrap(), Execution::Individuals).unwrap();
    assert_eq!(read_clock(&reopened), (tick + 1, 2_000_000, Some(4)));
    let mut gm = VttEndpoint::open(&reopened, dm, Seat::Dm).unwrap();
    assert_eq!(
        click(&mut gm, "pf2e-table", "vtt.pf2e-end-encounter"),
        IntentResult::Accepted
    );
    assert_eq!(read_clock(&reopened), (tick + 1, 2_000_000, None));
}
