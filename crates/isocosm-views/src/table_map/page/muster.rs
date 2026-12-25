use super::*;
use crate::{VttActionView, VttCardView, VttProjectionView};

const ROSTER: &str = "pf2e-encounter-roster:";
const NEEDS_SHEET: &str = "vtt.sheet-create";
const PLACE: &str = "pf2e-encounter-site:";
const INCLUDE: &str = "vtt.pf2e-encounter-include-";
const EXCLUDE: &str = "vtt.pf2e-encounter-exclude-";

struct Offer<'a> {
    view: &'a VttProjectionView,
    card: &'a VttCardView,
    action: &'a VttActionView,
}

impl Offer<'_> {
    fn sends(&self) -> impl Fn(&mut UiState) + 'static + use<> {
        let (projection, card) = (self.view.id.clone(), self.card.id.clone());
        let (action, cut) = (self.action.id.clone(), (self.view.epoch, self.view.revision));
        move |ui| ui.press_vtt_action(&projection, &card, &action, cut)
    }
}

fn offers<'a>(ui: &'a UiState, wanted: impl Fn(&VttCardView, &str) -> bool) -> Vec<Offer<'a>> {
    for view in &ui.vtt_projections {
        let found: Vec<_> = view
            .cards
            .iter()
            .flat_map(|card| card.actions.iter().map(move |action| Offer { view, card, action }))
            .filter(|offer| wanted(offer.card, &offer.action.id))
            .collect();
        if !found.is_empty() {
            return found;
        }
    }
    Vec::new()
}

pub(super) fn panel(ui: &UiState, shown: &Shown) -> Vec<UiChild> {
    if !shown.map.gm {
        return Vec::new();
    }
    let fighting = shown.map.turn.is_some();
    let choosing = offers(ui, |card, _| card.id.starts_with(ROSTER));
    if !choosing.is_empty() {
        return roster(&choosing, fighting);
    }
    let here = format!("{PLACE}{}", shown.map.site);
    let mut ends: Vec<UiChild> = offers(ui, |card, _| card.id == here)
        .iter()
        .map(|offer| go(if fighting { "Bring more into the fight" } else { "Start a fight" }, offer.sends()))
        .collect();
    let ending = offers(ui, |_, action| action == "vtt.pf2e-end-encounter");
    ends.extend(ending.first().map(|offer| button("End the fight", false, offer.sends())));
    let head = line("map-head", "Fighting");
    if !ends.is_empty() {
        return vec![head, row(ends)];
    }
    if offers(ui, |_, action| action == NEEDS_SHEET).is_empty() {
        return Vec::new();
    }
    let help = "Nobody here has a sheet yet. Choose someone and make theirs in the panel on the right.";
    vec![head, line("map-help", help)]
}

fn roster(offers: &[Offer<'_>], fighting: bool) -> Vec<UiChild> {
    let mut out = vec![
        line("map-head", "Who is in the fight?"),
        line("map-help", "Everyone else can keep moving as usual."),
    ];
    let mut names = Vec::new();
    let mut ends = Vec::new();
    for offer in offers {
        let (id, label) = (offer.action.id.as_str(), offer.action.label.as_str());
        if id.starts_with(INCLUDE) || id.starts_with(EXCLUDE) {
            let name = label.split_once(' ').map_or(label, |(_, name)| name);
            names.push(button(name, id.starts_with(EXCLUDE), offer.sends()));
        } else if id.starts_with("vtt.pf2e-confirm-") {
            let words = if fighting { "Roll for the newcomers" } else { "Roll initiative" };
            ends.push(go(words, offer.sends()));
        } else {
            ends.push(button("Not now", false, offer.sends()));
        }
    }
    out.push(row(names));
    out.push(row(ends));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offered(card: &str, actions: &[(&str, &str)]) -> VttProjectionView {
        let actions = actions.iter().map(|(id, label)| VttActionView {
            id: (*id).into(),
            label: (*label).into(),
            explanation: String::new(),
            payload_schema: r#"{"type":"null"}"#.into(),
        });
        VttProjectionView {
            id: card.into(),
            label: "Characters".into(),
            epoch: 1,
            revision: 1,
            cards: vec![VttCardView {
                id: card.into(),
                title: String::new(),
                values: vec![],
                badges: vec![],
                actions: actions.collect(),
            }],
        }
    }

    #[test]
    fn the_roster_is_found_on_whichever_page_offers_it() {
        let mut ui = UiState::new(isocosm_core::MapDocument::new("local", 1, 1));
        ui.vtt_projections = vec![
            offered("sheet:4", &[("vtt.hurt", "Hurt")]),
            offered("pf2e-encounter-roster:1", &[
                ("vtt.pf2e-encounter-exclude-4", "Exclude Wren"),
                ("vtt.pf2e-confirm-encounter", "Start encounter"),
            ]),
        ];
        let found = offers(&ui, |card, _| card.id.starts_with(ROSTER));
        assert_eq!(found.len(), 2);
        found[1].sends()(&mut ui);
        let asked = ui.vtt_action_request.expect("the fight was asked for");
        assert_eq!(asked.action, "vtt.pf2e-confirm-encounter");
    }
}
