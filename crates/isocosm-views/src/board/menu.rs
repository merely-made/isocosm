use super::*;

enum TokenMenuAction {
    Sheet,
    Look,
    EndTurn,
    Emote(String),
    ClearCondition(String),
    Remove,
    Close,
}

fn token_menu(
    ui: &UiState,
    id: isocosm_core::TokenId,
) -> (Vec<CommandItem>, Vec<TokenMenuAction>) {
    let mut items = Vec::new();
    let mut actions = Vec::new();

    items.push(CommandItem::new("Sheet").with_id("sheet"));
    actions.push(TokenMenuAction::Sheet);

    let end_turn = CommandItem::new("End turn").with_id("end-turn");
    items.push(match ui.turns.active() {
        Some(active) if active == id => end_turn,
        Some(_) => end_turn.disabled_because("it is not this token's turn"),
        None => end_turn.disabled_because("no turn order"),
    });
    actions.push(TokenMenuAction::EndTurn);

    let look = CommandItem::new("Appearance").with_id("look");
    let may = ui.map.token(id).is_some_and(|token| ui.may_edit_look(token));
    items.push(if may { look } else { look.disabled_because("not your token") });
    actions.push(TokenMenuAction::Look);

    for (beat, label) in &ui.emotes {
        items.push(CommandItem::new(label.clone()).with_id(format!("emote-{beat}")));
        actions.push(TokenMenuAction::Emote(beat.clone()));
    }

    if let Some(set) = ui.map.conditions.get(&id) {
        for (name, value) in set {
            let label = if *value > 1 {
                format!("Clear: {name} {value}")
            } else {
                format!("Clear: {name}")
            };
            items.push(CommandItem::new(label).with_id(format!("clear-{name}")));
            actions.push(TokenMenuAction::ClearCondition(name.clone()));
        }
    }

    items.push(CommandItem::new("Remove").with_id("remove"));
    actions.push(TokenMenuAction::Remove);
    items.push(CommandItem::new("Close").with_id("close"));
    actions.push(TokenMenuAction::Close);

    (items, actions)
}

pub(super) fn context_menu_overlay(ui: &UiState) -> Option<UiChild> {
    let (id, (mx, my)) = ui.context_menu?;
    ui.map.token(id)?;
    let (items, actions) = token_menu(ui, id);
    let (mx, my) = (mx + PANEL_W, my);
    let (pane_w, pane_h) = ui.viewport;
    let surface = OverlaySurface::new(
        (0.0, 0.0, 0.0, 0.0),
        (0.0, 0.0),
        (0.0, 0.0, pane_w + PANEL_W, pane_h),
    )
    .with_placement(Placement::Below)
    .with_role(OverlayRole::Region)
    .with_label("Token actions");
    let menu = map_action(
        lens(
            move |cmd: &mut CommandState| command_menu(cmd, &items, mx, my),
            |ui: &mut UiState| &mut ui.context_menu_state,
        ),
        move |ui: &mut UiState, event: CommandEvent| {
            if let CommandEvent::Activate(path) = event {
                if let Some(action) = path.first().and_then(|i| actions.get(*i)) {
                    match action {
                        TokenMenuAction::Sheet => ui.open_or_bind_sheet(),
                        TokenMenuAction::Look => ui.open_look(id),
                        TokenMenuAction::EndTurn => ui.end_turn(),
                        TokenMenuAction::Emote(beat) => ui.emote(id, beat),
                        TokenMenuAction::ClearCondition(name) => {
                            ui.clear_condition_request = Some((id, name.clone()));
                        },
                        TokenMenuAction::Remove => ui.remove_token(id),
                        TokenMenuAction::Close => {},
                    }
                }
            }
            ui.close_context_menu();
        },
    );
    Some(Box::new(overlay_surface(
        &surface,
        menu,
        |ui: &mut UiState, _reason: OverlayDismiss| ui.close_context_menu(),
    )))
}
#[cfg(test)]
mod token_menu_tests {
    use super::*;
    use isocosm_core::{MapDocument, TokenId};

    fn ui_with_token() -> UiState {
        let mut map = MapDocument::new("t", 4, 4);
        map.intern_tile_kind("grass");
        map.tokens.push(Token {
            id: TokenId(1),
            at: (1, 1),
            facing: isocosm_core::Facing::South,
            sprite: "knight".to_owned(),
            owner: None,
        });
        UiState::new(map)
    }

    #[test]
    fn every_row_has_exactly_one_action() {
        let mut ui = ui_with_token();
        ui.emotes = vec![("cheer".to_owned(), "Cheer".to_owned())];
        ui.map
            .conditions
            .entry(TokenId(1))
            .or_default()
            .insert("frightened".to_owned(), 2);

        let (items, actions) = token_menu(&ui, TokenId(1));
        assert_eq!(items.len(), actions.len());
        assert_eq!(items.len(), 7);
        assert!(
            items.iter().any(|i| i.label == "Clear: frightened 2"),
            "a graded condition names its magnitude: {:?}",
            items.iter().map(|i| &i.label).collect::<Vec<_>>()
        );
    }

    #[test]
    fn end_turn_says_why_it_is_unavailable() {
        let mut ui = ui_with_token();

        let (items, _) = token_menu(&ui, TokenId(1));
        let end = &items[1];
        assert!(end.disabled, "no turn order: nothing to end");
        assert_eq!(end.disabled_reason.as_deref(), Some("no turn order"));

        ui.turns.add(TokenId(2));
        let (items, _) = token_menu(&ui, TokenId(1));
        assert_eq!(
            items[1].disabled_reason.as_deref(),
            Some("it is not this token's turn")
        );

        ui.turns = isocosm_core::TurnList::new();
        ui.turns.add(TokenId(1));
        let (items, _) = token_menu(&ui, TokenId(1));
        assert!(!items[1].disabled, "a token may end its own turn");
    }
}
