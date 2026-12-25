use cambium::{clickable, el, text};
use isocosm_core::table_sheet::{SHEET_VALUE, SheetGroup, SheetLine, SheetView};

use super::{action_brief, action_control, plain_words};
use crate::{UiChild, UiState, VttActionView, VttCardView, VttProjectionView};

pub(crate) const CSS: &str = r#"
.sheet-name { font-size: 16px; font-weight: bold; color: #e8ebf2; }
.sheet-summary { font-size: 12px; color: #aeb8cf; margin-bottom: 6px; }
.sheet-health-label { font-size: 12px; color: #cfd3dd; }
.sheet-health { height: 10px; margin: 3px 0 8px; background-color: #343c52; border-radius: 5px; overflow: hidden; }
.sheet-health-held { height: 10px; background-color: #4c9a62; }
.sheet-health-low { background-color: #c4573f; }
.sheet-stats { display: flex; flex-wrap: wrap; gap: 5px; margin-bottom: 6px; }
.sheet-stat { min-width: 54px; padding: 4px 6px; text-align: center; border: 1px solid #343c52; border-radius: 3px; background-color: #151923; }
.sheet-stat-value { font-size: 16px; color: #e8ebf2; }
.sheet-stat-label { font-size: 10px; color: #8a90a0; text-transform: uppercase; }
.sheet-group { font-size: 11px; color: #8a90a0; margin-top: 10px; text-transform: uppercase; letter-spacing: 1px; }
.sheet-line { font-size: 12px; color: #cfd3dd; margin: 3px 0; }
.sheet-line-value { color: #e8ebf2; font-weight: bold; margin-left: 6px; }
.sheet-rolls { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; margin: 4px 0; }
.sheet-rolls .vtt-action { padding: 3px 8px; background-color: #232734; border: 1px solid #3c8a5f; color: #cfe9d8; }
.sheet-roll-value { font-size: 12px; color: #cfd3dd; flex: 1 1 60px; }
.sheet-note { font-size: 12px; color: #aeb8cf; margin-top: 4px; }
"#;

pub(crate) fn view_of(card: &VttCardView) -> Option<SheetView> {
    let held = card.values.iter().find(|value| value.label == SHEET_VALUE)?;
    serde_json::from_str(&held.value).ok()
}

pub(crate) fn is_change(action: &VttActionView) -> bool {
    let id = action.id.as_str();
    id.starts_with("vtt.gm")
        || id.starts_with("vtt.sheet-") && id != "vtt.sheet-create"
        || action.explanation.contains("GM ruling")
}

fn div(class: &'static str, words: impl Into<String>) -> UiChild {
    Box::new(el("div", text(words.into())).attr("class", class))
}

fn line(
    ui: &UiState,
    view: &VttProjectionView,
    card: &VttCardView,
    held: &SheetLine,
) -> UiChild {
    let detail = (!held.detail.is_empty()).then(|| div("vtt-action-help", held.detail.clone()));
    let started = held.action.as_ref().and_then(|id| card.actions.iter().find(|action| action.id == *id));
    let Some(action) = started else {
        let words = el(
            "div",
            (
                el("span", text(held.label.clone())),
                el("span", text(held.value.clone())).attr("class", "sheet-line-value"),
            ),
        )
        .attr("class", "sheet-line");
        return Box::new(el("div", (words, detail)));
    };
    let words = if action.label.contains(&held.label) {
        held.value.clone()
    } else {
        format!("{} {}", held.label, held.value)
    };
    let value = div("sheet-roll-value", words);
    let rolls = (action_brief(ui, view, card, action), value, detail);
    Box::new(el("div", rolls).attr("class", "sheet-rolls"))
}

pub(crate) fn draw(
    ui: &UiState,
    view: &VttProjectionView,
    card: &VttCardView,
    sheet: &SheetView,
) -> Vec<UiChild> {
    let mut out = vec![div("sheet-name", sheet.name.clone())];
    if !sheet.summary.is_empty() {
        out.push(div("sheet-summary", plain_words(&sheet.summary)));
    }
    if let Some(health) = &sheet.health {
        let share = if health.most > 0 {
            (health.now.clamp(0, health.most) * 100 / health.most).max(0)
        } else {
            0
        };
        out.push(div(
            "sheet-health-label",
            format!("{} {} of {}", health.label, health.now, health.most),
        ));
        let class = if share <= 33 {
            "sheet-health-held sheet-health-low"
        } else {
            "sheet-health-held"
        };
        let held = el("div", ()).attr("class", class).attr("style", format!("width: {share}%;"));
        out.push(Box::new(el("div", held).attr("class", "sheet-health")));
    }
    if !sheet.stats.is_empty() {
        let stats: Vec<UiChild> = sheet
            .stats
            .iter()
            .map(|stat| {
                Box::new(
                    el(
                        "div",
                        (
                            div("sheet-stat-value", stat.value.clone()),
                            div("sheet-stat-label", stat.label.clone()),
                        ),
                    )
                    .attr("class", "sheet-stat")
                    .attr("title", stat.detail.clone()),
                ) as UiChild
            })
            .collect();
        out.push(Box::new(el("div", stats).attr("class", "sheet-stats")));
    }
    let checks = sheet.stats.iter().filter_map(|stat| {
        let id = stat.action.as_ref()?;
        let action = card.actions.iter().find(|action| action.id == *id)?;
        Some(action_brief(ui, view, card, action))
    });
    let checks: Vec<UiChild> = checks.collect();
    let after = usize::from(!sheet.groups.is_empty());
    let (first, rest) = sheet.groups.split_at(after);
    let lines = |group: &SheetGroup| {
        let head = std::iter::once(div("sheet-group", group.title.clone()));
        head.chain(group.lines.iter().map(|held| line(ui, view, card, held))).collect::<Vec<_>>()
    };
    out.extend(first.iter().flat_map(lines));
    if !checks.is_empty() {
        out.push(div("sheet-group", "Checks"));
        out.push(Box::new(el("div", checks).attr("class", "sheet-rolls")));
    }
    out.extend(rest.iter().flat_map(lines));
    out.extend(sheet.notes.iter().map(|note| div("sheet-note", plain_words(note))));
    let started: Vec<&str> = sheet
        .stats
        .iter()
        .chain(sheet.groups.iter().flat_map(|group| &group.lines))
        .filter_map(|held| held.action.as_deref())
        .collect();
    let (changes, others): (Vec<_>, Vec<_>) = card
        .actions
        .iter()
        .filter(|action| !started.contains(&action.id.as_str()))
        .partition(|action| is_change(action));
    out.extend(others.into_iter().map(|action| action_control(ui, view, card, action)));
    if !changes.is_empty() {
        let id = card.id.clone();
        let open = ui.pages.changing.as_deref() == Some(id.as_str());
        out.push(Box::new(clickable(
            el("button", text(if open { "Hide changes" } else { "Change" }))
                .attr("type", "button")
                .attr("class", "vtt-fold")
                .attr("aria-expanded", if open { "true" } else { "false" }),
            move |ui: &mut UiState, _| {
                let held = ui.pages.changing.as_deref() == Some(id.as_str());
                ui.pages.changing = (!held).then(|| id.clone());
            },
        )));
        if open {
            out.extend(changes.into_iter().map(|action| action_control(ui, view, card, action)));
        }
    }
    out
}
