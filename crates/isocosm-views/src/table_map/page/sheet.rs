use super::*;
use crate::{VttCardView, VttProjectionView};

pub(super) fn of<'a>(ui: &'a UiState, body: u64) -> Option<(&'a VttProjectionView, &'a VttCardView)> {
    let view = ui.vtt_projections.iter().find(|view| view.id == crate::table_map::page::panels::SHEETS)?;
    let named = format!("sheet:{body}");
    let card = view.cards.iter().find(|card| {
        crate::table_map::page::panels::sheet::view_of(card).map_or(card.id == named, |held| held.body == body)
    })?;
    Some((view, card))
}

pub(super) fn open(ui: &UiState, shown: &Shown) -> Option<u64> {
    let body = ui.table_map.selected?;
    let closed = ui.table_map.sheet_closed == Some(body);
    let elsewhere = ui.vtt_selected_projection != super::super::MAP || ui.drafts.open;
    if closed || elsewhere || shown.person(body).is_none() {
        return None;
    }
    of(ui, body).map(|_| body)
}

pub(super) fn beside(ui: &UiState, shown: &Shown) -> Option<UiChild> {
    let body = open(ui, shown)?;
    let (view, card) = of(ui, body)?;
    let mut out = vec![button("Close sheet", false, move |ui| {
        ui.table_map.sheet_closed = Some(body);
    })];
    out.extend(crate::table_map::page::panels::character(ui, view, card));
    Some(Box::new(el("div", out).attr("class", "map-sheet")))
}
