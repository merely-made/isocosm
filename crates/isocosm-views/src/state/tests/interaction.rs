use super::*;

#[test]
fn paint_undo_redo_round_trip() {
    let mut ui = UiState::new(demo_map());
    let pristine = ui.map.clone();
    ui.mode = EditMode::PaintGround;
    ui.brush = TileKindId(2);
    ui.click_tile((3, 3));
    ui.click_tile((4, 3));
    let painted = ui.map.clone();
    assert_ne!(painted, pristine);
    ui.undo();
    ui.undo();
    assert_eq!(ui.map, pristine);
    ui.redo();
    ui.redo();
    assert_eq!(ui.map, painted);
}

#[test]
fn play_move_respects_turn_gate_and_sets_facing() {
    use isocosm_core::TokenId;
    let mut ui = UiState::new(demo_map());
    ui.mode = EditMode::Play;
    ui.select_token(TokenId(1));
    assert!(ui.may_move(TokenId(1)));
    assert!(!ui.reach.is_empty());
    ui.click_tile((12, 14));
    let t = ui.map.token(TokenId(1)).unwrap();
    assert_eq!(t.at, (12, 14));
    assert_eq!(t.facing, isocosm_core::Facing::East);
    ui.toggle_turn(TokenId(1));
    ui.toggle_turn(TokenId(2));
    assert!(ui.may_move(TokenId(1)));
    assert!(!ui.may_move(TokenId(2)));
    ui.select_token(TokenId(2));
    assert!(ui.reach.is_empty(), "waiting token gets no reach");
    let before = ui.map.token(TokenId(2)).unwrap().at;
    ui.click_tile((before.0 + 1, before.1));
    assert_eq!(ui.map.token(TokenId(2)).unwrap().at, before);
    ui.end_turn();
    assert!(ui.may_move(TokenId(2)));
    ui.select_token(TokenId(1));
    assert!(!ui.may_move(TokenId(1)) || ui.turns.active() == Some(TokenId(1)));
}

#[test]
fn ending_a_turn_refreshes_the_incoming_token_per_turn_counters() {
    use isocosm_core::TokenId;
    let mut ui = UiState::new(demo_map());
    ui.toggle_turn(TokenId(1));
    ui.toggle_turn(TokenId(2));
    assert_eq!(ui.turns.active(), Some(TokenId(1)));
    ui.map.bump_turn_counter(TokenId(1), "actions_spent", 2);

    ui.end_turn();
    assert_eq!(ui.turns.active(), Some(TokenId(2)));
    assert_eq!(ui.map.turn_counter(TokenId(1), "actions_spent"), 2);

    ui.end_turn();
    assert_eq!(ui.turns.active(), Some(TokenId(1)));
    assert_eq!(ui.map.turn_counter(TokenId(1), "actions_spent"), 0);
}

#[test]
fn drag_move_relocates_a_token_and_is_undoable() {
    use isocosm_core::TokenId;
    let mut ui = UiState::new(demo_map());
    let start = ui.map.token(TokenId(1)).unwrap().at;
    ui.drag_move_token(TokenId(1), (5, 5));
    assert_eq!(ui.map.token(TokenId(1)).unwrap().at, (5, 5));
    ui.drag_move_token(TokenId(1), (15, 8));
    ui.drag_move_token(TokenId(1), (999, 999));
    assert_eq!(ui.map.token(TokenId(1)).unwrap().at, (5, 5));
    ui.undo();
    assert_eq!(ui.map.token(TokenId(1)).unwrap().at, start);
}

#[test]
fn drag_move_routes_out_in_remote_mode() {
    use isocosm_core::TokenId;
    let mut ui = UiState::new(demo_map());
    ui.net_mode = NetMode::Remote;
    let before = ui.map.token(TokenId(1)).unwrap().at;
    ui.drag_move_token(TokenId(1), (5, 5));
    assert_eq!(ui.map.token(TokenId(1)).unwrap().at, before);
    assert_eq!(ui.net_outbox.len(), 1);
}

#[test]
fn a_press_grabs_a_token_in_select_mode_only() {
    use crate::scene::BoardPick;
    use isocosm_core::TokenId;
    let mut ui = UiState::new(demo_map());
    let (sx, sy) = ui.geo.tile_to_screen((10, 14), 0);
    let on_token = (sx + ui.camera.0, sy + ui.camera.1);
    assert_eq!(ui.mode, EditMode::Select);
    assert_eq!(ui.board_at(on_token), Some(BoardPick::Token(TokenId(1))));
    ui.board_press(on_token);
    assert_eq!(ui.drag_token, Some(TokenId(1)));
    let (ex, ey) = ui.geo.tile_to_screen((0, 0), 0);
    assert!(matches!(
        ui.board_at((ex, ey)),
        Some(BoardPick::Tile { .. })
    ));
    ui.board_press((ex, ey));
    assert_eq!(ui.drag_token, None);
    ui.mode = EditMode::Play;
    ui.board_press(on_token);
    assert_eq!(ui.drag_token, None);
}

#[test]
fn context_menu_opens_selects_and_removes() {
    use isocosm_core::TokenId;
    let mut ui = UiState::new(demo_map());
    let n = ui.map.tokens.len();
    ui.open_context_menu(TokenId(1), (50.0, 60.0));
    assert_eq!(ui.context_menu, Some((TokenId(1), (50.0, 60.0))));
    assert_eq!(ui.selected_token, Some(TokenId(1)), "right-click selects");
    ui.close_context_menu();
    assert!(ui.context_menu.is_none());
    ui.turns.add(TokenId(1));
    ui.open_context_menu(TokenId(1), (0.0, 0.0));
    ui.remove_token(TokenId(1));
    assert_eq!(ui.map.tokens.len(), n - 1);
    assert!(ui.map.token(TokenId(1)).is_none());
    assert!(!ui.turns.contains(TokenId(1)));
    assert!(ui.selected_token.is_none());
    assert!(ui.context_menu.is_none());
}

#[test]
fn token_mode_places_and_removes() {
    let mut ui = UiState::new(demo_map());
    ui.mode = EditMode::Token;
    let n = ui.map.tokens.len();
    ui.click_tile((2, 2));
    assert_eq!(ui.map.tokens.len(), n + 1);
    let placed = ui.token_at((2, 2)).unwrap();
    assert!(placed.0 > 2, "fresh id past the demo tokens");
    ui.click_tile((2, 2));
    assert_eq!(ui.map.tokens.len(), n);
    ui.undo();
    assert_eq!(ui.map.tokens.len(), n + 1);
    assert_eq!(ui.token_at((2, 2)), Some(placed));
}

#[test]
fn fill_is_one_undo_step() {
    let mut ui = UiState::new(demo_map());
    let pristine = ui.map.clone();
    ui.mode = EditMode::Fill;
    ui.brush = TileKindId(3);
    ui.click_tile((0, 0));
    assert_ne!(ui.map, pristine);
    ui.undo();
    assert_eq!(ui.map, pristine);
}
