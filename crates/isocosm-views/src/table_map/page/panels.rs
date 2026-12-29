use cambium::{clickable, el, text};

use crate::board::UiChild;
use crate::state::{UiState, VttActionView, VttCardView, VttProjectionView};

mod drafts;
pub(crate) mod form;
pub(crate) mod sheet;
#[cfg(test)]
mod tests;
mod words;
pub(crate) use words::{SHEETS, capital, plain_words};

#[derive(Default)]
pub(crate) struct Pages {
    pub form: Option<form::FormKey>,
    pub problem: String,
    pub changing: Option<String>,
}

pub(crate) const CSS: &str = r#"
.campaign-tabs { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 8px; }
.campaign-tab { border: 0; font-size: 12px; color: #aeb8cf; background-color: #232734; padding: 4px 8px; border-radius: 3px; cursor: pointer; }
.campaign-tab-selected { color: #fff; background-color: #31527a; }
.campaign-card { padding: 8px; margin: 6px 0; border: 1px solid #343c52; border-radius: 3px; background-color: #151923; }
.campaign-card-title { font-size: 14px; font-weight: bold; color: #e8ebf2; margin-bottom: 5px; }
.campaign-value { font-size: 12px; color: #cfd3dd; margin: 2px 0; }
.campaign-badge { display: inline-block; color: #d6b36a; font-size: 11px; margin-right: 6px; }
.campaign-item-appearance { display: inline-block; width: 68px; height: 44px; background-position: center; background-repeat: no-repeat; background-size: contain; image-rendering: pixelated; }
.campaign-actions { display: flex; flex-wrap: wrap; gap: 5px; margin-top: 7px; }
.campaign-action { border: 0; text-align: left; display: inline-block; background-color: #2c6e49; color: #eaffea; padding: 5px 9px; border-radius: 3px; cursor: pointer; font-size: 12px; }
.campaign-control-open { flex: 1 1 100%; }
.campaign-action-help { color: #8a90a0; font-size: 11px; margin-top: 3px; }
.campaign-status { color: #9fd48a; font-size: 12px; margin-top: 10px; min-height: 14px; }
"#;

fn tab(label: impl Into<String>, on: bool, act: impl Fn(&mut UiState) + 'static) -> UiChild {
    let class = if on { "campaign-tab campaign-tab-selected" } else { "campaign-tab" };
    let label = label.into();
    Box::new(clickable(
        el("button", text(label.clone()))
            .attr("type", "button")
            .attr("class", class)
            .attr("aria-pressed", if on { "true" } else { "false" })
            .attr("aria-label", label),
        move |ui: &mut UiState, _| act(ui),
    ))
}

fn page_tab(ui: &UiState, projection: &VttProjectionView) -> UiChild {
    let id = projection.id.clone();
    let on = id == ui.vtt_selected_projection && !ui.drafts.open;
    let label = match id.as_str() {
        "vtt:table" => "Fight",
        "vtt:journeys" => "Journeys",
        "vtt:overmap" => "Overmap",
        "vtt:knowledge" => "Knowledge",
        "vtt:sheets" => "Sheets",
        "vtt:authoring" => "World tools",
        "vtt:adventure" => "Adventure",
        _ => &projection.label,
    };
    tab(label.to_owned(), on, move |ui| ui.select_vtt_projection(&id))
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
        .attr("class", "campaign-item-appearance")
        .attr("aria-hidden", "true")
        .attr("style", format!("background-image: url(\"{uri}\");"))))
}

pub(crate) fn action_control(
    ui: &UiState,
    view: &VttProjectionView,
    item: &VttCardView,
    action: &VttActionView,
) -> UiChild {
    control(ui, view, item, action, true)
}

pub(crate) fn action_brief(
    ui: &UiState,
    view: &VttProjectionView,
    item: &VttCardView,
    action: &VttActionView,
) -> UiChild {
    control(ui, view, item, action, false)
}

fn control(
    ui: &UiState,
    view: &VttProjectionView,
    item: &VttCardView,
    action: &VttActionView,
    explained: bool,
) -> UiChild {
    let key = form::FormKey {
        projection: view.id.clone(),
        card: item.id.clone(),
        action: action.id.clone(),
    };
    let read = (action.requires_payload() && !crate::table_map::fight::targeted(&action.id))
        .then(|| form::Form::read(&action.payload_schema, &action.label))
        .flatten();
    let cut = (view.epoch, view.revision);
    let open = read.as_ref().filter(|_| ui.pages.form.as_ref() == Some(&key));
    let filled = open.map(|read| form::draw(ui, &key, read, &action.label));
    let has_form = read.is_some();
    let press = key.clone();
    let button = clickable(
        el("button", text(action.label.clone()))
            .attr("type", "button")
            .attr("class", "campaign-action")
            .attr("title", capital(&action.explanation))
            .attr("aria-label", action.label.clone()),
        move |ui: &mut UiState, _| {
            if has_form {
                ui.toggle_form(press.clone());
            } else {
                ui.press_vtt_action(&press.projection, &press.card, &press.action, cut);
            }
        },
    );
    let help = (explained && !action.explanation.is_empty()).then(|| {
        el("div", text(capital(&action.explanation))).attr("class", "campaign-action-help")
    });
    let class = match (explained, filled.is_some()) {
        (true, _) => "campaign-control",
        (false, false) => "campaign-control-brief",
        (false, true) => "campaign-control-brief campaign-control-open",
    };
    Box::new(el("div", (button, help, filled)).attr("class", class))
}

fn card(ui: &UiState, view: &VttProjectionView, item: &VttCardView) -> UiChild {
    if let Some(held) = sheet::view_of(item) {
        let body = sheet::draw(ui, view, item, &held);
        return Box::new(el("div", body).attr("class", "campaign-card"));
    }
    use isocosm_core::encounter_board as board;
    let mut children: Vec<UiChild> = vec![Box::new(
        el("div", text(capital(&item.title))).attr("class", "campaign-card-title"),
    )];
    children.extend(
        item.badges
            .iter()
            .filter(|badge| words::shown_badge(badge) && *badge != board::BADGE)
            .map(|badge| {
                Box::new(el("span", text(badge.clone())).attr("class", "campaign-badge")) as UiChild
            }),
    );
    children.extend(
        item.values
            .iter()
            .filter(|value| !matches!(value.label.as_str(), board::VALUE | board::HUNK_VALUE))
            .filter_map(|value| {
                if value.label == ITEM_APPEARANCE {
                    return item_appearance(ui, &value.value);
                }
                let (label, held) = words::shown_value(&value.label, &value.value)?;
                Some(Box::new(
                    el("div", (text(format!("{label}: ")), text(held))).attr("class", "campaign-value"),
                ) as UiChild)
            }),
    );
    let actions: Vec<UiChild> = item
        .actions
        .iter()
        .map(|action| action_control(ui, view, item, action))
        .collect();
    if !actions.is_empty() {
        children.push(Box::new(el("div", actions).attr("class", "campaign-actions")));
    }
    Box::new(el("div", children).attr("class", "campaign-card"))
}

pub(crate) fn character(ui: &UiState, view: &VttProjectionView, item: &VttCardView) -> Vec<UiChild> {
    match sheet::view_of(item) {
        Some(held) => sheet::draw(ui, view, item, &held),
        None => vec![card(ui, view, item)],
    }
}

const LINEAGE:&str="mesocosm:played-turn";
const CHARACTER:&str="eponym:next-life";
const PRIMARY: [&str; 5] =
    [crate::table_map::MAP, words::SHEETS, crate::table_map::STORY,LINEAGE,CHARACTER];

pub(crate) fn tabs(ui: &UiState) -> Vec<UiChild> {
    let find = |id: &str| ui.vtt_projections.iter().find(|view| view.id == id);
    let chosen = ui.vtt_selected_projection.as_str();
    let story = ui.table_map.side == crate::table_map::Side::Story;
    let mut tabs = Vec::new();
    if find(crate::table_map::MAP).is_some() {
        tabs.push(tab("Table", chosen == crate::table_map::MAP && !story && !ui.drafts.open, |ui| {
            ui.open_map(false);
        }));
    }
    for id in [LINEAGE,CHARACTER] {
        if let Some(view)=find(id){tabs.push(page_tab(ui,view));}
    }
    if let Some(sheets) = find(words::SHEETS) {
        tabs.push(page_tab(ui, sheets));
    }
    if find(crate::table_map::MAP).is_some() {
        tabs.push(tab("Story", chosen == crate::table_map::MAP && story && !ui.drafts.open, |ui| {
            ui.open_map(true);
        }));
    }
    tabs
}

pub(crate) fn sections(ui: &UiState) -> Vec<UiChild> {
    let mut out: Vec<_> = ui.vtt_projections.iter()
        .filter(|view| !PRIMARY.contains(&view.id.as_str()))
        .map(|view| page_tab(ui, view)).collect();
    if ui.drafts.pane.is_some() {
        out.push(drafts::tab(ui.drafts.open));
    }
    out
}

pub(crate) fn panel(ui: &UiState) -> Option<UiChild> {
    if ui.vtt_selected_projection == crate::table_map::MAP && !ui.drafts.open {
        None
    } else { page(ui, Vec::new()) }
}

pub(crate) fn standalone(ui: &UiState) -> Option<UiChild> {
    let mut tabs = tabs(ui);
    tabs.extend(sections(ui));
    page(ui, vec![Box::new(el("div", tabs).attr("class", "campaign-tabs"))])
}

fn page(ui:&UiState, mut body:Vec<UiChild>) -> Option<UiChild> {
    if let Some(pane) = &ui.drafts.pane
        && (ui.drafts.open || ui.vtt_projections.is_empty()) {
        body.extend(drafts::review(ui, pane));
    } else if let Some(selected) = ui.vtt_projections.iter()
        .find(|view| view.id == ui.vtt_selected_projection)
        .or_else(|| ui.vtt_projections.first()) {
        if selected.id == "vtt:authoring" && ui.table_map.shown.as_ref().is_some_and(|s| s.map.gm) {
            body.push(super::go("Edit world", |ui| ui.world_request = Some(crate::world_editor::WorldRequest::Open)));
        }
        if matches!(selected.id.as_str(),LINEAGE|CHARACTER) {
            body.extend(super::modes::controls(ui,selected.id==CHARACTER));
        }
        body.extend(selected.cards.iter().map(|item| card(ui, selected, item)));
    } else if !ui.invited_table {
        return None;
    }
    body.push(Box::new(el("div",text(plain_words(&ui.status))).attr("class","campaign-status")));
    Some(Box::new(el("div",body).attr("class","campaign-panel")))
}
