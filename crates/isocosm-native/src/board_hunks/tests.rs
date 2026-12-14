// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;
use cosmograph::{Command, schema::EditBy};
use cosmograph_overlay::EntityHandle;
use isocosm_core::encounter_board::BoardToken;
use isometer_space::{Atlas, Edit, Op, Shape, hunks::MatterTo};

#[path = "../../tests/support/table.rs"]
mod table;

#[test]
fn native_pose_is_a_dm_frame_but_never_a_player_eye() {
    let table = table::table_with_native_geometry();
    let session = table.world.read(Session::clone).unwrap();
    let body = table.bodies[0];
    let pose = &session.sim.state().spatial_poses[&body];
    let mut access = OrdinaryAccess {
        participant: table.dm,
        subject: Some(EntityHandle(body)),
        seat: Seat::Dm,
    };
    let mut board = EncounterBoard {
        site: pose.site,
        cells_per_square: 1,
        cells: Vec::new(),
        tokens: vec![BoardToken {
            body,
            at: pose.pose.at,
            name: "active".into(),
            active: true,
        }],
    };
    let game = GameBindings::decode(&[]).unwrap();
    let sections = Sections::new();
    let shown = layer(&board, &session, &sections, &game, access).unwrap();
    assert!(!shown.terrain.is_empty());
    assert!(shown.terrain.len() + shown.hunks.len() <= MAX_CELLS);
    assert!(
        shown
            .terrain
            .iter()
            .all(|t| span(t.at, pose.pose.at) <= RADIUS as u64)
    );
    assert_eq!(shown.revision, 0);
    board.tokens[0].at[0] += 1;
    assert!(layer(&board, &session, &sections, &game, access).is_none());
    board.tokens[0].at = pose.pose.at;
    access.seat = Seat::Player;
    assert!(layer(&board, &session, &sections, &game, access).is_none());
    access.subject = None;
    assert!(layer(&board, &session, &sections, &game, access).is_none());
}

fn edit(session: &mut Session, site: u64, op: Op, min: Cell, max: Cell) {
    session
        .command(Command::Edit {
            site,
            edit: Edit {
                op,
                shape: Shape::Box { min, max },
            },
            by: EditBy::Dev,
            to: MatterTo::Carver,
        })
        .unwrap();
}

fn window(session: &Session, site: u64, center: Cell) -> Frame {
    let volume = session.sim.volume(site, [8, 8], [56, 56], 8).unwrap();
    Frame {
        center,
        ceiling: volume.ceiling(),
        volume,
        eye: None,
    }
}

fn release(session: &mut Session, site: u64) -> i64 {
    let atlas = session.sim.atlas().unwrap();
    let rock = atlas.materials().unwrap().rock;
    let top = store::Baseline::of(&atlas, site).unwrap().top(32, 32);
    // Cut out the base of a five-cell pillar. Its upper end becomes a
    // new loose piece with no prior board identity.
    edit(
        session,
        site,
        Op::Fill(rock),
        [32, top + 1, 32],
        [33, top + 6, 33],
    );
    edit(
        session,
        site,
        Op::Carve,
        [32, top + 1, 32],
        [33, top + 5, 33],
    );
    assert!(session.sim.moving_sites().unwrap().contains(&site));
    top
}

#[test]
fn viewed_site_uses_the_actual_host_handback_and_checks_its_end() {
    let table = table::table_with_native_geometry();
    let mut session = table.world.read(Session::clone).unwrap();
    let site = session.sim.state().spatial_poses[&table.bodies[0]].site;
    let top = release(&mut session, site);
    let mut sections = Sections::new();
    settle(&mut session, &mut sections).unwrap();
    assert!(matches!(
        session.entries.last().unwrap().command,
        Command::AdmitHunks { .. }
    ));
    let frame = window(&session, site, [30, top + 1, 32]);
    let shown = project(&frame, &session, &sections).unwrap();
    let cell = shown.hunks.first().unwrap();
    assert_eq!(cell.from, Some([32, top + 5, 32]));
    let (mut settled, content) = session.sim.site_hunks(site).unwrap().0.pop().unwrap();
    assert_eq!(settled.footprint(&content).unwrap()[0].0, cell.at);
    let hints = motion::read(&session, &sections, site);
    let hint = &hints[&settled.id];
    assert!(hint.checked(&settled).is_some());
    settled.placement.at[0] += 1;
    assert!(
        hint.checked(&settled).is_none(),
        "same id, different admission"
    );
}

#[test]
fn new_island_falls_in_one_admission_but_the_target_is_its_resting_cell() {
    let table = table::table_with_native_geometry();
    let mut session = table.world.read(Session::clone).unwrap();
    // A site outside any participant's view takes the integer settle.
    let site = *session
        .sim
        .state()
        .sites
        .keys()
        .find(|site| {
            !session.sim.viewed_sites(table.dm.0).contains(site)
                && !session.sim.viewed_sites(table.player.0).contains(site)
        })
        .unwrap();
    let top = release(&mut session, site);
    let center = [30, top + 1, 32];
    let mut sections = Sections::new();
    let before = window(&session, site, center);
    assert!(
        project(&before, &session, &sections)
            .unwrap()
            .hunks
            .is_empty()
    );
    let prior = session.clone();
    settle(&mut session, &mut sections).unwrap();
    let mut frame = window(&session, site, center);
    let shown = project(&frame, &session, &sections).unwrap();
    let [cell] = shown.hunks.as_slice() else {
        panic!("expected one settled voxel: {:?}", shown.hunks)
    };
    assert_eq!(cell.at, [32, top + 1, 32]);
    assert_eq!(cell.from, Some([32, top + 5, 32]));
    assert_ne!(shown.revision, 0);
    assert!(!shown.terrain.iter().any(|t| t.at == cell.at));
    let mut replay = prior;
    for e in &session.entries[replay.entries.len()..] {
        replay.command(e.command.clone()).unwrap();
    }
    assert_eq!(project(&frame, &replay, &sections), Some(shown.clone()));
    let mut stale = sections.clone();
    for bytes in stale.values_mut() {
        bytes.truncate(2);
    }
    assert_eq!(
        project(&frame, &session, &stale).unwrap().hunks[0].from,
        None
    );
    frame.eye = Some((center, 8));
    assert_eq!(
        project(&frame, &session, &sections).unwrap().hunks,
        shown.hunks
    );
    frame.eye = Some((center, 2));
    let clipped = project(&frame, &session, &sections).unwrap();
    assert_eq!(clipped.hunks[0].at, cell.at);
    assert_eq!(clipped.hunks[0].from, None, "origin outside sight");
    assert_eq!(clipped.revision, 0);
    frame.eye = Some((center, 1));
    assert!(
        project(&frame, &session, &sections)
            .unwrap()
            .hunks
            .is_empty()
    );
    session.command(Command::Join).unwrap();
    frame.eye = None;
    let renewed = project(&frame, &session, &sections).unwrap();
    assert_eq!(
        renewed.hunks[0].from, None,
        "a later command ended this admission"
    );
    settle(&mut session, &mut sections).unwrap();
    assert!(sections.is_empty());
}

#[test]
fn visible_surface_does_not_disclose_the_far_side_or_a_path_behind_it() {
    let table = table::table_with_native_geometry();
    let mut session = table.world.read(Session::clone).unwrap();
    let site = session.sim.state().spatial_poses[&table.bodies[0]].site;
    let atlas = session.sim.atlas().unwrap();
    let rock = atlas.materials().unwrap().rock;
    let y = store::Baseline::of(&atlas, site).unwrap().top(32, 32) + 1;
    edit(
        &mut session,
        site,
        Op::Fill(rock),
        [31, y, 31],
        [33, y + 4, 34],
    );
    let eye = [29, y, 32];
    let mut frame = window(&session, site, eye);
    let near = [31, y, 32];
    let far = [32, y, 32];
    let all = frame.ground(&session, MAX_CELLS).unwrap();
    assert!(all.iter().any(|c| c.at == far));
    frame.eye = Some((eye, 8));
    let seen = frame.ground(&session, MAX_CELLS).unwrap();
    assert!(seen.iter().any(|c| c.at == near));
    assert!(!seen.iter().any(|c| c.at == far));
    assert!(!frame.track([33, y, 32], [30, y, 32]));
    assert!(!frame.track([i64::MIN, y, 32], [30, y, 32]));
}
