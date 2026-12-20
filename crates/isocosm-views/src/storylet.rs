use cambium::{clickable, el, text};

use crate::board::UiChild;
use crate::state::UiState;

pub fn storylet_overlay(ui: &UiState) -> Option<UiChild> {
    if !ui.storylet_open {
        return None;
    }
    let actions: Vec<UiChild> = vec![Box::new(clickable(
        el::<_, UiState, ()>("span", text("close")).attr("class", "btn btn-mini"),
        |ui: &mut UiState, _| ui.close_storylets(),
    ))];

    let mut body: Vec<UiChild> = Vec::new();
    if ui.storylets.is_empty() {
        body.push(Box::new(
            el("div", text("no storylets in this campaign yet")).attr("class", "side-hint"),
        ));
    } else {
        let selected = ui.selected_storylet();
        let selector = selected
            .map(|row| {
                let mark = if row.available {
                    "\u{2022}"
                } else {
                    "\u{2013}"
                };
                format!(
                    "Storylet {}: {mark} {}",
                    ui.storylet_selected + 1,
                    row.entry
                )
            })
            .unwrap_or_else(|| "Storylet".to_owned());
        body.push(Box::new(clickable(
            el("div", text(selector)).attr("class", "btn"),
            |ui: &mut UiState, _| ui.cycle_storylet(),
        )));

        if let Some(row) = selected {
            body.push(Box::new(
                el("div", text(row.entry.clone())).attr("class", "storylet-entry"),
            ));
            for (role, character) in &row.cast {
                body.push(Box::new(
                    el("div", text(format!("{role}: {character}"))).attr("class", "side-line"),
                ));
            }
            if row.available {
                body.push(Box::new(clickable(
                    el("div", text("Play")).attr("class", "btn btn-attack"),
                    |ui: &mut UiState, _| ui.play_storylet(),
                )));
            } else {
                body.push(Box::new(
                    el("div", text(format!("locked: {}", row.status))).attr("class", "side-hint"),
                ));
            }
        }
    }

    body.extend(crate::native_composed_storylet::controls(ui));
    Some(crate::widgets::overlay_panel(
        "storylet",
        "Storylets".to_owned(),
        actions,
        body,
    ))
}
