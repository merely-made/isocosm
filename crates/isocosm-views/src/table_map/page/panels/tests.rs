use super::*;
use crate::VttCardValue;
use isocosm_core::{
    table_sheet::{Meter, SHEET_VALUE, SheetGroup, SheetLine, SheetView},
};

fn action(id: &str, schema: &str) -> VttActionView {
    VttActionView {
        id: id.into(),
        label: id.into(),
        explanation: String::new(),
        payload_schema: schema.into(),
    }
}

fn view(id: &str) -> VttProjectionView {
    VttProjectionView { id: id.into(), label: id.into(), epoch: 1, revision: 1, cards: Vec::new() }
}

#[test]
fn all_disclosed_sections_are_one_click_away() {
    let mut ui = UiState::default();
    ui.set_vtt_projections(
        pages().into_iter().map(view).collect(),
    );
    assert_eq!(tabs(&ui).len(), 3);
    assert_eq!(sections(&ui).len(), 6);
    assert!(panel(&ui).is_none());
    ui.select_vtt_projection("vtt:knowledge");
    assert!(panel(&ui).is_some());
}

#[test]
fn mode_tabs_stay_on_the_map_and_close_when_access_changes() {
    let mut ui = UiState::default();
    let living = || pages().into_iter().chain([LINEAGE, CHARACTER]).map(view).collect();
    ui.set_vtt_projections(living());
    assert_eq!(tabs(&ui).len(), 5);
    assert_eq!(sections(&ui).len(), 6);
    for mode in [LINEAGE, CHARACTER] {
        ui.select_vtt_projection(mode);
        assert!(panel(&ui).is_some());
        ui.set_vtt_projections(living());
        assert_eq!(ui.vtt_selected_projection, mode);
        ui.open_map(false);
        assert!(panel(&ui).is_none());
    }
    ui.select_vtt_projection(CHARACTER);
    ui.set_vtt_projections(pages().into_iter().map(view).collect());
    assert_eq!(ui.vtt_selected_projection, crate::table_map::MAP);
    assert_eq!(tabs(&ui).len(), 3);
}

fn pages() -> [&'static str; 8] {
    [
        "vtt:map",
        "vtt:table",
        "vtt:journeys",
        "vtt:overmap",
        "vtt:knowledge",
        "vtt:adventure",
        "vtt:authoring",
        "vtt:sheets",
    ]
}

#[test]
fn the_story_tab_opens_the_map_on_its_story_side() {
    let mut ui = UiState::default();
    ui.set_vtt_projections(pages().into_iter().map(view).collect());
    ui.select_vtt_projection(words::SHEETS);
    ui.open_map(true);
    assert_eq!(ui.vtt_selected_projection, crate::table_map::MAP);
    assert_eq!(ui.table_map.side, crate::table_map::Side::Story);
    ui.open_map(false);
    assert_eq!(ui.table_map.side, crate::table_map::Side::People);
}

#[test]
fn a_sheet_card_draws_from_its_view_and_folds_the_gm_changes() {
    let sheet = SheetView {
        body: 4,
        name: "Ada".into(),
        summary: "Maga of House Bonisagus".into(),
        health: Some(Meter { label: "Health".into(), now: 3, most: 12 }),
        stats: vec![SheetLine { label: "Int".into(), value: "+3".into(), ..Default::default() }],
        groups: vec![SheetGroup {
            title: "Spells".into(),
            lines: vec![SheetLine {
                label: "Pilum of Fire".into(),
                value: "20".into(),
                action: Some("vtt.cast".into()),
                ..Default::default()
            }],
        }],
        ..Default::default()
    };
    let card = VttCardView {
        id: "sheet:4".into(),
        title: "Ada".into(),
        values: vec![VttCardValue {
            label: SHEET_VALUE.into(),
            value: serde_json::to_string(&sheet).unwrap(),
        }],
        badges: vec![],
        actions: vec![
            action("vtt.cast", r#"{"type":"null"}"#),
            action("vtt.rest", r#"{"type":"null"}"#),
            action("vtt.sheet-damage-3", r#"{"type":"null"}"#),
        ],
    };
    assert_eq!(sheet::view_of(&card), Some(sheet.clone()));
    assert!(sheet::is_change(&sheet, &card.actions[2]));
    assert!(!sheet::is_change(&sheet, &card.actions[1]));
    let mut held = view(words::SHEETS);
    held.cards.push(card);
    let mut ui = UiState::default();
    ui.set_vtt_projections(vec![held]);
    let view = ui.vtt_projections[0].clone();
    let closed = sheet::draw(&ui, &view, &view.cards[0], &sheet).len();
    ui.pages.changing = Some("sheet:4".into());
    assert_eq!(sheet::draw(&ui, &view, &view.cards[0], &sheet).len(), closed + 1);
}
