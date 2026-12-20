use std::cell::RefCell;
use std::rc::Rc;

use cambium_genet_winit_host::{Harness, Init, inert_hooks};
use isometer::{FrameRequest, SceneSource};
use isocosm_core::{TileCoord, TokenId};
use isocosm_views::{BoardPick, BoardProducer, BoardSource, BoardView, ScenePick};
use taproot::Selector;

use super::*;

type BoardHarness = Harness<UiState, Logic, UiChild>;

const WINDOW: (f32, f32) = (1_100.0, 820.0);

fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
    pollster::block_on(adapter.request_device(&Default::default())).ok()
}

fn scene_board() -> Option<BoardHarness> {
    let (device, queue) = device()?;
    let mut ui = UiState::new(demo_map());
    ui.camera = (420.0, 140.0);
    ui.viewport = (WINDOW.0 - PANEL_W, WINDOW.1);
    ui.scene_board = true;

    let mut board = BoardView::new(ui.map.clone());
    board.sync(&ui);
    let producer = Rc::new(RefCell::new(BoardProducer::new(BoardSource::new(
        board.into_handle(),
    ))));
    let size = [ui.viewport.0 as u32, ui.viewport.1 as u32];
    let request = FrameRequest {
        device: &device,
        queue: &queue,
        size,
        aspect: ui.viewport.0 / ui.viewport.1,
        color: None,
        needs_frame: true,
        render_scale: 1,
    };
    <BoardSource as SceneSource>::frame(producer.borrow_mut().source_mut(), &request)
        .expect("the scene board draws one frame");
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the frame completes");
    ui.board_pick = Some(ScenePick::new(producer.clone()));

    let mut hooks = inert_hooks();
    hooks.key_intercept = Box::new(hooks::key_intercept);
    hooks.focused_text = Box::new(hooks::focused_text);
    let mut harness = Harness::with_hooks(
        Init {
            state: ui,
            logic: Box::new(board_root) as Logic,
            sheet: board_css(),
            fonts: Vec::new(),
            images: Vec::new(),
        },
        hooks,
    );
    harness.layout_at(WINDOW.0, WINDOW.1);
    Some(harness)
}

macro_rules! adapter_or_skip {
    ($what:literal) => {
        match scene_board() {
            Some(harness) => harness,
            None => {
                eprintln!(
                    "SKIPPED: no wgpu adapter on this machine, so no scene frame exists and \
                     {} asserts nothing.",
                    $what
                );
                return;
            },
        }
    };
}

fn tile_elements(harness: &BoardHarness) -> usize {
    harness.with_dom(|dom| taproot::matching_classes(dom, &Selector::class("tile")).len())
}

fn pane_local(x: f32, y: f32) -> (f32, f32) {
    (x - PANEL_W, y)
}

fn tile_point(harness: &BoardHarness, at: TileCoord) -> (f32, f32) {
    let ui = harness.state();
    let elevation = *ui
        .map
        .elevation
        .get(at.0.max(0) as u32, at.1.max(0) as u32)
        .unwrap_or(&0) as i32;
    let (sx, sy) = ui.geo.tile_to_screen(at, elevation);
    (PANEL_W + sx + ui.camera.0, sy + ui.camera.1)
}

#[test]
fn a_press_selects_the_tile_the_pick_names() {
    let mut harness = adapter_or_skip!("the scene selection receipt");
    assert_eq!(
        tile_elements(&harness),
        0,
        "the scene board emits no tile elements, so only the pick can select"
    );
    let (x, y) = tile_point(&harness, (12, 12));
    let named = harness.state().board_at(pane_local(x, y));
    let Some(BoardPick::Tile { at, .. }) = named else {
        panic!("the demo map's centre is ground under the pointer, got {named:?}");
    };
    assert!(harness.state().selected.is_none());

    harness.click_at(x, y);
    harness.relayout();

    assert_eq!(
        harness.state().selected,
        Some(at),
        "the press selected exactly the tile the pick named"
    );
    assert_eq!(tile_elements(&harness), 0, "and still no tile elements");
}

#[test]
fn on_raised_ground_the_press_names_the_tile_you_see() {
    let mut harness = adapter_or_skip!("the raised-ground receipt");
    let flat = {
        let mut ui = UiState::new(harness.state().map.clone());
        ui.camera = harness.state().camera;
        ui.viewport = harness.state().viewport;
        ui
    };
    let pane = harness.state().viewport;
    let mut probe = None;
    for iy in 0..48 {
        for ix in 0..48 {
            let local = (
                (ix as f32 + 0.5) * pane.0 / 48.0,
                (iy as f32 + 0.5) * pane.1 / 48.0,
            );
            let Some(BoardPick::Tile {
                at,
                elevation,
                top: true,
            }) = harness.state().board_at(local)
            else {
                continue;
            };
            if elevation > 0 && flat.tile_at(local) != Some(at) {
                probe = Some((local, at, flat.tile_at(local), elevation));
                break;
            }
        }
        if probe.is_some() {
            break;
        }
    }
    let Some((local, seen, behind, elevation)) = probe else {
        panic!("the demo map stands a hill, so some pixel must show a raised top face");
    };
    eprintln!(
        "raised probe at {local:?}: the scene shows {seen:?} at height {elevation}, the \
         retired inverse would have said {behind:?}"
    );

    harness.click_at(PANEL_W + local.0, local.1);
    harness.relayout();
    assert_eq!(
        harness.state().selected,
        Some(seen),
        "the press selected the tile on screen, not the one behind it"
    );
    assert_ne!(
        harness.state().selected,
        behind,
        "and that really is the answer the flat-ground inverse could not give"
    );
}

#[test]
fn a_right_press_on_a_token_opens_its_menu_through_the_pick() {
    let mut harness = adapter_or_skip!("the scene context-menu receipt");
    let knight = harness
        .state()
        .map
        .token(TokenId(1))
        .expect("the demo skirmish stands a knight")
        .at;
    let (x, y) = tile_point(&harness, knight);
    assert_eq!(
        harness.state().board_at(pane_local(x, y)),
        Some(BoardPick::Token(TokenId(1))),
        "the knight's own body is what the pixel shows"
    );

    harness.right_click_at(x, y);
    let (id, _) = harness
        .state()
        .context_menu
        .expect("a right press on a token opens its menu");
    assert_eq!(id, TokenId(1));
    assert_eq!(harness.state().selected_token, Some(TokenId(1)));
    assert!(harness.click_on(&Selector::class("command-item")));
    assert_eq!(harness.state().open_sheet, Some(TokenId(1)));
}

#[test]
fn a_drag_applies_once_per_tile_crossing() {
    let mut harness = adapter_or_skip!("the scene drag receipt");
    harness.update(|ui| ui.mode = isocosm_views::EditMode::Raise);

    let (x, y) = tile_point(&harness, (12, 12));
    let first = harness
        .state()
        .tile_at(pane_local(x, y))
        .expect("the probe is on the map");
    let before = elevation_at(&harness, first);
    harness.press_at(x, y);
    assert_eq!(harness.state().drag_tile, Some(first));
    harness.move_to(x + 1.0, y + 1.0);
    harness.move_to(x - 1.0, y + 1.0);
    assert_eq!(
        elevation_at(&harness, first),
        before + 1,
        "the press raised once and neither move inside the tile raised again"
    );

    let (nx, ny) = tile_point(&harness, (12, 13));
    let second = harness
        .state()
        .tile_at(pane_local(nx, ny))
        .expect("the neighbour is on the map");
    let second_before = elevation_at(&harness, second);
    harness.move_to(nx, ny);
    harness.release_at(nx, ny);

    assert_ne!(first, second, "the two probes really are different tiles");
    assert_eq!(
        elevation_at(&harness, second),
        second_before + 1,
        "crossing into the neighbour raised it exactly once"
    );
    assert_eq!(
        elevation_at(&harness, first),
        before + 1,
        "and left the tile the press started on alone"
    );
    assert_eq!(harness.state().drag_tile, None, "the release ends the drag");
}

fn elevation_at(harness: &BoardHarness, at: TileCoord) -> u8 {
    *harness
        .state()
        .map
        .elevation
        .get(at.0 as u32, at.1 as u32)
        .unwrap_or(&0)
}

#[test]
fn the_scene_board_clips_its_hit_area_to_the_visible_diamond() {
    let harness = adapter_or_skip!("the scene clip receipt");
    let ui = harness.state();
    let at: TileCoord = (12, 12);
    let (cx, cy) = tile_point(&harness, at);
    let (local_x, local_y) = pane_local(cx, cy);
    assert!(
        matches!(ui.board_at((local_x, local_y)), Some(BoardPick::Tile { at: hit, .. }) if hit == at),
        "the diamond's own centre names it"
    );

    let (half_w, half_h) = (ui.geo.tile_w / 2.0, ui.geo.tile_h / 2.0);
    for (fx, fy) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
        let corner = (local_x + fx * half_w, local_y + fy * half_h);
        let named = ui.board_at(corner);
        assert!(
            !matches!(named, Some(BoardPick::Tile { at: hit, .. }) if hit == at),
            "the invisible corner {corner:?} is not part of {at:?}, got {named:?}"
        );
    }

    let sky = (local_x, 1.0);
    assert_eq!(
        ui.board_at(sky),
        None,
        "a pixel the scene draws as sky names no tile"
    );
}
