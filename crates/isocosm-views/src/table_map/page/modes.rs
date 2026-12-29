//! Controls stay on the same map projection and use the same offers.
use super::*;

pub(super) fn controls(ui: &UiState, character: bool) -> Vec<UiChild> {
    let mut out = Vec::new();
    let Some(shown) = ui.table_map.shown.as_ref() else {
        return out;
    };
    if let Some(view) = ui
        .vtt_projections
        .iter()
        .find(|view| view.id == super::super::MAP)
    {
        out.extend(living::time(view));
    }
    if !character {
        return out;
    }
    let controlled = |p: &&MapPerson| p.players.contains(&shown.map.me);
    let mut people = Vec::new();
    for person in shown.map.people.iter().filter(controlled) {
        let body = person.body;
        people.push(button(
            &person.name,
            ui.table_map.selected == Some(body),
            move |ui| {
                ui.choose_person(body);
                if !ui.table_map.follow {
                    ui.toggle_follow();
                }
            },
        ));
    }
    if people.is_empty() {
        out.push(line("map-help","This seat has no assigned character here. Choose a character on the table or ask its player for control."));
        return out;
    }
    out.push(line("map-head", "Your characters"));
    out.push(Box::new(el("div", people).attr("class", "map-row")));
    let Some(body) = ui
        .table_map
        .selected
        .filter(|&id| shown.person(id).is_some_and(|p| controlled(&p)))
    else {
        out.push(line(
            "map-help",
            "Choose a character above to follow them and use their sheet.",
        ));
        return out;
    };
    let mut camera = Vec::new();
    for (first, label) in [(true, "First person"), (false, "Third person")] {
        camera.push(button(
            label,
            ui.table_map.follow && ui.table_map.first_person == first,
            move |ui| {
                ui.table_map.first_person = first;
                if !ui.table_map.follow {
                    ui.toggle_follow();
                }
            },
        ));
    }
    camera.push(go("Journal", |ui| ui.open_map(true)));
    out.push(Box::new(el("div", camera).attr("class", "map-row")));
    out.push(line(
        "map-help",
        "Move with the arrow keys or WASD. Turn the view with Q and E.",
    ));
    if let Some((view, card)) = sheet::of(ui, body) {
        out.extend(panels::character(ui, view, card));
    }
    out
}
