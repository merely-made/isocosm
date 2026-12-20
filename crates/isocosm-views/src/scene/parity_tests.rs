use std::cell::RefCell;
use std::rc::Rc;

use isometer::FrameRequest;
use isocosm_core::IsoGeometry;

use super::board::{BoardPick, BoardProducer, BoardSource};
use super::harness::device;
use super::pick::ScenePick;
use super::terrain::{VOXELS_PER_STEP, VOXELS_PER_TILE};
use super::view::BoardView;
use super::world::{elevation_px, world_px};
use crate::demo::demo_map;
use crate::state::UiState;

const PANE: (f32, f32) = (640.0, 480.0);
const PROBES: u32 = 16;

fn centred(geo: &IsoGeometry, map: &isocosm_core::MapDocument) -> (f32, f32) {
    let centre = (
        map.ground.width() as i32 / 2,
        map.ground.height() as i32 / 2,
    );
    let (x, y) = geo.tile_to_screen(centre, 0);
    (PANE.0 / 2.0 - x, PANE.1 / 2.0 - y)
}

#[test]
fn the_scene_board_and_the_dom_board_name_the_same_tile_under_a_probe_grid() {
    let Some((device, queue)) = device() else {
        eprintln!(
            "SKIPPED: no wgpu adapter on this machine, so the scene board cannot draw a \
             frame and the parity gate asserts nothing. Run this receipt where a GPU \
             adapter exists."
        );
        return;
    };
    let map = demo_map();
    let geo = IsoGeometry::default();
    let camera = centred(&geo, &map);
    let mut view = BoardView::new(map.clone());
    view.geo = geo;
    view.camera = camera;
    view.pane = PANE;
    let mut source = BoardSource::new(view.into_handle());

    let size = [PANE.0 as u32, PANE.1 as u32];
    let request = FrameRequest {
        device: &device,
        queue: &queue,
        size,
        aspect: PANE.0 / PANE.1,
        color: None,
        needs_frame: true,
        render_scale: 1,
    };
    <BoardSource as isometer::SceneSource>::frame(&mut source, &request)
        .expect("the scene board draws one frame");
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the frame completes");

    let mut flat = 0;
    let mut raised = 0;
    let mut faces = 0;
    let mut empty = 0;
    let mut tokens = 0;
    let mut disagreed = Vec::new();
    for iy in 0..PROBES {
        for ix in 0..PROBES {
            let px = (ix as f32 + 0.5) * PANE.0 / PROBES as f32;
            let py = (iy as f32 + 0.5) * PANE.1 / PROBES as f32;
            let ndc = [2.0 * px / PANE.0 - 1.0, 1.0 - 2.0 * py / PANE.1];
            let dom = {
                let at = geo.screen_to_tile((px - camera.0, py - camera.1));
                map.ground.in_bounds(at.0, at.1).then_some(at)
            };
            match source.pick(ndc) {
                None => empty += 1,
                Some(BoardPick::Token(_)) => tokens += 1,
                Some(BoardPick::Tile { at, elevation, top }) => {
                    if !top {
                        faces += 1;
                    } else if elevation == 0 {
                        flat += 1;
                        if dom != Some(at) {
                            disagreed.push((px, py, dom, at));
                        }
                    } else {
                        raised += 1;
                    }
                },
            }
        }
    }

    eprintln!(
        "parity grid {PROBES}x{PROBES} over {}x{} px: {flat} flat tops, {raised} raised \
         tops, {faces} side faces, {tokens} token, {empty} off-map",
        PANE.0, PANE.1
    );
    assert!(
        flat >= 80,
        "the probe grid must land mostly on the map's flat ground, got {flat}"
    );
    assert!(
        disagreed.is_empty(),
        "{} flat probes name different tiles: {:?}",
        disagreed.len(),
        &disagreed[..disagreed.len().min(8)]
    );
}

#[test]
fn every_demo_token_draws_from_its_own_recipe() {
    let Some((device, queue)) = device() else {
        eprintln!(
            "SKIPPED: no wgpu adapter, so no frame is drawn and the token receipt \
             asserts nothing."
        );
        return;
    };
    let map = demo_map();
    let geo = IsoGeometry::default();
    let camera = centred(&geo, &map);
    let mut view = BoardView::new(map.clone());
    view.geo = geo;
    view.camera = camera;
    view.pane = PANE;
    let mut source = BoardSource::new(view.into_handle());
    let request = FrameRequest {
        device: &device,
        queue: &queue,
        size: [PANE.0 as u32, PANE.1 as u32],
        aspect: PANE.0 / PANE.1,
        color: None,
        needs_frame: true,
        render_scale: 1,
    };
    <BoardSource as isometer::SceneSource>::frame(&mut source, &request)
        .expect("the scene board draws one frame");
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the frame completes");

    assert_eq!(map.tokens.len(), 4, "the demo map's two sides");
    assert_eq!(
        source.placeholders(),
        0,
        "every demo sprite is in the recipe table"
    );
}

#[test]
fn the_ruled_elevation_step_projects_the_doms_own_step() {
    let geo = IsoGeometry::default();
    let step = elevation_px(&geo);
    let tile = world_px(&geo) * VOXELS_PER_TILE as f32 * std::f32::consts::SQRT_2;
    eprintln!(
        "ruled grid {VOXELS_PER_TILE} voxels/tile, {VOXELS_PER_STEP} voxels/step: a step \
         projects {step:.3} px against the DOM's {:.1}, a tile {tile:.3} px against {:.1}",
        geo.elev_step, geo.tile_w
    );
    assert!(
        (step - geo.elev_step).abs() < 1.0,
        "an elevation step projects {step} px, the DOM board's is {}",
        geo.elev_step
    );
    assert!(
        (tile - geo.tile_w).abs() < 0.01,
        "a tile projects {tile} px wide, the DOM board's is {}",
        geo.tile_w
    );
    let ceiling = demo_map()
        .elevation
        .iter()
        .map(|(_, _, e)| *e)
        .max()
        .unwrap_or(0) as f32;
    let drift = (step - geo.elev_step).abs() * ceiling;
    eprintln!("over the demo map's {ceiling} steps the two paths drift {drift:.3} px");
    assert!(drift < 1.0, "the full height range drifts {drift} px");
}

#[test]
fn both_arms_of_the_resolver_name_the_same_tile_on_flat_ground() {
    let Some((device, queue)) = device() else {
        eprintln!(
            "SKIPPED: no wgpu adapter, so no frame is drawn and the resolver receipt \
             asserts nothing."
        );
        return;
    };
    let map = demo_map();
    let geo = IsoGeometry::default();
    let camera = centred(&geo, &map);

    let mut view = BoardView::new(map.clone());
    view.geo = geo;
    view.camera = camera;
    view.pane = PANE;
    let producer = Rc::new(RefCell::new(BoardProducer::new(BoardSource::new(
        view.into_handle(),
    ))));
    let request = FrameRequest {
        device: &device,
        queue: &queue,
        size: [PANE.0 as u32, PANE.1 as u32],
        aspect: PANE.0 / PANE.1,
        color: None,
        needs_frame: true,
        render_scale: 1,
    };
    <BoardSource as isometer::SceneSource>::frame(producer.borrow_mut().source_mut(), &request)
        .expect("the scene board draws one frame");
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the frame completes");

    let board = |scene: bool| {
        let mut ui = UiState::new(map.clone());
        ui.geo = geo;
        ui.camera = camera;
        ui.viewport = PANE;
        if scene {
            ui.scene_board = true;
            ui.board_pick = Some(ScenePick::new(producer.clone()));
        }
        ui
    };
    let (dom, scene) = (board(false), board(true));

    let (mut agreed, mut raised, mut tokens, mut faces) = (0, 0, 0, 0);
    let (mut differed, mut behind) = (0, 0);
    let mut disagreed = Vec::new();
    for iy in 0..PROBES {
        for ix in 0..PROBES {
            let px = (ix as f32 + 0.5) * PANE.0 / PROBES as f32;
            let py = (iy as f32 + 0.5) * PANE.1 / PROBES as f32;
            match scene.board_at((px, py)) {
                None => {},
                Some(BoardPick::Token(id)) => {
                    tokens += 1;
                    assert!(map.token(id).is_some(), "the pick named a live token");
                },
                Some(BoardPick::Tile { at, elevation, top }) if top && elevation == 0 => {
                    if dom.tile_at((px, py)) == Some(at) {
                        agreed += 1;
                    } else {
                        disagreed.push((px, py, dom.tile_at((px, py)), at));
                    }
                },
                Some(BoardPick::Tile { at, top, .. }) => {
                    if !top {
                        faces += 1;
                        continue;
                    }
                    raised += 1;
                    let Some(dom_at) = dom.tile_at((px, py)) else {
                        continue;
                    };
                    if dom_at == at {
                        continue;
                    }
                    differed += 1;
                    behind += usize::from(dom_at.0 + dom_at.1 < at.0 + at.1);
                },
            }
        }
    }
    eprintln!(
        "resolver arms over {PROBES}x{PROBES} probes: {agreed} flat tiles agreed, \
         {raised} raised tops of which {differed} differ ({behind} with the DOM naming \
         a tile behind the visible one), {faces} side faces, {tokens} token picks"
    );
    assert!(
        agreed >= 80,
        "the probe grid must land on flat ground: {agreed}"
    );
    assert!(
        disagreed.is_empty(),
        "{} flat probes disagree: {:?}",
        disagreed.len(),
        &disagreed[..disagreed.len().min(8)]
    );
    assert_eq!(
        behind, differed,
        "every raised probe the two arms differ on must be the DOM naming a tile behind"
    );
}
