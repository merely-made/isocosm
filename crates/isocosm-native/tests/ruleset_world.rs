// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Edition world effects at the table (destructible volumes brief §11.2 to
//! §11.4): a GM seat's ruled use of a world record aims it on the user's
//! site and lands it as native commands, for every record a bundled pack
//! classifies as editing matter.

#![cfg(feature = "endpoint")]

use cosmograph::{
    Command, Session,
    hunks::{SectionGrid, SectionKey},
    rules::AccountKind,
    schema::{
        EditBy, Id, Material,
        fields::{Channel, Class, Flow, Grain, HEAT, Meaning},
    },
};
use cosmograph_overlay::{EntityHandle, OrdinaryAccess, ParticipantHandle, Seat};
use isocosm_native::native::{SeatAction, SeatInput, submit_game_access};
use isocosm_native::ruleset::{self, Action, PackSet, world::UseAim};
use isocosm_system::world_effects::WorldRecords;
use isometer_space::hunks::MatterTo;
use isometer_space::{Edit, Op, Shape};
use std::collections::BTreeMap;

#[path = "support/table.rs"]
mod table;
#[path = "support/admitted.rs"]
mod admitted;
#[path = "native_founding/fixture.rs"]
#[allow(dead_code)]
mod content_fixture;
#[path = "ruleset_world/board.rs"]
mod board;

fn access(session: &Session, participant: ParticipantHandle, seat: Seat) -> OrdinaryAccess {
    OrdinaryAccess {
        participant,
        seat,
        subject: session.sim.plays(participant.0).map(EntityHandle),
    }
}

/// A seated, calibrated table: `at` is the cell `body` stands in.
struct Base {
    session: Session,
    sections: BTreeMap<String, Vec<u8>>,
    dm: OrdinaryAccess,
    player: OrdinaryAccess,
    body: Id,
    at: [i64; 3],
}

/// A seated table under `edition`, in a world `configure` changed.
fn base(
    edition: &str,
    cells: u32,
    configure: impl FnOnce(&mut cosmograph::simulation::Genesis),
) -> Base {
    let t = table::configured_table(4, true, configure);
    let mut session = t.world.read(Session::clone).unwrap();
    let dm = access(&session, t.dm, Seat::Dm);
    let player = access(&session, t.player, Seat::Player);
    let seats = serde_json::to_vec(&SeatInput::new(0, SeatAction::Configure)).unwrap();
    let game = submit_game_access(&mut session, Vec::new(), &seats, dm)
        .unwrap()
        .1;
    let mut sections = BTreeMap::from([(isocosm_native::MODE.to_owned(), game)]);
    let campaign =
        serde_json::json!({ "content": { "edition": PackSet::bundled(edition).unwrap() } });
    sections.insert(
        "isocosm-native:campaign".into(),
        serde_json::to_vec(&campaign).unwrap(),
    );
    let body = t.bodies[0];
    // The body's pose is its root pivot: stand the aims on the ground under it.
    let mut at = session.sim.state().spatial_poses[&body].pose.at;
    let site = session
        .sim
        .state()
        .population
        .get(body)
        .unwrap()
        .resident_site()
        .unwrap();
    while solid(
        &session,
        site,
        [at[0], at[1] - 1, at[2]],
        [at[0] + 1, at[1], at[2] + 1],
    ) == 0
    {
        at[1] -= 1;
    }
    let scale =
        chirograph::wire::encode(&serde_json::json!({ "cells_per_square": cells })).unwrap();
    ruleset::apply(&mut session, &mut sections, dm, &Action::Calibrate, &scale).unwrap();
    Base {
        session,
        sections,
        dm,
        player,
        body,
        at,
    }
}

/// The pack material names the bundled records fill, pour and drain.
const NAMED: [&str; 8] = [
    "ice",
    "wood",
    "metal",
    "crystal",
    "adamantine",
    "force",
    "thorns",
    "web",
];

/// A world that holds what the records name: flowing water, ground with
/// mass, a material for each pack name, heat, and a round to a tick.
fn furnished(g: &mut cosmograph::simulation::Genesis) {
    let matter = || AccountKind::Matter {
        lineage: "world:ground".into(),
        reserve: false,
        provision: false,
    };
    let solid = |key: &str, account: &str| Material {
        key: key.into(),
        lineage: "world:ground".into(),
        density: Some(1_000),
        account: Some(account.into()),
        flow: None,
        burn: None,
    };
    g.rules.tick_microseconds = Some(6_000_000);
    g.rules.accounts.insert("test:water".into(), matter());
    g.rules.accounts.insert("test:rock".into(), matter());
    g.rules.conditions.insert(HEAT.into());
    let m = &mut g.world.materials;
    for (key, account) in [
        ("world:water", "test:water"),
        ("world:rock", "test:rock"),
        ("world:soil", "world:soil"),
    ] {
        let at = m.iter().position(|x| x.key == key).unwrap();
        m[at] = solid(key, account);
    }
    m[1].flow = Some(Flow { gas: false });
    for name in NAMED {
        let account = format!("test:{name}");
        g.rules.accounts.insert(account.clone(), matter());
        m.push(solid(&format!("world:{name}"), &account));
    }
    let cells = |key: &str, meaning, class| Channel {
        key: key.into(),
        meaning,
        grain: Grain::Cells,
        class,
    };
    g.world.fields.channels = vec![
        cells(
            "field:water",
            Meaning::Account {
                account: "test:water".into(),
            },
            Class::Conserved,
        ),
        cells(
            "fire",
            Meaning::Condition {
                condition: HEAT.into(),
            },
            Class::Stored,
        ),
    ];
}

/// Toward the site's middle from the body, a cell a step.
fn inward(b: &Base) -> [i64; 2] {
    [
        if b.at[0] < 32 { 1 } else { -1 },
        if b.at[2] < 32 { 1 } else { -1 },
    ]
}

fn aim(b: &Base, option: Option<String>) -> UseAim {
    let ([x, y, z], [dx, dz]) = (b.at, inward(b));
    UseAim {
        to: [x + 6 * dx, y, z + 2 * dz],
        points: vec![[x + 3 * dx, y, z + 7 * dz], [x + 8 * dx, y, z + 5 * dz]],
        drawn: Some(Shape::Box {
            min: [x + 4 * dx, y, z + 4 * dz],
            max: [x + 4 * dx + 1, y + 1, z + 4 * dz + 1],
        }),
        option,
    }
}

fn rule(
    b: &Base,
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    record: &str,
    aim: UseAim,
    damage: Option<&str>,
) -> Result<String, String> {
    let action = Action::RuleUse {
        actor: b.body,
        record: record.into(),
        aim,
        damage: damage.map(str::to_owned),
    };
    ruleset::apply(session, sections, b.dm, &action, &[])?;
    Ok(ruleset::State::read(sections)
        .unwrap()
        .unwrap()
        .log
        .last()
        .unwrap()
        .note
        .clone())
}

/// The ground's solid cells of `site` inside `[min, max)`.
fn solid(session: &Session, site: Id, min: [i64; 3], max: [i64; 3]) -> usize {
    let grid = SectionGrid {
        origin: [0, 0, 0],
        cells_per_square: 1,
    };
    let inside = |c: &[i64; 3]| (0..3).all(|k| min[k] <= c[k] && c[k] < max[k]);
    session
        .sim
        .sections_in(site, grid, &Shape::Box { min, max })
        .unwrap()
        .iter()
        .filter(|s| matches!(s.key, SectionKey::Ground { .. }))
        .map(|s| s.cells.iter().filter(|(c, _)| inside(c)).count())
        .sum()
}

#[test]
fn only_the_selected_storm_effect_can_require_a_roll() {
    let b = base("5e-srd", 1, furnished);
    let id = "spells/storm-of-vengeance";
    let (mut session, mut sections) = (b.session.clone(), b.sections.clone());
    for option in ["acid", "lightning"] {
        assert_eq!(
            rule(&b, &mut session, &mut sections, id, aim(&b, Some(option.into())), None)
                .unwrap_err(),
            "this use rolls damage: name its dice"
        );
    }
    rule(&b, &mut session, &mut sections, id, aim(&b, Some("storm".into())), None).unwrap();
    let state = ruleset::State::read(&sections).unwrap().unwrap();
    assert!(state.log.last().unwrap().rolls.is_empty());
    assert!(session.entries.len() > b.session.entries.len());
}

#[test]
fn every_record_a_pack_classifies_lands_through_a_ruled_use() {
    for edition in ["5e-srd", isocosm_system::pf2e::SYSTEM] {
        let b = base(edition, 1, furnished);
        let records = WorldRecords::bundled(edition).unwrap();
        let (mut uses, mut landed) = (0, 0);
        for id in records.records.keys() {
            let options: Vec<Option<String>> = match records.options(id) {
                o if o.is_empty() => vec![None],
                o => o.into_iter().map(Some).collect(),
            };
            for option in options {
                let (mut session, mut sections) = (b.session.clone(), b.sections.clone());
                let before = session.entries.len();
                let out = rule(
                    &b,
                    &mut session,
                    &mut sections,
                    id,
                    aim(&b, option.clone()),
                    Some("8d6"),
                );
                uses += 1;
                // The one refusal is a storm wider than this site's side.
                if id == "spells/storm-of-vengeance" && option.as_deref() == Some("acid") {
                    assert_eq!(
                        out.unwrap_err(),
                        "an edit spanning a whole site side",
                        "{id} {option:?}"
                    );
                    continue;
                }
                let note = out.unwrap_or_else(|e| panic!("{edition} {id} {option:?}: {e}"));
                assert!(
                    note.starts_with(&format!("GM ruled {id} used by {}", b.body)),
                    "{note}"
                );
                let made = &session.entries[before..];
                assert!(
                    made.iter().all(|e| matches!(
                        e.command,
                        Command::Effect { .. }
                            | Command::Strike { .. }
                            | Command::AdmitHunks { .. }
                            | Command::SettleHunks { .. }
                    )),
                    "{id}: a use issued another command"
                );
                assert!(made.iter().all(|e| match &e.command {
                    Command::Effect { by, .. } | Command::Strike { by, .. } =>
                        by.body() == Some(b.body),
                    _ => true,
                }));
                assert!(
                    session.sim.moving_sites().unwrap().is_empty(),
                    "{id}: left a hunk moving"
                );
                landed += usize::from(!made.is_empty());
            }
        }
        println!("{edition}: {uses} uses, {landed} landed a command");
        assert!(
            landed * 10 >= uses * 8,
            "{edition}: {landed} of {uses} uses landed"
        );
    }
}

/// Shatter set off before a wall with a second wall in its shadow: the
/// sections the burst sees are broken, the wall behind stands, and what
/// fell is at rest when the action returns.
#[test]
fn a_ruled_strike_breaks_the_sections_it_sees_and_no_others() {
    let b = base("5e-srd", 1, furnished);
    let site = b
        .session
        .sim
        .state()
        .population
        .get(b.body)
        .unwrap()
        .resident_site()
        .unwrap();
    let ([x, y, z], [dx, _]) = (b.at, inward(&b));
    let rock = b
        .session
        .sim
        .genesis()
        .world
        .materials
        .iter()
        .position(|m| m.key == "world:rock")
        .unwrap() as u8;
    // Walls across the way in, one cell thick: the front three cells out
    // from the burst's corner, the back right behind its middle.
    let wall = |out: i64, half: i64, tall: i64| {
        let wx = x + out * dx;
        [[wx, y, z - half], [wx + 1, y + tall, z + half + 1]]
    };
    let (front, back) = (wall(4, 2, 3), wall(5, 0, 1));
    let mut session = b.session.clone();
    for [min, max] in [front, back] {
        let edit = Edit {
            op: Op::Fill(rock),
            shape: Shape::Box { min, max },
        };
        session
            .command(Command::Edit {
                site,
                edit,
                by: EditBy::Dev,
                to: MatterTo::Carver,
            })
            .unwrap();
    }
    let whole = |s: &Session, [min, max]: [[i64; 3]; 2]| solid(s, site, min, max);
    let (front_before, back_before) = (whole(&session, front), whole(&session, back));
    assert_eq!((front_before, back_before), (15, 1));
    let mut sections = b.sections.clone();
    let to = [x + 3 * dx, y, z];
    let note = rule(
        &b,
        &mut session,
        &mut sections,
        "spells/shatter",
        UseAim {
            to,
            ..UseAim::default()
        },
        Some("400"),
    )
    .unwrap();
    assert!(note.contains("sections struck"), "{note}");
    assert!(
        whole(&session, front) < front_before,
        "the wall the burst saw stands whole: {note}"
    );
    assert_eq!(
        whole(&session, back),
        back_before,
        "the wall in its shadow was struck: {note}"
    );
    assert!(session.sim.moving_sites().unwrap().is_empty());
    let log = ruleset::State::read(&sections).unwrap().unwrap().log;
    assert_eq!(log.last().unwrap().rolls[0].total, 400);
}

#[test]
fn a_use_is_a_gm_ruling_over_classified_records_and_mapped_materials() {
    // A world with no ice: the pack's name reads as what the GM maps it to.
    let b = base("5e-srd", 1, |g| {
        furnished(g);
        g.world.materials.retain(|m| m.key != "world:ice");
    });
    let try_use =
        |sections: &BTreeMap<String, Vec<u8>>, access, record: &str, damage: Option<&str>| {
            let (mut session, mut sections) = (b.session.clone(), sections.clone());
            let action = Action::RuleUse {
                actor: b.body,
                record: record.into(),
                aim: aim(&b, Some("wall".into())),
                damage: damage.map(str::to_owned),
            };
            ruleset::apply(&mut session, &mut sections, access, &action, &[])
                .map(|()| session.entries.len())
        };
    assert_eq!(
        try_use(&b.sections, b.player, "spells/shatter", Some("3d8")).unwrap_err(),
        "this edit requires the DM seat"
    );
    assert_eq!(
        try_use(&b.sections, b.dm, "spells/shatter", None).unwrap_err(),
        "this use rolls damage: name its dice"
    );
    assert_eq!(
        try_use(&b.sections, b.dm, "spells/shatter", Some("eight")).unwrap_err(),
        "the damage dice do not parse"
    );
    // A record whose strikes state their damage, or that strikes nothing, needs no dice.
    assert!(try_use(&b.sections, b.dm, "spells/fireball", None).unwrap() > b.session.entries.len());
    assert!(
        try_use(&b.sections, b.dm, "spells/no-such-spell", None)
            .unwrap_err()
            .contains("not a record")
    );
    // A record that edits no matter is ruled and lands nothing.
    assert_eq!(
        try_use(&b.sections, b.dm, "spells/bless", None).unwrap(),
        b.session.entries.len()
    );
    assert_eq!(
        try_use(&b.sections, b.dm, "spells/wall-of-ice", None).unwrap_err(),
        "the world names no material for ice"
    );
    let map = |sections: &mut BTreeMap<String, Vec<u8>>, access, key: Option<&str>| {
        let action = Action::MapMaterial {
            name: "ice".into(),
            key: key.map(str::to_owned),
        };
        ruleset::apply(&mut b.session.clone(), sections, access, &action, &[])
    };
    let mut mapped = b.sections.clone();
    assert!(map(&mut mapped, b.player, Some("world:crystal")).is_err());
    assert!(
        map(&mut mapped, b.dm, Some("world:glass"))
            .unwrap_err()
            .contains("holds no material")
    );
    map(&mut mapped, b.dm, Some("world:crystal")).unwrap();
    assert!(try_use(&mapped, b.dm, "spells/wall-of-ice", None).unwrap() > b.session.entries.len());
    map(&mut mapped, b.dm, None).unwrap();
    assert!(try_use(&mapped, b.dm, "spells/wall-of-ice", None).is_err());
}
