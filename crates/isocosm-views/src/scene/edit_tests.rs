use isometer::lens::{BrickMap, Grade};
use isometer::{GroundTerrain, Scene, SceneFrame, SceneHost, SceneVolumes, VolumeMap};

use super::board::BoardPick;
use super::harness::{Board, PANE, board_or_skip, device, flat_tile};
use super::terrain::MapTerrain;
use super::world::BoardWorld;
use crate::demo::{demo_map, synth_map};
use crate::state::UiState;

#[test]
fn an_elevation_edit_reaches_the_next_frame_as_slots() {
    let mut board = board_or_skip!("the incremental edit receipt");
    board.draw();
    let first = board.terrain();
    let whole = first.brick_upload_bytes;
    assert!(first.full_map_upload, "the first frame binds the whole map");
    eprintln!(
        "first frame: the whole map is {whole} bytes over {} bricks, {}",
        board.cost().residency.resident,
        board.cost().line()
    );

    let at = flat_tile(&board.ui);
    board.ui.map.elevation.set(at.0 as u32, at.1 as u32, 1);
    board.draw();
    let edit = board.terrain();
    let cost = board.cost();
    eprintln!(
        "one elevation edit at {at:?}: {}, tracer declared {} slots and uploaded {} bytes \
         against the whole map's {whole}",
        cost.line(),
        edit.changed_slots_declared,
        edit.brick_upload_bytes,
    );
    assert!(
        !edit.map_revision_unchanged,
        "the board's own revision moved, so the tracer did not skip the upload"
    );
    assert!(!edit.full_map_upload, "and it did not re-upload the board");
    assert_eq!(
        Some(edit.changed_slots_declared),
        cost.slots,
        "every brick the diff found is a slot the tracer was given"
    );
    assert!(edit.changed_slots_declared > 0, "an edit changes bricks");
    assert!(
        edit.brick_upload_bytes * 4 < whole,
        "the edit uploaded {} bytes where the whole map is {whole}",
        edit.brick_upload_bytes
    );

    let raised = board
        .ui
        .map
        .elevation
        .get(at.0 as u32, at.1 as u32)
        .copied();
    assert_eq!(raised, Some(1));
}

#[test]
fn selecting_a_tile_uploads_only_the_bricks_it_tints() {
    let mut board = board_or_skip!("the overlay upload receipt");
    board.draw();
    let whole = board.terrain().brick_upload_bytes;

    board.ui.selected = Some(flat_tile(&board.ui));
    board.draw();
    let tinted = board.terrain();
    let cost = board.cost();
    eprintln!(
        "one selected tile: {}, {} slots and {} bytes against the whole map's {whole}",
        cost.line(),
        tinted.changed_slots_declared,
        tinted.brick_upload_bytes,
    );
    assert!(!tinted.full_map_upload && !tinted.map_revision_unchanged);
    assert!(tinted.changed_slots_declared > 0);
    assert!(tinted.brick_upload_bytes * 4 < whole);
}

#[test]
fn a_still_board_uploads_nothing() {
    let mut board = board_or_skip!("the still-frame receipt");
    board.draw();
    board.draw();
    let still = board.terrain();
    eprintln!(
        "a still frame: revision unchanged {}, {} bytes",
        still.map_revision_unchanged, still.brick_upload_bytes
    );
    assert!(
        still.map_revision_unchanged,
        "nothing moved, nothing uploads"
    );
    assert_eq!(still.brick_upload_bytes, 0);
}

#[test]
fn a_focus_elevation_hides_the_layers_above_it() {
    let mut board = board_or_skip!("the focus receipt");
    board.draw();

    let probes: Vec<(f32, f32)> = (0..48)
        .flat_map(|iy| {
            (0..48).map(move |ix| {
                (
                    (ix as f32 + 0.5) * PANE.0 / 48.0,
                    (iy as f32 + 0.5) * PANE.1 / 48.0,
                )
            })
        })
        .collect();
    let raised = |board: &Board| {
        probes
            .iter()
            .filter(|(px, py)| {
                matches!(
                    board.pick(*px, *py),
                    Some(BoardPick::Tile { elevation, .. }) if elevation > 0
                )
            })
            .count()
    };
    let pieces = |board: &Board| {
        let mut seen: Vec<u32> = probes
            .iter()
            .filter_map(|(px, py)| match board.pick(*px, *py) {
                Some(BoardPick::Token(id)) => Some(id.0),
                _ => None,
            })
            .collect();
        seen.sort_unstable();
        seen.dedup();
        seen
    };
    let before = raised(&board);
    let standing = pieces(&board);
    assert!(before > 0, "the demo map stands a hill in the frame");
    assert!(!standing.is_empty(), "and pieces on it");

    board.ui.focus_elevation = Some(0);
    board.draw();
    let cost = board.cost();
    let after = raised(&board);
    eprintln!(
        "focus to height 0: {}, tracer uploaded {} bytes; raised pixels {before} -> {after}",
        cost.line(),
        board.terrain().brick_upload_bytes,
    );
    assert_eq!(cost.slots, None, "a focus change rebuilds the map whole");
    assert!(board.terrain().full_map_upload);
    assert_eq!(after, 0, "nothing above the focus reaches a pixel");

    let kept = pieces(&board);
    let above: Vec<u32> = board
        .ui
        .map
        .tokens
        .iter()
        .filter(|token| {
            *board
                .ui
                .map
                .elevation
                .get(token.at.0 as u32, token.at.1 as u32)
                .unwrap_or(&0)
                > 0
        })
        .map(|token| token.id.0)
        .collect();
    eprintln!("pieces on screen {standing:?} -> {kept:?}, above the focus {above:?}");
    assert!(
        !kept.is_empty(),
        "the pieces on the focus layer are still drawn"
    );
    for id in &above {
        assert!(!kept.contains(id), "token {id} stands above the focus");
    }

    board.ui.focus_elevation = None;
    board.draw();
    let restored = raised(&board);
    eprintln!(
        "focus off: {}; raised pixels back to {restored}",
        board.cost().line()
    );
    assert_eq!(restored, before, "the whole board is back");
}

#[test]
fn the_focus_cycle_returns_to_the_whole_board() {
    let mut ui = UiState::new(demo_map());
    let tallest = ui
        .map
        .elevation
        .iter()
        .map(|(_, _, e)| *e as i32)
        .max()
        .unwrap_or(0);
    assert!(tallest > 0, "the demo map stands a hill");
    for height in 0..=tallest {
        ui.cycle_focus_elevation();
        assert_eq!(ui.focus_elevation, Some(height));
    }
    ui.cycle_focus_elevation();
    assert_eq!(ui.focus_elevation, None, "past the top is the whole board");
}

#[test]
fn the_shared_ground_terrain_would_have_skipped_the_upload() {
    let Some((device, queue)) = device() else {
        eprintln!("SKIPPED: no wgpu adapter, so the GroundTerrain receipt asserts nothing.");
        return;
    };
    let mut map = demo_map();
    let world = BoardWorld::new(&map);
    let geo = isocosm_core::IsoGeometry::default();
    let camera = world
        .camera(&geo, (0.0, 0.0), PANE, None)
        .expect("the board frames the pane");
    let mut scene =
        Scene::new(device.clone(), queue.clone(), PANE.0 as u32, PANE.1 as u32).expect("a scene");

    struct Plain;
    impl SceneHost for Plain {}
    let volumes = VolumeMap::new();
    let draw = |scene: &mut Scene, ground: &isometer::core::ground::Ground| {
        let terrain = GroundTerrain(ground);
        let mut encoder = device.create_command_encoder(&Default::default());
        scene
            .render(
                &mut encoder,
                SceneFrame {
                    camera,
                    bodies: &[],
                    volumes: SceneVolumes::Voxels(&volumes),
                    terrain: Some(&terrain as &dyn isometer::TerrainSource),
                    dirty: &[],
                    grade: Grade::clay(),
                    terrain_appearance: None,
                    body_budget: 16,
                    capsules: None,
                },
                &mut Plain,
            )
            .expect("the frame encodes");
        queue.submit(Some(encoder.finish()));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the frame completes");
        scene.terrain_diagnostics().expect("a terrain receipt")
    };

    let ground = MapTerrain::new(&map).grow();
    assert_eq!(ground.revision(), 0, "growing a ground is not editing one");
    let first = draw(&mut scene, &ground);
    assert!(
        first.brick_upload_bytes > 0 && !first.map_revision_unchanged,
        "the control: a first frame really does upload its map"
    );

    let at = flat_tile(&UiState::new(map.clone()));
    map.elevation.set(at.0 as u32, at.1 as u32, 1);
    let edited = MapTerrain::new(&map).grow();
    assert_eq!(edited.revision(), 0, "and neither is regrowing one");
    scene.set_terrain_map(BrickMap::from_ground(&edited).expect("a brick map"));
    let second = draw(&mut scene, &edited);
    eprintln!(
        "GroundTerrain after an edit: revision unchanged {}, full upload {}, {} bytes",
        second.map_revision_unchanged, second.full_map_upload, second.brick_upload_bytes
    );
    assert!(
        second.map_revision_unchanged,
        "the tracer held the map it already had, so the edit never reached a pixel"
    );
    assert_eq!(second.brick_upload_bytes, 0);
}

fn probes() -> impl Iterator<Item = (f32, f32)> {
    (1..8).flat_map(|row| {
        (1..8).map(move |col| (PANE.0 * col as f32 / 8.0, PANE.1 * row as f32 / 8.0))
    })
}

fn hits(board: &Board) -> usize {
    probes()
        .filter(|(x, y)| board.pick(*x, *y).is_some())
        .count()
}

#[test]
fn a_board_past_the_old_cap_draws_its_own_ground() {
    let mut board = board_or_skip!("the wide-board receipt");
    board.draw();
    let before = hits(&board);
    let dense: Vec<(f32, f32)> = (0..32)
        .flat_map(|iy| (0..32).map(move |ix| ((ix as f32 + 0.5) * 20.0, (iy as f32 + 0.5) * 15.0)))
        .collect();
    let raised = |board: &Board| {
        dense
            .iter()
            .filter(|(x, y)| {
                matches!(
                    board.pick(*x, *y),
                    Some(BoardPick::Tile { elevation, top: true, .. }) if elevation > 0
                )
            })
            .count()
    };
    assert!(before > 0, "the demo board is drawn: the positive control");
    assert!(raised(&board) > 0, "and its hill is under these probes");

    board.ui.map = synth_map(96, 96);
    for frame in 1..=3 {
        board.draw();
        let held = board.cost().residency;
        assert!(hits(&board) > 0, "frame {frame}: the wide board is drawn");
        assert!(held.resident > 0 && held.resident <= held.capacity);
        let mut tops = 0;
        for (x, y) in probes() {
            if let Some(BoardPick::Tile {
                at,
                elevation,
                top: true,
            }) = board.pick(x, y)
            {
                let own = board.ui.map.elevation.get(at.0 as u32, at.1 as u32);
                assert_eq!(
                    Some(elevation),
                    own.map(|e| i32::from(*e)),
                    "frame {frame}: tile {at:?} shows the wide board's own height"
                );
                tops += 1;
            }
        }
        assert!(tops > 0, "frame {frame}: the probes meet top faces");
        assert_eq!(
            raised(&board),
            0,
            "frame {frame}: no ground of the demo board stands"
        );
    }
    eprintln!(
        "a 96 by 96 board, 3,600 bricks, drawn holding {}",
        board.cost().line()
    );

    board.ui.map = demo_map();
    board.draw();
    assert_eq!(
        hits(&board),
        before,
        "every probe that met the demo board before meets it now"
    );
    assert!(raised(&board) > 0);
}
