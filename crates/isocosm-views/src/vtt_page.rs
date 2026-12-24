use cambium::{TextInput, caret_text_field, clickable, el, lens, text};

use crate::board::UiChild;
use crate::state::{UiState, VttCardView, VttProjectionView};

mod board;
mod drafts;
pub(crate) use board::CSS as BOARD_CSS;

pub(crate) const CSS: &str = r#"
.vtt-page { position: absolute; left: 232px; top: 36px; width: 480px; max-height: 78%; overflow-y: auto; background-color: #1b1e27; border: 1px solid #2c3347; border-radius: 4px; padding: 10px 10px 12px; box-shadow: 0 8px 28px rgba(0,0,0,0.55); }
.vtt-family .vtt-page { left: 16px; top: 16px; }
.vtt-tabs { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 8px; }
.vtt-tab { font-size: 12px; color: #aeb8cf; background-color: #232734; padding: 4px 8px; border-radius: 3px; cursor: pointer; }
.vtt-tab-selected { color: #fff; background-color: #31527a; }
.vtt-card { padding: 8px; margin: 6px 0; border: 1px solid #343c52; border-radius: 3px; background-color: #151923; }
.vtt-card-title { font-size: 14px; font-weight: bold; color: #e8ebf2; margin-bottom: 5px; }
.vtt-value { font-size: 12px; color: #cfd3dd; margin: 2px 0; }
.vtt-badge { display: inline-block; color: #d6b36a; font-size: 11px; margin-right: 6px; }
.vtt-item-appearance { display: inline-block; width: 68px; height: 44px; background-position: center; background-repeat: no-repeat; background-size: contain; image-rendering: pixelated; }
.vtt-actions { display: flex; flex-wrap: wrap; gap: 5px; margin-top: 7px; }
.vtt-action { display: inline-block; background-color: #2c6e49; color: #eaffea; padding: 5px 9px; border-radius: 3px; cursor: pointer; font-size: 12px; }
.vtt-action-help { color: #8a90a0; font-size: 11px; margin-top: 3px; }
.vtt-status { color: #9fd48a; font-size: 12px; margin-top: 10px; min-height: 14px; }
.vtt-payload { display: flex; align-items: center; min-height: 28px; padding: 4px 8px; margin: 8px 0; background-color: #232734; border: 1px solid #343c52; }
.vtt-payload [role="textbox"] { flex: 1; color: #e8ebf2; background-color: transparent; border: 0; font-size: 12px; }
"#;

fn tab(ui: &UiState, projection: &VttProjectionView) -> UiChild {
    let id = projection.id.clone();
    let class = if id == ui.vtt_selected_projection {
        "vtt-tab vtt-tab-selected"
    } else {
        "vtt-tab"
    };
    Box::new(clickable(
        el("div", text(projection.label.clone())).attr("class", class),
        move |ui: &mut UiState, _| ui.select_vtt_projection(&id),
    ))
}

const ITEM_APPEARANCE: &str = "Item appearance";
const ITEM_BAKE: isometer_mesh::bake::BakeParams = isometer_mesh::bake::BakeParams {
    half_w: 4,
    cube_h: 4,
    facings: 4,
    margin: 1,
};

#[derive(serde::Deserialize)]
struct ItemAppearance {
    pack: isocosm_campaign::PackPin,
    template: String,
    seed: u64,
}

fn item_appearance(ui: &UiState, json: &str) -> Option<UiChild> {
    let appearance: ItemAppearance = serde_json::from_str(json).ok()?;
    let item = crate::appearance::ItemLook {
        template: appearance.template,
        hand: "other".into(),
        seed: appearance.seed,
        ..Default::default()
    };
    let uri = ui.appearance_bakes.campaign_item_uri(&ui.appearance, &appearance.pack, &item, &ITEM_BAKE)?;
    Some(Box::new(el("span", ())
        .attr("class", "vtt-item-appearance")
        .attr("aria-hidden", "true")
        .attr("style", format!("background-image: url(\"{uri}\");"))))
}

fn card(ui: &UiState, view: &VttProjectionView, item: &VttCardView) -> UiChild {
    let is_board = board::is_board(view, item);
    let cut = (view.epoch, view.revision);
    let mut children: Vec<UiChild> = vec![Box::new(
        el("div", text(item.title.clone())).attr("class", "vtt-card-title"),
    )];
    children.extend(
        item.badges
            .iter()
            .filter(|badge| !(is_board && *badge == board::BADGE))
            .map(|badge| {
                Box::new(el("span", text(badge.clone())).attr("class", "vtt-badge")) as UiChild
            }),
    );
    children.extend(
        item.values
            .iter()
            .filter(|value| !(is_board && matches!(value.label.as_str(), board::VALUE | isocosm_core::encounter_board::HUNK_VALUE)))
            .filter_map(|value| {
                if value.label == ITEM_APPEARANCE {
                    return item_appearance(ui, &value.value);
                }
                Some(Box::new(
                    el(
                        "div",
                        (
                            text(format!("{}: ", value.label)),
                            text(value.value.clone()),
                        ),
                    )
                    .attr("class", "vtt-value"),
                ) as UiChild)
            }),
    );
    let mut strides = std::collections::BTreeSet::new();
    if is_board {
        let (board, drawn) = crate::encounter::render(ui, view, item)
            .unwrap_or_else(|| board::render(view, item));
        children.push(board);
        strides = drawn;
    }
    let actions: Vec<UiChild> = item
        .actions
        .iter()
        .filter(|action| !strides.contains(&action.id))
        .map(|action| {
            let projection = view.id.clone();
            let item_id = item.id.clone();
            let action_id = action.id.clone();
            Box::new(el(
                "div",
                (
                    clickable(
                        el("span", text(action.label.clone())).attr("class", "vtt-action"),
                        move |ui: &mut UiState, _| {
                            ui.request_vtt_action(&projection, &item_id, &action_id, cut)
                        },
                    ),
                    (!action.explanation.is_empty()).then(|| {
                        el("div", text(action.explanation.clone())).attr("class", "vtt-action-help")
                    }),
                ),
            )) as UiChild
        })
        .collect();
    if !actions.is_empty() {
        children.push(Box::new(el("div", actions).attr("class", "vtt-actions")));
    }
    Box::new(el("div", children).attr("class", "vtt-card"))
}

pub(crate) fn table_panel(ui: &UiState) -> Option<UiChild> {
    let board = ui.table_board.as_ref().filter(|_| ui.shows_table_board())?;
    let line = |class: &'static str, words: String| Box::new(el("div", text(words)).attr("class", class)) as UiChild;
    let places = board.places.iter().map(|(id, name)| {
        let open = id.clone();
        let class = if ui.active_map.as_ref() == Some(id) { "btn btn-mini btn-active" } else { "btn btn-mini" };
        Box::new(clickable(el("div", text(name.clone())).attr("class", class),
            move |ui: &mut UiState, _| ui.open_place(&open))) as UiChild
    }).collect::<Vec<_>>();
    let people = ui.map.tokens.iter().map(|token| {
        let id = token.id;
        let class = if ui.selected_token == Some(id) { "turn-row turn-row-selected" } else { "turn-row" };
        Box::new(clickable(el("div", text(ui.turn_name(id))).attr("class", class),
            move |ui: &mut UiState, _| ui.select_token(id))) as UiChild
    }).collect::<Vec<_>>();
    let hint = match ui.selected_token {
        Some(id) => format!("Click a square to move {}.", ui.turn_name(id)),
        None => "Click a person, then a square.".to_owned(),
    };
    Some(Box::new(el("div", vec![
        line("side-title", "Isocosm".into()),
        line("side-line side-strong", ui.map.name.clone()),
        line("side-line", board.time.clone()),
        line("side-heading", "Places".into()),
        Box::new(el("div", places).attr("class", "btn-row")),
        line("side-heading", "People here".into()),
        Box::new(el("div", people).attr("class", "turn-list")),
        line("side-line", hint),
        Box::new(el("div", crate::panel::terrain::ground_choice(ui))),
        Box::new(clickable(el("div", text("Table pages")).attr("class", "btn"),
            |ui: &mut UiState, _| ui.table_pages = true)),
        line("side-status", ui.status.clone()),
    ]).attr("class", "side")))
}

fn board_button(ui: &UiState) -> Option<UiChild> {
    ui.table_board.as_ref()?;
    Some(Box::new(clickable(el("div", text("Board")).attr("class", "vtt-tab"),
        |ui: &mut UiState, _| ui.table_pages = false)))
}

pub(crate) fn overlay(ui: &UiState) -> Option<UiChild> {
    if ui.shows_table_board() { return None; }
    if ui.vtt_projections.is_empty() && ui.drafts.pane.is_none() {
        return ui.invited_table.then(|| crate::widgets::overlay_panel(
            "vtt-page", "Table connection".to_owned(), Vec::new(),
            vec![Box::new(el("div", text(ui.status.clone())).attr("class", "vtt-status"))],
        ));
    }
    let mut tabs: Vec<UiChild> = ui
        .vtt_projections
        .iter()
        .map(|view| tab(ui, view))
        .collect();
    tabs.extend(board_button(ui));
    if let Some(pane) = &ui.drafts.pane {
        let selected = ui.drafts.open || ui.vtt_projections.is_empty();
        tabs.push(drafts::tab(selected));
        if selected {
            let mut body = vec![Box::new(el("div", tabs).attr("class", "vtt-tabs")) as UiChild];
            body.extend(drafts::review(ui, pane));
            return Some(crate::widgets::overlay_panel(
                "vtt-page", "Drafts".to_owned(), Vec::new(), body,
            ));
        }
    }
    let selected = ui
        .vtt_projections
        .iter()
        .find(|view| view.id == ui.vtt_selected_projection)
        .unwrap_or(&ui.vtt_projections[0]);
    let mut body = vec![Box::new(el("div", tabs).attr("class", "vtt-tabs")) as UiChild];
    let requires_input = selected
        .cards
        .iter()
        .flat_map(|item| &item.actions)
        .any(|action| action.requires_payload());
    if requires_input {
        let label = if selected.id == "vtt:authoring" {
            "Operation or assertions (JSON)"
        } else {
            "Action details (JSON)"
        };
        body.push(Box::new(
            el("div", text(label)).attr("class", "vtt-action-help"),
        ));
        body.push(Box::new(
            el(
                "div",
                lens(
                    |field: &mut TextInput| caret_text_field(field, &[]),
                    |ui: &mut UiState| &mut ui.vtt_action_payload,
                ),
            )
            .attr("class", "vtt-payload"),
        ));
    }
    for boards in [true, false] {
        body.extend(
            selected
                .cards
                .iter()
                .filter(|item| board::is_board(selected, item) == boards)
                .map(|item| card(ui, selected, item)),
        );
    }
    body.push(Box::new(
        el("div", text(ui.status.clone())).attr("class", "vtt-status"),
    ));
    let class = if selected
        .cards
        .iter()
        .any(|item| board::is_board(selected, item))
    {
        "vtt-page vtt-with-board"
    } else {
        "vtt-page"
    };
    Some(crate::widgets::overlay_panel(
        class,
        selected.label.clone(),
        Vec::new(),
        body,
    ))
}
