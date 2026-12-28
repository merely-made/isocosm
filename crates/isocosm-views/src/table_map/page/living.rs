use super::*;
use isocosm_core::table_map::Wildlife;
use isometer_core::figure::Figure;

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

pub(super) fn figures(ui: &UiState, shown: &Shown, nodes: &mut Vec<UiChild>) {
    for life in &shown.map.wildlife {
        if life.site != shown.map.site || !shown.within(life.at) || !shown.seen(life.at) {
            continue;
        }
        let point = shown.local(life.at).map(|v| v as f32 + 0.5);
        if let Some((x, y)) = ui.map_pixel(point) {
            nodes.push(figure(life, x, y - 9., 20.));
            nodes.push(Box::new(
                el("div", text(life.name.clone()))
                    .attr("class", "map-tag")
                    .attr("style", format!("left: {}px; top: {}px;", x + 8., y - 20.)),
            ));
        }
    }
}

pub(super) fn nearby(shown: &Shown) -> Vec<UiChild> {
    let map = &shown.map;
    let mut out = Vec::new();
    for region in &map.regions {
        if region.site == map.site {
            continue;
        }
        let mut icons = Vec::new();
        let mut descriptions = Vec::new();
        for life in map.wildlife.iter().filter(|life| life.site == region.site) {
            let [x, _, z] = life
                .at
                .map(|v| 16. + 160. * v as f32 / map.side.max(1) as f32);
            for [u, v] in Figure::group(life.count) {
                icons.push(figure(life, x + u * 9., z + v * 9., 9.));
            }
            let label = format!("{} × {} · {}", life.count, life.name, life.doing);
            let target = json!({ "site": life.site, "at": [life.at[0], life.at[2]] });
            descriptions.push(ask(&label, "vtt.map-look", target));
        }
        if !icons.is_empty() {
            out.push(line("map-head", region.name.clone()));
            out.push(Box::new(el("div", icons).attr(
                "style",
                "position: relative; width: 192px; height: 192px; background-color: #233636;",
            )));
            out.push(row(descriptions));
        }
    }
    out
}

fn figure(life: &Wildlife, x: f32, y: f32, size: f32) -> UiChild {
    let mut strips = Vec::<UiChild>::new();
    let unit = size / 1024.;
    for part in &life.outlines {
        let points = part.map(|p| p.map(|n| f32::from(n) * unit));
        let top = points
            .iter()
            .map(|p| p[1].floor() as i32)
            .min()
            .unwrap_or(0);
        let bottom = points.iter().map(|p| p[1].ceil() as i32).max().unwrap_or(0);
        for row in top..bottom {
            let v = row as f32 + 0.5;
            let mut edges = (f32::INFINITY, f32::NEG_INFINITY);
            for i in 0..6 {
                let [a, b] = points[i];
                let [c, d] = points[(i + 1) % 6];
                if (b <= v) != (d <= v) {
                    let at = a + (c - a) * (v - b) / (d - b);
                    edges = (edges.0.min(at), edges.1.max(at));
                }
            }
            if edges.0 <= edges.1 {
                let left = edges.0.floor();
                let width = (edges.1.ceil() - left).max(1.);
                let style = format!(
                    "position: absolute; left: {left}px; top: {row}px; width: {width}px; height: 1px; background-color: #dce7a4;"
                );
                strips.push(Box::new(el("div", ()).attr("style", style)));
            }
        }
    }
    let style = format!("position: absolute; left: {x}px; top: {y}px; pointer-events: none;");
    Box::new(el("div", strips).attr("style", style))
}
