mod disclosed_board;

use cambium_genet_winit_host::{Harness, Init, KeyPress, NamedKey, inert_hooks};
use isocosm_core::{TileCoord, TokenId};
use layout_dom_api::{LayoutDom as _, LocalName, Namespace};
use taproot::Selector;

use super::*;

type BoardHarness = Harness<UiState, Logic, UiChild>;

const WINDOW: (f32, f32) = (1_100.0, 820.0);

fn board() -> BoardHarness {
    let mut ui = UiState::new(demo_map());
    ui.camera = (420.0, 140.0);
    ui.viewport = (WINDOW.0 - isocosm_views::PANEL_W, WINDOW.1);
    ui.scene_board = crate::scene_board::enabled();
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
    harness
}

fn board_origin(harness: &BoardHarness) -> (f32, f32) {
    let node = harness
        .with_dom(|dom| {
            taproot::matching_classes(dom, &Selector::class("board"))
                .first()
                .copied()
        })
        .expect("the board container is in the retained tree");
    let (x, y, _, _) = harness
        .painted_rect(node)
        .expect("the board container has a laid-out box");
    (x, y)
}

fn tile_point(harness: &BoardHarness, at: TileCoord) -> (f32, f32) {
    let (ox, oy) = board_origin(harness);
    let ui = harness.state();
    let elevation = *ui
        .map
        .elevation
        .get(at.0.max(0) as u32, at.1.max(0) as u32)
        .unwrap_or(&0) as i32;
    let (sx, sy) = ui.geo.tile_to_screen(at, elevation);
    let (ox, oy) = if ui.scene_board {
        (ox + ui.camera.0, oy + ui.camera.1)
    } else {
        (ox, oy)
    };
    (ox + sx, oy + sy)
}

fn dom_board_only(what: &str) -> bool {
    if !crate::scene_board::enabled() {
        return false;
    }
    eprintln!(
        "SKIPPED (ISOCOSM_SCENE_BOARD): {what} is the DOM board's receipt; \
         `scene_routing` is the scene arm's."
    );
    true
}

fn class_at(harness: &mut BoardHarness, x: f32, y: f32) -> String {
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
}

#[test]
fn a_click_on_a_tile_selects_it() {
    if dom_board_only("a_click_on_a_tile_selects_it") {
        return;
    }
    let mut harness = board();
    let (x, y) = tile_point(&harness, (2, 2));
    assert!(class_at(&mut harness, x, y).starts_with("tile "));
    assert!(harness.state().selected.is_none());

    harness.click_at(x, y);
    harness.relayout();

    let selected = harness
        .state()
        .selected
        .expect("a click on the board selects a tile");
    assert!(
        harness.state().map.ground.in_bounds(selected.0, selected.1),
        "the selected tile is a real board tile: {selected:?}"
    );
    assert!(
        class_at(&mut harness, x, y).contains("tile-selected"),
        "the tile under the pointer is the one that got selected"
    );
}

#[test]
fn a_right_click_on_a_token_opens_its_menu() {
    if dom_board_only("a_right_click_on_a_token_opens_its_menu") {
        return;
    }
    let mut harness = board();
    let knight = harness
        .state()
        .map
        .token(TokenId(1))
        .expect("the demo skirmish stands a knight")
        .at;
    let (x, y) = tile_point(&harness, knight);
    assert!(harness.state().context_menu.is_none());
    harness.right_click_at(x, y);
    let (id, _) = harness
        .state()
        .context_menu
        .expect("a right press on a token opens its menu");
    assert_eq!(id, TokenId(1));
    assert_eq!(harness.state().selected_token, Some(TokenId(1)));

    assert!(harness.click_on(&Selector::class("command-item")));
    assert_eq!(
        harness.state().open_sheet,
        Some(TokenId(1)),
        "a press on a row activates it rather than dismissing the menu"
    );
    assert!(harness.state().context_menu.is_none(), "and then closes it");
}

#[test]
fn a_wheel_notch_over_the_board_pans_it() {
    let mut harness = board();
    let (x, y) = tile_point(&harness, (8, 12));
    harness.move_to(x, y);
    let before = harness.state().camera;
    let tile_h = harness.state().geo.tile_h;
    harness.wheel(0.0, isocosm_views::WHEEL_NOTCH_PX);
    let after = harness.state().camera;
    assert_eq!(after.0, before.0, "a vertical notch does not pan sideways");
    assert!(
        (after.1 - (before.1 - tile_h)).abs() < 0.01,
        "one notch pans one tile height: {before:?} -> {after:?}"
    );
    assert_eq!(
        harness.element_scroll_total(),
        0.0,
        "the pane consumed the notch, so nothing scrolled behind it"
    );
}

#[test]
fn escape_cancels_a_target_pick() {
    let mut harness = board();
    harness.update(|ui| ui.action_pick = Some((TokenId(1), "attack".to_owned())));
    assert!(harness.state().picking_target());
    harness.press_key(&KeyPress::named(NamedKey::Escape));
    assert!(
        !harness.state().picking_target(),
        "the key intercept consumed Escape and cleared the pick"
    );
}

#[test]
fn the_board_screen_lays_out_where_the_gestures_expect() {
    let harness = board();
    let rect = |class: &str| {
        harness
            .with_dom(|dom| {
                taproot::matching_classes(dom, &Selector::class(class))
                    .first()
                    .copied()
            })
            .and_then(|node| harness.painted_rect(node))
            .unwrap_or_else(|| panic!("`{class}` has a laid-out box"))
    };
    let (app_x, app_y, app_w, _) = rect("app");
    assert_eq!((app_x, app_y, app_w), (0.0, 0.0, 1_100.0));
    let (side_x, _, side_w, _) = rect("side");
    assert_eq!(
        (side_x, side_w),
        (0.0, isocosm_views::PANEL_W),
        "the panel strip is exactly PANEL_W wide, which is what sizes the board viewport"
    );
    let (pane_x, _, pane_w, _) = rect("pane");
    assert_eq!(
        (pane_x, pane_w),
        (isocosm_views::PANEL_W, 1_100.0 - isocosm_views::PANEL_W),
        "the pane takes the rest, so pane-local coordinates start at the panel's edge"
    );
    if harness.state().scene_board {
        let (_, _, leaf_w, leaf_h) = rect("scene-board");
        assert_eq!(
            (leaf_w, leaf_h),
            harness.state().viewport,
            "the scene leaf is the pane, which is what makes pane-local pixels \
             the image's own"
        );
    } else {
        let (_, _, tile_w, tile_h) = rect("tile");
        let geo = &harness.state().geo;
        assert_eq!((tile_w, tile_h), (geo.tile_w, geo.tile_h));
    }
}

#[test]
fn typing_a_whisper_reaches_the_field_and_enter_sends_it() {
    let mut harness = board();
    harness.update(|ui| ui.whisper_target = Some("alice".to_owned()));
    harness.key_char("w");
    assert!(harness.state().composing, "`w` opens the composer");
    assert!(
        hooks::focused_text(harness.runner()).is_some(),
        "opening the lane put the caret in its field"
    );
    assert_focused_field_is_drawn(&harness, "the whisper composer");

    for c in ["h", "e", "y"] {
        harness.key_char(c);
    }
    assert_eq!(
        harness.state().whisper_draft.text(),
        "hey",
        "the letters went to the field, not to a verb"
    );

    harness.press_key(&KeyPress::named(NamedKey::Enter));
    assert!(!harness.state().composing);
    assert_eq!(harness.state().messages, vec!["to alice: hey".to_owned()]);
    assert_eq!(
        harness.state().whisper_outbox,
        vec![("alice".to_owned(), "hey".to_owned())]
    );
}

#[test]
fn typing_a_character_name_reaches_the_creation_field() {
    let mut harness = board();
    harness.update(|ui| ui.open_character());
    assert!(harness.state().character_open);
    assert!(
        hooks::focused_text(harness.runner()).is_some(),
        "opening character creation put the caret in its name field"
    );
    assert_focused_field_is_drawn(&harness, "the character name field");

    for c in ["w", "i", "n"] {
        harness.key_char(c);
    }

    assert_eq!(harness.state().character_name.text(), "win");
    assert!(
        !harness.state().composing,
        "w belonged to the name field, not the whisper shortcut"
    );

    assert!(
        harness.click_on(&Selector::class("character-owner")),
        "the optional owner field has a live hit box"
    );
    assert!(
        hooks::focused_text(harness.runner()).is_some(),
        "clicking owner moved the host text focus"
    );
    for c in ["m", "i", "r", "a"] {
        harness.key_char(c);
    }
    assert_eq!(harness.state().character_owner.text(), "mira");
}

#[test]
fn typing_in_the_compendium_filters_its_index() {
    let mut harness = board();
    harness.update(|ui| {
        ui.bestiary = crate::catalog::bestiary_of();
        ui.open_compendium();
    });
    harness.relayout();

    let query = "gob";
    let expected = harness
        .state()
        .bestiary
        .iter()
        .filter(|m| m.name.to_lowercase().contains(query))
        .count();
    assert!(expected > 0, "the SRD bestiary stands something goblin-ish");
    let before = index_rows(&harness);
    assert!(before > expected, "the unfiltered index is longer");
    assert_focused_field_is_drawn(&harness, "the compendium filter");

    for c in ["g", "o", "b"] {
        harness.key_char(c);
    }
    assert_eq!(harness.state().compendium_search.text(), query);
    assert_eq!(
        index_rows(&harness),
        expected,
        "the index shows exactly the matches"
    );
}

fn index_rows(harness: &BoardHarness) -> usize {
    harness.with_dom(|dom| taproot::matching_classes(dom, &Selector::class("compendium-link")).len())
}

fn assert_focused_field_is_drawn(harness: &BoardHarness, lane: &str) {
    let node = hooks::focused_text(harness.runner())
        .unwrap_or_else(|| panic!("{lane} holds the caret"))
        .node;
    let (_, _, width, height) = harness
        .painted_rect(node)
        .unwrap_or_else(|| panic!("{lane}'s field has a laid-out box"));
    assert!(
        width > 0.0 && height > 0.0,
        "{lane}'s field is drawn, not collapsed: {width}x{height}"
    );
}

fn open_token_menu(harness: &mut BoardHarness, x: f32, y: f32) {
    if harness.state().scene_board {
        harness
            .update(move |ui| ui.open_context_menu(TokenId(1), (x - isocosm_views::PANEL_W, y)));
        harness.relayout();
    } else {
        harness.right_click_at(x, y);
    }
}

#[test]
fn a_press_outside_the_token_menu_closes_it() {
    let mut harness = board();
    let knight = harness
        .state()
        .map
        .token(TokenId(1))
        .expect("the demo skirmish stands a knight")
        .at;
    let (x, y) = tile_point(&harness, knight);

    open_token_menu(&mut harness, x, y);
    assert!(harness.state().context_menu.is_some());
    let (panel_x, panel_y) = harness
        .resolve(&Selector::class("side-title"))
        .expect("the panel strip has a title");
    assert!(
        panel_x < isocosm_views::PANEL_W,
        "that point really is on the panel, not the pane"
    );
    harness.press_at(panel_x, panel_y);
    harness.relayout();
    assert!(
        harness.state().context_menu.is_none(),
        "a press on the side panel dismisses the menu"
    );

    open_token_menu(&mut harness, x, y);
    assert!(harness.state().context_menu.is_some());
    harness.press_key(&KeyPress::named(NamedKey::Escape));
    assert!(
        harness.state().context_menu.is_none(),
        "Escape dismisses the menu"
    );
}

#[test]
fn a_press_inside_an_overlay_does_not_reach_the_board() {
    if dom_board_only("a_press_inside_an_overlay_does_not_reach_the_board") {
        return;
    }
    let mut harness = board();
    harness.update(|ui| {
        ui.mode = isocosm_views::EditMode::PaintGround;
        ui.open_compendium();
    });
    harness.relayout();
    let (x, y) = harness
        .resolve(&Selector::class("compendium"))
        .expect("the compendium panel has a laid-out box");
    let pane = (x - isocosm_views::PANEL_W, y);
    assert!(
        harness.state().tile_at(pane).is_some(),
        "the point sits over the board as well as over the panel"
    );

    harness.press_at(x, y);
    assert!(
        harness.state().drag_tile.is_none(),
        "the overlay took the press; `board_press` never ran"
    );
    harness.release_at(x, y);

    harness.update(|ui| ui.close_compendium());
    harness.relayout();
    harness.press_at(x, y);
    assert_eq!(
        harness.state().drag_tile,
        harness.state().tile_at(pane),
        "with nothing over it, the press paints the tile beneath"
    );
}
