// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Edit rights on seat grants (the hunks plan's H16), over seeded draws of
//! granted rights and table edits: a player's edit is refused on the host
//! exactly when no right it holds covers the edit, leaving the session as
//! it was; when one does, the outcome is the GM's for the same edit. The
//! oracle reads what each edit needs from the edit itself, apart from the
//! crate's own needs.

use cosmograph::{
    Session,
    schema::{Id, Key},
};
use cosmograph_overlay::{EntityHandle, OrdinaryAccess, ParticipantHandle, Seat};
use isocosm_native::native::{
    EditInput, EditRight, GameBindings, Ops, Scope, SeatAction, SeatInput, SharedRosterInput,
    TableEdit, submit_edit, submit_game_access,
};
use isometer_core::hunk::{CubeRotation, HunkContent, HunkId};
use isometer_space::hunks::MatterTo;
use isometer_space::table::{Receipt, TableAct};
use isometer_space::{Atlas, Edit, Op, Shape};
use std::collections::BTreeSet;

#[path = "support/table.rs"]
mod table;

const REFUSED: &str = "no edit right on this seat's grant covers the act";

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    cosmograph::draw(seed, domain, values) % n
}

fn access(session: &Session, participant: ParticipantHandle, seat: Seat) -> OrdinaryAccess {
    OrdinaryAccess {
        participant,
        seat,
        subject: session.sim.plays(participant.0).map(EntityHandle),
    }
}

/// A table input in its wire form, admitted through the shared host path.
fn submit<T: serde::Serialize>(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    value: &T,
) -> Vec<u8> {
    submit_game_access(session, game, &serde_json::to_vec(value).unwrap(), access)
        .unwrap()
        .1
}

fn revision(game: &[u8]) -> u64 {
    GameBindings::decode(game)
        .unwrap()
        .seats()
        .unwrap()
        .revision
}

/// A table whose DM window keeps the GM grant and whose player is bound,
/// with one prefab hunk the GM spawned, and that spawn's log entry.
struct Base {
    session: Session,
    game: Vec<u8>,
    dm: OrdinaryAccess,
    player: OrdinaryAccess,
    site: Id,
    other: Id,
    top: i64,
    materials: [u8; 2],
    keys: [Key; 2],
    hunk: HunkId,
    content: HunkContent,
    spawned: Key,
}

fn base() -> Base {
    let t = table::table_with_native_geometry();
    let mut session = t.world.read(Session::clone).unwrap();
    let dm = access(&session, t.dm, Seat::Dm);
    let player = access(&session, t.player, Seat::Player);
    let game = submit(
        &mut session,
        Vec::new(),
        dm,
        &SeatInput::new(0, SeatAction::Configure),
    );
    let roster = SharedRosterInput {
        version: 1,
        expected_roster_revision: 0,
        players: BTreeSet::from([t.player.0]),
    };
    let game = submit(&mut session, game, dm, &roster);
    let sim = &session.sim;
    let site = sim
        .state()
        .population
        .get(t.bodies[0])
        .unwrap()
        .resident_site()
        .unwrap();
    let other = sim
        .state()
        .sites
        .keys()
        .copied()
        .find(|s| *s != site)
        .unwrap();
    let a = sim.atlas().unwrap();
    let top = a.lift(site, 0, [0, 0]).unwrap().surface[0];
    let m = a.materials().unwrap();
    let materials = [m.rock, m.soil];
    let key = |i: u8| sim.genesis().world.materials[usize::from(i)].key.clone();
    let keys = materials.map(key);
    let content = HunkContent::from_fn([2, 2, 2], |v| materials[usize::from(v[0] == v[2])]);
    let spawn = TableAct::Spawn {
        content: content.clone(),
        rotation: CubeRotation::IDENTITY,
        at: [20, top + 4, 20],
    };
    let (outcome, game) = submit_edit(
        &mut session,
        game,
        dm,
        &EditInput::new(site, TableEdit::Act(spawn), None),
        false,
    )
    .unwrap();
    let receipt: Receipt = serde_json::from_str(&outcome).unwrap();
    let hunk = *receipt.hunks[&site].keys().next().unwrap();
    let spawned = session.entries.last().unwrap().id.clone();
    Base {
        session,
        game,
        dm,
        player,
        site,
        other,
        top,
        materials,
        keys,
        hunk,
        content,
        spawned,
    }
}

/// What an edit needs, read from the edit: its ops, the materials it
/// fills or stamps with, and the hunks it acts on.
#[derive(Default)]
struct Need {
    arrange: bool,
    spawn: bool,
    remove: bool,
    carve: bool,
    fill: bool,
    materials: BTreeSet<Key>,
    hunks: BTreeSet<(Id, HunkId)>,
}

fn keys_of(b: &Base, content: &HunkContent) -> BTreeSet<Key> {
    content
        .solid()
        .map(|(_, m)| b.keys[usize::from(m != b.materials[0])].clone())
        .collect()
}

/// The `i`th drawn edit on the base, with what it needs.
fn drawn(seed: u64, i: u64, b: &Base) -> (TableEdit, Need) {
    let (x, z) = (
        8 + r(seed, "x", &[i], 40) as i64,
        8 + r(seed, "z", &[i], 40) as i64,
    );
    let y = b.top;
    let pick = r(seed, "material", &[i], 2) as usize;
    let mine = BTreeSet::from([(b.site, b.hunk)]);
    match r(seed, "kind", &[i], 9) {
        0 => {
            let edit = Edit {
                op: Op::Carve,
                shape: Shape::Sphere {
                    centre: [x, y, z],
                    radius: 2,
                },
            };
            let act = TableAct::Brush {
                edit,
                content: None,
                to: MatterTo::Carver,
            };
            (
                TableEdit::Act(act),
                Need {
                    carve: true,
                    ..Need::default()
                },
            )
        },
        1 => {
            let edit = Edit {
                op: Op::Fill(b.materials[pick]),
                shape: Shape::Box {
                    min: [x, y + 1, z],
                    max: [x + 2, y + 2, z + 2],
                },
            };
            let act = TableAct::Brush {
                edit,
                content: None,
                to: MatterTo::Carver,
            };
            let materials = BTreeSet::from([b.keys[pick].clone()]);
            (
                TableEdit::Act(act),
                Need {
                    fill: true,
                    materials,
                    ..Need::default()
                },
            )
        },
        2 => {
            let act = TableAct::Lift {
                shape: Shape::Box {
                    min: [x, y - 1, z],
                    max: [x + 2, y + 1, z + 2],
                },
            };
            (
                TableEdit::Act(act),
                Need {
                    carve: true,
                    ..Need::default()
                },
            )
        },
        3 => {
            let content = HunkContent::from_fn([1, 1 + r(seed, "tall", &[i], 2) as u32, 1], |_| {
                b.materials[pick]
            });
            let materials = keys_of(b, &content);
            let act = TableAct::Spawn {
                content,
                rotation: CubeRotation::IDENTITY,
                at: [x, y + 4, z],
            };
            (
                TableEdit::Act(act),
                Need {
                    spawn: true,
                    materials,
                    ..Need::default()
                },
            )
        },
        4 => {
            let rotation = CubeRotation::all()
                .nth(r(seed, "turn", &[i], 24) as usize)
                .unwrap();
            let act = TableAct::Arrange {
                hunk: b.hunk,
                rotation,
                at: [x, y + 4, z],
            };
            (
                TableEdit::Act(act),
                Need {
                    arrange: true,
                    hunks: mine,
                    ..Need::default()
                },
            )
        },
        5 => (
            TableEdit::Act(TableAct::Remove { hunk: b.hunk }),
            Need {
                remove: true,
                hunks: mine,
                ..Need::default()
            },
        ),
        6 => {
            let materials = keys_of(b, &b.content);
            (
                TableEdit::Act(TableAct::Weld { hunk: b.hunk }),
                Need {
                    fill: true,
                    materials,
                    hunks: mine,
                    ..Need::default()
                },
            )
        },
        7 => {
            let pour = TableEdit::Pour {
                material: b.keys[pick].clone(),
                at: [x, y + 1, z],
                units: 8,
            };
            (
                pour,
                Need {
                    fill: true,
                    materials: BTreeSet::from([b.keys[pick].clone()]),
                    ..Need::default()
                },
            )
        },
        // Undoing the GM's spawn takes the spawned hunk away.
        _ => (
            TableEdit::Undo {
                entry: b.spawned.clone(),
            },
            Need {
                remove: true,
                hunks: mine,
                ..Need::default()
            },
        ),
    }
}

/// The `j`th drawn right of a seed's grant.
fn right(seed: u64, j: u64, b: &Base, tick: u64) -> EditRight {
    let bit = |k: u64| r(seed, "op", &[j, k], 3) != 0;
    let materials = match r(seed, "materials", &[j], 3) {
        0 => None,
        1 => Some(BTreeSet::from([b.keys[0].clone()])),
        _ => Some(BTreeSet::from([b.keys[1].clone()])),
    };
    let ops = Ops {
        arrange: bit(0),
        spawn: bit(1),
        remove: bit(2),
        carve: bit(3),
        fill: bit(4),
        materials,
    };
    let scope = match r(seed, "scope", &[j], 5) {
        0 => Scope::Everywhere,
        1 => Scope::Site(b.site),
        2 => Scope::Site(b.other),
        3 => Scope::Hunks(BTreeSet::from([(b.site, b.hunk)])),
        _ => Scope::Hunks(BTreeSet::from([(b.other, b.hunk)])),
    };
    let until = match r(seed, "until", &[j], 3) {
        0 => None,
        1 => Some(tick + 10),
        _ => tick.checked_sub(1),
    };
    EditRight { scope, ops, until }
}

/// Whether `right` covers `need` at `tick` on the base's site. The player
/// owns nothing, so the world's player hand covers none of the drawn edits.
fn covers(right: &EditRight, need: &Need, b: &Base, tick: u64) -> bool {
    let o = &right.ops;
    let ops = (o.arrange || !need.arrange)
        && (o.spawn || !need.spawn)
        && (o.remove || !need.remove)
        && (o.carve || !need.carve)
        && (o.fill || !need.fill)
        && o.materials
            .as_ref()
            .is_none_or(|m| need.materials.is_subset(m));
    let scope = match &right.scope {
        Scope::Everywhere => true,
        Scope::Site(s) => *s == b.site,
        Scope::Hunks(set) => !need.hunks.is_empty() && need.hunks.is_subset(set),
        Scope::Places(_) | Scope::Owned => false,
    };
    right.until.is_none_or(|u| u >= tick) && ops && scope
}

#[test]
fn a_players_edit_is_refused_exactly_when_no_granted_right_covers_it() {
    let b = base();
    let tick = b.session.sim.state().tick;
    let (mut covered, mut refused, mut admitted) = (0, 0, 0);
    for seed in 0..24 {
        let mut session = b.session.clone();
        let mut game = b.game.clone();
        let rights: Vec<EditRight> = (0..r(seed, "rights", &[], 4))
            .map(|j| right(seed, j, &b, tick))
            .collect();
        for right in &rights {
            let grant = SeatInput::new(
                revision(&game),
                SeatAction::GrantEdit {
                    to: b.player.participant.0,
                    right: right.clone(),
                },
            );
            game = submit(&mut session, game, b.dm, &grant);
        }
        for i in 0..12 {
            let (edit, need) = drawn(seed, i, &b);
            let initiative = r(seed, "initiative", &[i], 2) == 0;
            let input = EditInput::new(b.site, edit, None);
            let expected = rights.iter().any(|right| covers(right, &need, &b, tick));
            let mut by_gm = session.clone();
            let gm = submit_edit(&mut by_gm, game.clone(), b.dm, &input, initiative);
            let mut by_player = session.clone();
            let player = submit_edit(&mut by_player, game.clone(), b.player, &input, initiative);
            if expected {
                covered += 1;
                assert_eq!(
                    player, gm,
                    "seed {seed} edit {i}: a covered edit has the GM's outcome"
                );
                admitted += usize::from(player.is_ok());
            } else {
                refused += 1;
                assert_eq!(
                    player,
                    Err(REFUSED.into()),
                    "seed {seed} edit {i}: {:?} under {rights:?}",
                    input.edit
                );
                assert_eq!(
                    by_player.entries.len(),
                    session.entries.len(),
                    "seed {seed} edit {i}: refused, unchanged"
                );
            }
        }
    }
    assert!(
        covered >= 40 && refused >= 40 && admitted >= 20,
        "{covered} covered ({admitted} admitted), {refused} refused"
    );
}

#[test]
fn granted_rights_need_the_gm_window_and_a_bound_player() {
    let b = base();
    let mut session = b.session.clone();
    let right = EditRight {
        scope: Scope::Everywhere,
        ops: Ops::all(),
        until: None,
    };
    let grant = |to: Id| {
        SeatInput::new(
            revision(&b.game),
            SeatAction::GrantEdit {
                to,
                right: right.clone(),
            },
        )
    };
    let bytes = |input: &SeatInput| serde_json::to_vec(input).unwrap();
    let as_player = submit_game_access(
        &mut session,
        b.game.clone(),
        &bytes(&grant(b.player.participant.0)),
        b.player,
    );
    assert_eq!(
        as_player.unwrap_err(),
        "only a GM window grants edit rights"
    );
    let to_gm = submit_game_access(
        &mut session,
        b.game.clone(),
        &bytes(&grant(b.dm.participant.0)),
        b.dm,
    );
    assert_eq!(
        to_gm.unwrap_err(),
        "edit rights go to a bound player without the GM grant"
    );
    // Granted every right, the player's carve is admitted; taken back, refused.
    let carve = TableAct::Brush {
        edit: Edit {
            op: Op::Carve,
            shape: Shape::Sphere {
                centre: [30, b.top, 30],
                radius: 2,
            },
        },
        content: None,
        to: MatterTo::Carver,
    };
    let input = EditInput::new(b.site, TableEdit::Act(carve), None);
    let game = submit(
        &mut session,
        b.game.clone(),
        b.dm,
        &grant(b.player.participant.0),
    );
    assert!(submit_edit(&mut session.clone(), game.clone(), b.player, &input, true).is_ok());
    let revoke = SeatInput::new(
        revision(&game),
        SeatAction::RevokeEdits {
            from: b.player.participant.0,
        },
    );
    let game = submit(&mut session, game, b.dm, &revoke);
    assert_eq!(
        submit_edit(&mut session, game, b.player, &input, true),
        Err(REFUSED.into())
    );
}
