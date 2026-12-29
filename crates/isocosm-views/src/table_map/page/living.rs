use super::*;

pub(super) fn time(view: &VttProjectionView) -> Vec<UiChild> {
    let mut out = Vec::new();
    for card in &view.cards {
        if !card.badges.iter().any(|b| b == "time" || b == "proposal") {
            continue;
        }
        let mut buttons = Vec::new();
        for choice in &card.actions {
            if matches!(choice.id.as_str(), "vtt.propose-1" | "vtt.propose-10") {
                continue;
            }
            let (projection, item, action) = (view.id.clone(), card.id.clone(), choice.id.clone());
            let cut = (view.epoch, view.revision);
            let label = choice
                .id
                .strip_prefix("vtt.propose-")
                .unwrap_or(&choice.label);
            buttons.push(button(label, false, move |ui| {
                ui.press_vtt_action(&projection, &item, &action, cut);
            }));
        }
        if buttons.is_empty() {
            continue;
        }
        if out.is_empty() {
            out.push(line("map-head", "Let time pass"));
        }
        if card.badges.iter().any(|b| b == "proposal") {
            let reading = card
                .values
                .iter()
                .map(|v| format!("{}: {}", v.label, v.value))
                .collect::<Vec<_>>();
            out.push(line("map-help", reading.join(" · ")));
        }
        out.push(row(buttons));
    }
    out
}

pub(super) fn nearby(shown: &Shown) -> Vec<UiChild> {
    let map = &shown.map;
    let mut out = Vec::new();
    for region in &map.regions {
        if region.site == map.site {
            continue;
        }
        let mut descriptions = Vec::new();
        for life in map.wildlife.iter().filter(|life| life.site == region.site) {
            let label = format!("{} × {} · {}", life.count, life.name, life.doing);
            let target = json!({ "site": life.site, "at": [life.at[0], life.at[2]] });
            descriptions.push(ask(&label, "vtt.map-look", target));
        }
        if !descriptions.is_empty() {
            out.push(line("map-head", region.name.clone()));
            out.push(row(descriptions));
        }
    }
    out
}
