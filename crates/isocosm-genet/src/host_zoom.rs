use cambium_genet_winit_host::{Harness, HostOptions, Init, inert_hooks};
use layout_dom_api::{LayoutDom as _, LocalName, Namespace};
use taproot::Selector;

use super::*;

mod text_rows;

type BoardHarness = Harness<UiState, Logic, UiChild>;

const SHORT_WINDOW: (f32, f32) = (1_100.0, 752.0);

const DEVICE_SCALE: f32 = 2.0;

fn board(window: (f32, f32), fit: bool) -> BoardHarness {
    let mut ui = UiState::new(demo_map());
    ui.camera = (420.0, 140.0);
    ui.scene_board = crate::scene_board::enabled();
    let mut hooks = inert_hooks();
    hooks.key_intercept = Box::new(hooks::key_intercept);
    hooks.focused_text = Box::new(hooks::focused_text);
    let mut harness = Harness::with_hooks_and_options(
        Init {
            state: ui,
            logic: Box::new(board_root) as Logic,
            sheet: board_css(),
            fonts: Vec::new(),
            images: Vec::new(),
        },
        hooks,
        HostOptions {
            fit_design: fit.then_some(DESIGN_SIZE),
            ..Default::default()
        },
    );
    harness.layout_at(window.0, window.1);
    let grid = (1.0, harness.ui_zoom());
    let (logical_w, logical_h) = harness.logical_size();
    harness.update(|ui| {
        ui.set_pixel_grid(grid);
        ui.viewport = ((logical_w - isocosm_views::PANEL_W).max(0.0), logical_h);
    });
    harness.relayout();
    harness
}

fn dom_board_only(what: &str) -> bool {
    if !crate::scene_board::enabled() {
        return false;
    }
    eprintln!(
        "SKIPPED (ISOCOSM_SCENE_BOARD): {what} measures the DOM board's tile box; the \
         scene board's pixel grid is the producer's render scale."
    );
    true
}

fn rect(harness: &BoardHarness, class: &str) -> (f32, f32, f32, f32) {
    harness
        .with_dom(|dom| {
            taproot::matching_classes(dom, &Selector::class(class))
                .first()
                .copied()
        })
        .and_then(|node| harness.painted_rect(node))
        .unwrap_or_else(|| panic!("`{class}` has a laid-out box"))
}

fn whole(device: f32) -> bool {
    (device - device.round()).abs() < 1e-3
}

fn windows_figure(measured: f32, windows: f32, what: &str) {
    if cfg!(windows) {
        assert!((measured - windows).abs() < 0.5, "{what}: {measured}");
    }
}

fn panel_bottom(harness: &BoardHarness) -> f32 {
    let rows = harness.with_dom(|dom| {
        let side = taproot::matching_classes(dom, &Selector::class("side"))
            .first()
            .copied()
            .expect("the panel strip is in the retained tree");
        dom.dom_children(side).collect::<Vec<_>>()
    });
    assert!(!rows.is_empty(), "the panel draws rows at all");
    rows.into_iter()
        .filter_map(|node| harness.painted_rect(node))
        .map(|(_, y, _, h)| y + h)
        .fold(0.0_f32, f32::max)
}

#[test]
fn the_fit_lays_out_at_the_design_rather_than_the_window() {
    let harness = board(SHORT_WINDOW, true);
    let (logical_w, logical_h) = harness.logical_size();
    assert!(
        (harness.ui_zoom() - SHORT_WINDOW.1 / DESIGN_SIZE.1).abs() < 1e-4,
        "the height is the binding axis: {}",
        harness.ui_zoom()
    );
    assert!(
        (logical_h - DESIGN_SIZE.1).abs() < 0.5,
        "the binding axis lands on the design within rounding: {logical_h}"
    );
    assert!(
        logical_w > DESIGN_SIZE.0,
        "the other axis keeps its slack rather than shrinking: {logical_w}"
    );
    let (pane_x, _, pane_w, pane_h) = rect(&harness, "pane");
    assert_eq!(pane_x, isocosm_views::PANEL_W);
    assert!(
        (pane_w - (logical_w - isocosm_views::PANEL_W)).abs() < 0.5
            && (pane_h - logical_h).abs() < 0.5,
        "the pane fills the post-zoom surface: {pane_w}x{pane_h}"
    );
}

#[test]
fn the_fit_makes_a_short_window_lay_out_like_the_design() {
    let fitted = board(SHORT_WINDOW, true);
    let designed = board(DESIGN_SIZE, false);
    for class in ["side", "side-title", "turn-list", "messages", "side-status"] {
        let (fx, fy, fw, fh) = rect(&fitted, class);
        let (dx, dy, dw, dh) = rect(&designed, class);
        assert!(
            (fx - dx).abs() < 0.01
                && (fy - dy).abs() < 0.01
                && (fw - dw).abs() < 0.01
                && (fh - dh).abs() < 0.01,
            "`{class}` lands where the design puts it: \
             ({fx}, {fy}, {fw}, {fh}) vs ({dx}, {dy}, {dw}, {dh})"
        );
    }

    let unfitted = board(SHORT_WINDOW, false);
    assert_eq!(unfitted.ui_zoom(), 1.0);
    let (_, _, _, fitted_side) = rect(&fitted, "side");
    let (_, _, _, unfitted_side) = rect(&unfitted, "side");
    assert!(
        (fitted_side - unfitted_side - (DESIGN_SIZE.1 - SHORT_WINDOW.1)).abs() < 0.5,
        "the fit is worth the whole difference: {fitted_side} vs {unfitted_side}"
    );
}

#[test]
fn the_side_panel_fits_the_design_height() {
    let designed = board(DESIGN_SIZE, false);
    assert_eq!(designed.ui_zoom(), 1.0, "the plan's figure is a zoom-1 one");
    let needed = panel_bottom(&designed);
    assert!(
        needed <= 800.0,
        "the panel's last painted row ends at or above 800 on the demo skirmish: {needed}"
    );

    let fitted = board(SHORT_WINDOW, true);
    let surface = fitted.logical_size().1;
    let bottom = panel_bottom(&fitted) + 14.0;
    assert!(
        bottom <= surface,
        "and the fit puts the whole column, padding and all, on screen: \
         {bottom} of {surface}"
    );
}

#[test]
fn rounding_lands_the_board_on_whole_device_pixels() {
    if dom_board_only("rounding_lands_the_board_on_whole_device_pixels") {
        return;
    }
    let mut harness = board(SHORT_WINDOW, true);
    let grid = (DEVICE_SCALE, harness.ui_zoom());
    harness.update(|ui| ui.set_pixel_grid(grid));
    harness.relayout();

    let device = |css: f32| css * grid.0 * grid.1;
    let (_, _, tile_w, tile_h) = rect(&harness, "tile");
    let geo = harness.state().geo;
    assert!(
        (tile_w - geo.tile_w).abs() < 1e-3 && (tile_h - geo.tile_h).abs() < 1e-3,
        "the emitted box is the scaled projection: {tile_w}x{tile_h} vs {geo:?}"
    );
    assert!(
        whole(device(tile_w)) && whole(device(tile_h)),
        "a tile is a whole number of device pixels: {}x{}",
        device(tile_w),
        device(tile_h)
    );
    assert!(
        whole(device(geo.elev_step)),
        "and so is the elevation step: {}",
        device(geo.elev_step)
    );

    harness.update(|ui| ui.toggle_integer_pixel_rounding());
    harness.relayout();
    let (_, _, raw_w, raw_h) = rect(&harness, "tile");
    assert_eq!(harness.state().board_scale, 1.0);
    assert_eq!(
        (raw_w, raw_h),
        (32.0, 16.0),
        "rounding off is the sheet's own geometry"
    );
    assert!(
        !whole(device(raw_w)) && !whole(device(raw_h)),
        "and at this zoom it lands between device pixels: {}x{}",
        device(raw_w),
        device(raw_h)
    );
}

#[test]
fn the_pixel_grid_is_inert_at_zoom_one() {
    let mut harness = board(SHORT_WINDOW, true);
    for scale in [1.0, 1.25, 1.5, 2.0, 3.0] {
        harness.update(|ui| ui.set_pixel_grid((scale, 1.0)));
        assert_eq!(
            harness.state().board_scale,
            1.0,
            "device scale {scale} at zoom 1 needs no board scale"
        );
        assert_eq!(harness.state().geo, isocosm_core::IsoGeometry::default());
    }
    assert_eq!(
        isocosm_views::BOARD_UNIT,
        isocosm_core::IsoGeometry::default().elev_step
    );
}

#[test]
fn the_panel_toggle_relayouts_the_board() {
    if dom_board_only("the_panel_toggle_relayouts_the_board") {
        return;
    }
    let mut harness = board(SHORT_WINDOW, true);
    assert!(harness.state().integer_pixel_rounding, "on by default");
    let (_, _, rounded_w, _) = rect(&harness, "tile");
    assert!(
        (rounded_w - 32.0).abs() > 0.1,
        "the fit is fractional here, so rounding really is doing something: {rounded_w}"
    );

    assert!(
        harness.click_on(&Selector::class("px-grid")),
        "the Map section carries the toggle"
    );
    harness.relayout();
    assert!(!harness.state().integer_pixel_rounding);
    let (_, _, raw_w, _) = rect(&harness, "tile");
    assert_eq!(
        raw_w, 32.0,
        "off, the board is back to the sheet's geometry"
    );

    assert!(harness.click_on(&Selector::class("px-grid")));
    harness.relayout();
    assert!(harness.state().integer_pixel_rounding);
    let (_, _, again_w, _) = rect(&harness, "tile");
    assert_eq!(again_w, rounded_w, "and back on again is where it started");
}

#[test]
fn a_click_still_lands_on_the_tile_under_it_at_a_fractional_zoom() {
    if dom_board_only("a_click_still_lands_on_the_tile_under_it_at_a_fractional_zoom") {
        return;
    }
    let mut harness = board(SHORT_WINDOW, true);
    assert!(
        harness.state().board_scale != 1.0,
        "the board really is scaled here"
    );
    let (board_x, board_y, _, _) = rect(&harness, "board");
    let (sx, sy) = harness.state().geo.tile_to_screen((2, 2), 0);
    let (x, y) = (board_x + sx, board_y + sy);

    let class_at = |harness: &mut BoardHarness| {
        harness.move_to(x, y);
        let hit = harness
            .hit()
            .expect("something is painted under the pointer");
        harness
            .with_dom(|dom| {
                dom.attribute(hit, &Namespace::from(""), &LocalName::from("class"))
                    .map(str::to_owned)
            })
            .unwrap_or_default()
    };
    assert!(class_at(&mut harness).starts_with("tile "));
    harness.click_at(x, y);
    harness.relayout();
    let selected = harness
        .state()
        .selected
        .expect("a click on the scaled board selects a tile");
    assert!(
        harness.state().map.ground.in_bounds(selected.0, selected.1),
        "the selected tile is a real board tile: {selected:?}"
    );
    assert!(
        class_at(&mut harness).contains("tile-selected"),
        "the tile under the pointer is the one that got selected"
    );
}

fn composing_a_whisper(window: (f32, f32)) -> BoardHarness {
    let mut harness = board(window, false);
    harness.update(|ui| {
        ui.start_compose();
        ui.whisper_draft.insert_str("meet me at the gate");
    });
    harness.relayout();
    harness
}

fn collapse_turns(harness: &mut BoardHarness) {
    assert!(
        harness.click_on(&Selector::class("disclosure-trigger")),
        "the Turns trigger is painted and hittable"
    );
    assert!(
        !harness.state().turns_disclosure.expanded,
        "and the click reached the application's own toggle"
    );
}

#[test]
fn collapsing_turns_takes_the_section_off_the_panel() {
    let mut harness = board(DESIGN_SIZE, false);
    assert_eq!(harness.ui_zoom(), 1.0, "the plan's figure is a zoom-1 one");
    let expanded = panel_bottom(&harness);
    windows_figure(
        expanded,
        768.0,
        "expanded is the rounded line boxes' figure",
    );

    collapse_turns(&mut harness);
    let collapsed = panel_bottom(&harness);
    windows_figure(collapsed, 533.0, "collapsed drops the whole section");
    assert!(collapsed < expanded, "{collapsed} vs {expanded}");

    let panel = harness
        .with_dom(|dom| {
            taproot::matching_classes(dom, &Selector::class("disclosure-panel"))
                .first()
                .copied()
        })
        .expect("the panel is still in the retained tree, marked hidden");
    assert_eq!(
        harness.painted_rect(panel),
        None,
        "a hidden panel generates no box, so it cannot hold the column open"
    );

    assert!(harness.click_on(&Selector::class("disclosure-trigger")));
    assert!(harness.state().turns_disclosure.expanded);
    let reopened = panel_bottom(&harness);
    assert!(
        (reopened - expanded).abs() < 0.01,
        "reopening restores the panel exactly: {reopened} vs {expanded}"
    );
}

#[test]
fn a_turn_row_inside_the_disclosure_still_selects_its_token() {
    let mut harness = board(DESIGN_SIZE, false);
    let first = harness
        .state()
        .map
        .tokens
        .first()
        .expect("the demo skirmish stands tokens")
        .id;
    assert!(harness.state().selected_token.is_none());

    assert!(
        harness.click_on(&Selector::class("turn-label")),
        "the first turn row is painted inside the open panel"
    );
    assert_eq!(
        harness.state().selected_token,
        Some(first),
        "a row inside the disclosure panel reached `UiState::select_token`"
    );

    collapse_turns(&mut harness);
    assert!(
        !harness.click_on(&Selector::class("turn-label")),
        "collapsed, the row has no box to resolve, so nothing is clickable"
    );
}

#[test]
fn collapsing_turns_brings_the_transient_states_inside_the_design() {
    let mut composing = composing_a_whisper(DESIGN_SIZE);
    let open = panel_bottom(&composing);
    windows_figure(open, 788.0, "composing fits the design expanded");
    collapse_turns(&mut composing);
    let shut = panel_bottom(&composing);
    windows_figure(
        shut,
        553.0,
        "and collapsed it is well inside the 800 target",
    );
    assert!(
        open <= DESIGN_SIZE.1 && shut <= 800.0,
        "composing: {open} / {shut}"
    );
    let freed = open - shut;

    let mut picking = board(DESIGN_SIZE, false);
    picking.update(|ui| ui.action_pick = Some((TokenId(1), "attack".to_owned())));
    picking.relayout();
    assert!(picking.state().picking_target());
    let open = panel_bottom(&picking);
    windows_figure(open, 802.0, "a target pick fits the design expanded");
    collapse_turns(&mut picking);
    let shut = panel_bottom(&picking);
    windows_figure(shut, 567.0, "and collapsed it is inside as well");
    assert!(
        open <= DESIGN_SIZE.1 && shut <= 800.0,
        "a target pick: {open} / {shut}"
    );
    let picked = open - shut;
    assert!(
        (picked - freed).abs() < 0.5,
        "one section either way: {picked} vs {freed}"
    );
}
