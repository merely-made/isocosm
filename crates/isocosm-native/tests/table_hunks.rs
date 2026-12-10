// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The table's hunks (destructible volumes brief §9, §11.7): a table edit
//! that sets hunks moving settles them within the same admission, by the
//! host's step for a site a seat views; a step budget too small leaves
//! them moving, and the clock's next span steps them to rest. The control
//! is the same command issued bare, which leaves its rubble moving.

use cosmograph::{Command, Session, schema::Id};
use cosmograph_overlay::{EntityHandle, OrdinaryAccess, ParticipantHandle, Seat};
use isocosm_native::native::{
    EditInput, SeatAction, SeatInput, SharedRosterInput, TableEdit, hunks, submit_edit,
    submit_game_access,
};
use isometer_core::hunk::Rest;
use isometer_space::hunks::MatterTo;
use isometer_space::table::TableAct;
use isometer_space::{Atlas, Edit, Op, Shape};
use std::collections::BTreeSet;

#[path = "support/table.rs"]
mod table;

fn access(session: &Session, participant: ParticipantHandle, seat: Seat) -> OrdinaryAccess {
    OrdinaryAccess {
        participant,
        seat,
        subject: session.sim.plays(participant.0).map(EntityHandle),
    }
}

/// A seated table in a world `configure` changed: the session, its game
/// bytes, the GM's access, a body's site and the plane's top cell there.
fn seated(
    configure: impl FnOnce(&mut cosmograph::simulation::Genesis),
) -> (Session, Vec<u8>, OrdinaryAccess, Id, i64) {
    let t = table::configured_table(4, true, configure);
    let mut session = t.world.read(Session::clone).unwrap();
    let dm = access(&session, t.dm, Seat::Dm);
    let mut submit = |game: Vec<u8>, bytes: Vec<u8>| {
        submit_game_access(&mut session, game, &bytes, dm)
            .unwrap()
            .1
    };
    let game = submit(
        Vec::new(),
        serde_json::to_vec(&SeatInput::new(0, SeatAction::Configure)).unwrap(),
    );
    let roster = SharedRosterInput {
        version: 1,
        expected_roster_revision: 0,
        players: BTreeSet::from([t.player.0]),
    };
    let game = submit(game, serde_json::to_vec(&roster).unwrap());
    let site = session
        .sim
        .state()
        .population
        .get(t.bodies[0])
        .unwrap()
        .resident_site()
        .unwrap();
    let top = session
        .sim
        .atlas()
        .unwrap()
        .lift(site, 0, [0, 0])
        .unwrap()
        .surface[0];
    (session, game, dm, site, top)
}

/// A carve of a seeded box out of the plane's top, its matter heaped.
fn heap(seed: u64, top: i64) -> TableAct {
    let r = |domain: &str, n: u64| (cosmograph::draw(seed, domain, &[]) % n) as i64;
    let [x, z] = [8 + r("x", 40), 8 + r("z", 40)];
    let [w, d, h] = [2 + r("w", 4), 2 + r("d", 4), 1 + r("h", 3)];
    TableAct::Brush {
        edit: Edit {
            op: Op::Carve,
            shape: Shape::Box {
                min: [x, top - h, z],
                max: [x + w, top + 1, z + d],
            },
        },
        content: None,
        to: MatterTo::Heap,
    }
}

fn moving(session: &Session, site: Id) -> usize {
    let (hunks, _) = session.sim.site_hunks(site).unwrap();
    hunks.iter().filter(|(h, _)| h.rest == Rest::Moving).count()
}

#[test]
fn a_table_edit_settles_its_hunks_within_its_admission() {
    let (start, game, dm, site, top) = seated(|_| {});
    for seed in 50..53 {
        let act = heap(seed, top);
        // Control: the bare command leaves its rubble moving.
        let mut bare = start.clone();
        bare.command(Command::Table {
            site,
            act: act.clone(),
            by: cosmograph::schema::EditBy::Seat(dm.participant.0),
            seen: None,
        })
        .unwrap();
        assert!(
            moving(&bare, site) > 0,
            "seed {seed}: the carve heaped nothing"
        );
        let mut session = start.clone();
        let before = session.entries.len();
        let input = EditInput::new(site, TableEdit::Act(act), None);
        submit_edit(&mut session, game.clone(), dm, &input, false).unwrap();
        assert_eq!(moving(&session, site), 0, "seed {seed}");
        assert!(session.sim.moving_sites().unwrap().is_empty());
        let after: Vec<_> = session.entries[before..]
            .iter()
            .map(|e| &e.command)
            .collect();
        assert!(matches!(after[0], Command::Table { .. }), "seed {seed}");
        assert!(
            after[1..]
                .iter()
                .all(|c| matches!(c, Command::AdmitHunks { .. } | Command::SettleHunks { .. })),
            "seed {seed}"
        );
        assert_eq!(after.len(), 2, "seed {seed}: one boundary settles one site");
        // A replica replays the suffix and steps nothing.
        let mut replica = start.clone();
        for entry in &session.entries[before..] {
            replica.command(entry.command.clone()).unwrap();
        }
        assert_eq!(replica.sim.state(), session.sim.state(), "seed {seed}");
    }
}

#[test]
fn a_span_steps_what_the_step_budget_left_moving() {
    let (start, game, dm, site, top) = seated(|g| g.world.hunks.settle_steps = 1);
    for seed in 60..63 {
        let mut session = start.clone();
        let input = EditInput::new(site, TableEdit::Act(heap(seed, top)), None);
        submit_edit(&mut session, game.clone(), dm, &input, false).unwrap();
        assert!(
            moving(&session, site) > 0,
            "seed {seed}: one step settled the heap"
        );
        let tick = session.sim.state().tick;
        hunks::advance(&mut session, 4).unwrap();
        assert_eq!(session.sim.state().tick, tick + 4);
        assert_eq!(moving(&session, site), 0, "seed {seed}");
        // An input that edits nothing settles what still moves, too.
        let mut held = start.clone();
        submit_edit(&mut held, game.clone(), dm, &input, false).unwrap();
        let before = held.entries.len();
        hunks::settle(&mut held).unwrap();
        assert!(held.entries.len() > before, "seed {seed}");
    }
}
