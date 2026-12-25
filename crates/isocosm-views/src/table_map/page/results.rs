use super::*;
use crate::vtt_page::SHEETS;

const NOTED: &str = "ruleset-log:";
const RESULT: &str = "Result";
const IN_A_FIGHT: usize = 3;

struct Noted {
    number: u64,
    words: String,
    dice: String,
}

fn number_of(card: &str) -> Option<u64> {
    card.strip_prefix(NOTED)?.parse().ok()
}

fn noted(ui: &UiState) -> Vec<Noted> {
    let sheets = ui.vtt_projections.iter().filter(|view| view.id == SHEETS);
    let mut found: Vec<Noted> = sheets
        .flat_map(|view| &view.cards)
        .filter_map(|card| {
            let number = number_of(&card.id)?;
            let (result, dice): (Vec<_>, Vec<_>) =
                card.values.iter().partition(|value| value.label == RESULT);
            let words = result.iter().map(|value| value.value.as_str()).collect::<Vec<_>>();
            let dice = dice.iter().map(|value| faces(&value.value)).collect::<Vec<_>>();
            Some(Noted { number, words: words.join(" "), dice: dice.join(", ") })
        })
        .collect();
    found.sort_by_key(|note| note.number);
    found
}

fn faces(roll: &str) -> String {
    roll.replace("; dice [", " (").replace(']', ")")
}

fn drawn(note: &Noted) -> UiChild {
    let mut parts = vec![line("story-words", crate::vtt_page::plain_words(&note.words))];
    if !note.dice.is_empty() {
        parts.push(line("story-who", note.dice.clone()));
    }
    Box::new(el("div", parts).attr("class", "story-line"))
}

pub(in crate::table_map) fn next(projections: &[VttProjectionView]) -> Option<u64> {
    let sheets = projections.iter().find(|view| view.id == SHEETS)?;
    let last = sheets.cards.iter().filter_map(|card| number_of(&card.id)).max();
    Some(last.map_or(0, |last| last + 1))
}

fn fresh(ui: &UiState, fighting: bool) -> Vec<Noted> {
    let from = ui.table_map.noted_from.unwrap_or(u64::MAX);
    let mut found = noted(ui);
    found.retain(|note| note.number >= from);
    let most = if fighting { IN_A_FIGHT } else { 1 };
    found.split_off(found.len().saturating_sub(most))
}

pub(super) fn latest(ui: &UiState, shown: &Shown) -> Option<UiChild> {
    let fresh = fresh(ui, shown.map.turn.is_some());
    let after = fresh.last()?.number + 1;
    let mut out: Vec<UiChild> = fresh.iter().map(drawn).collect();
    out.push(button("Hide results", false, move |ui| ui.table_map.noted_from = Some(after)));
    Some(Box::new(el("div", out).attr("class", "map-log").attr("role", "log")))
}

pub(super) fn listed(ui: &UiState) -> Vec<UiChild> {
    let notes = noted(ui);
    if notes.is_empty() {
        return Vec::new();
    }
    let mut out = vec![line("map-head", "Rolls and results")];
    out.extend(notes.iter().map(drawn));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{VttCardValue, VttCardView};

    fn sheets(notes: &[(u64, &str)]) -> VttProjectionView {
        let cards = notes.iter().map(|(number, words)| VttCardView {
            id: format!("{NOTED}{number}"),
            title: "Table result".into(),
            values: vec![
                VttCardValue { label: RESULT.into(), value: (*words).into() },
                VttCardValue { label: "Snag".into(), value: "1d20+4 = 17; dice [13]".into() },
            ],
            badges: vec![],
            actions: vec![],
        });
        VttProjectionView {
            id: SHEETS.into(),
            label: "Characters".into(),
            epoch: 1,
            revision: 1,
            cards: cards.collect(),
        }
    }

    #[test]
    fn only_results_since_the_map_opened_are_shown_and_hiding_them_waits_for_the_next() {
        let words = |ui: &UiState, fighting| {
            fresh(ui, fighting).into_iter().map(|note| note.words).collect::<Vec<_>>()
        };
        let mut ui = UiState::new(isocosm_core::MapDocument::new("local", 1, 1));
        ui.table_map.noted_from = next(&[sheets(&[(8, "Old"), (7, "Older")])]);
        assert_eq!(ui.table_map.noted_from, Some(9));
        assert_eq!(next(&[sheets(&[])]), Some(0));
        let now = [(12, "Fourth"), (11, "Third"), (10, "Second"), (9, "First"), (8, "Old")];
        ui.set_vtt_projections(vec![sheets(&now)]);
        ui.table_map.noted_from = Some(9);
        assert_eq!(words(&ui, true), ["Second", "Third", "Fourth"]);
        assert_eq!(words(&ui, false), ["Fourth"]);
        assert_eq!(fresh(&ui, false)[0].dice, "1d20+4 = 17 (13)");
        ui.table_map.noted_from = Some(13);
        assert!(words(&ui, true).is_empty());
        assert_eq!(noted(&ui).len(), 5);
    }
}
