use super::{Dropping, LEAF, Shown, Side, palette};
use crate::{UiChild, UiState, VttProjectionView};
use cambium::{
    HoverEvent, HoverPhase, PointerButton, PointerEvent, PointerPhase, TextInput, WheelEvent,
    caret_text_field, clickable, custom_leaf, el, lens, on_hover, on_pointer, on_wheel, text,
};
use isocosm_core::table_map::{MapPerson, OPEN_VALUE};
use serde_json::{Value, json};

pub(crate) mod panels;
mod build;
mod fight;
mod files;
mod living;
mod look;
mod muster;
mod people;
pub(super) mod results;
mod share;
mod sheet;
mod story;
pub use files::{FileAsk, FileRequest, FilesUi, FolderFile};
use people::people;
pub use share::{FriendRow, Outgoing, ShareRequest, ShareUi, ShareView, ShareWay};
pub(crate) use share::screen as join_screen;
pub use story::StoryUi;

pub(crate) const SIDE_W: f32 = 288.;
pub(crate) const TOP_H: f32 = 40.;

pub(crate) const CSS: &str = r#"
.map-top { position: absolute; left: 0; top: 0; right: 0; height: 40px; display: flex; align-items: center; gap: 6px; padding: 0 12px; background-color: #1b1e27; border-bottom: 1px solid #2c3347; }
.map-title { font-size: 15px; font-weight: bold; color: #e8ebf2; margin-right: 10px; white-space: nowrap; }
.map-place { font-size: 12px; color: #8a90a0; margin-right: 10px; white-space: nowrap; }
.map-side { position: absolute; left: 0; top: 40px; bottom: 0; width: 288px; box-sizing: border-box; overflow-y: auto; padding: 10px 12px; background-color: #1b1e27; border-right: 1px solid #2c3347; }
.map-board { position: absolute; left: 288px; top: 40px; overflow: hidden; }
.map-ground { position: absolute; left: 0; top: 0; cursor: crosshair; }
.map-row { display: flex; flex-wrap: wrap; gap: 5px; margin: 6px 0; align-items: center; }
.map-sizes { flex-wrap: nowrap; margin: 4px 0; }
.map-sizes .map-button { padding: 4px 6px; }
.map-size-name { flex: 1; font-size: 12px; color: #aeb8cf; }
.map-sides { flex-wrap: nowrap; gap: 3px; margin-top: 0; }
.map-sides .map-button { flex: 1 1 auto; padding: 5px 4px; text-align: center; }
.map-head { font-size: 11px; color: #8a90a0; margin-top: 14px; text-transform: uppercase; letter-spacing: 1px; }
.map-help { font-size: 12px; color: #aeb8cf; margin: 4px 0; }
.map-notice { font-size: 13px; color: #f3e3b5; margin: 8px 0 4px; }
.map-button { font-size: 12px; color: #cfd3dd; background-color: #232734; border: 1px solid #343c52; border-radius: 3px; padding: 5px 9px; cursor: pointer; }
.map-button-on { color: #fff; background-color: #31527a; border-color: #4d79ab; }
.map-go { color: #eaffea; background-color: #2c6e49; border-color: #3c8a5f; }
.map-swatch { display: flex; align-items: center; gap: 6px; width: 122px; box-sizing: border-box; font-size: 12px; color: #cfd3dd; padding: 4px 6px; border: 1px solid #232734; border-radius: 3px; cursor: pointer; }
.map-swatch-on { border-color: #d6b36a; color: #fff; background-color: #232734; }
.map-chip { width: 16px; height: 16px; border-radius: 2px; border: 1px solid #0c0e13; }
.map-look { width: 96px; height: 120px; background-color: #14161c; background-position: center; background-repeat: no-repeat; background-size: contain; image-rendering: pixelated; border: 1px solid #2c3347; border-radius: 3px; }
.map-colour { width: 22px; height: 22px; padding: 0; border: 2px solid #0c0e13; border-radius: 3px; cursor: pointer; }
.map-colour-on { border-color: #d6b36a; }
.map-person { display: block; width: 100%; box-sizing: border-box; text-align: left; font-size: 13px; color: #cfd3dd; padding: 6px 8px; border: 1px solid #2c3347; border-radius: 3px; margin: 4px 0; cursor: pointer; background-color: #151923; }
.map-person-on { border-color: #d6b36a; color: #fff; }
.map-person-sub { font-size: 11px; color: #8a90a0; }
.map-name-field { box-sizing: border-box; display: flex; align-items: center; min-height: 28px; padding: 4px 8px; margin: 6px 0; background-color: #232734; border: 1px solid #343c52; border-radius: 3px; }
.map-name-field [role="textbox"] { flex: 1; color: #e8ebf2; background-color: transparent; border: 0; font-size: 13px; }
.map-tag { position: absolute; font-size: 11px; color: #e8ebf2; background-color: rgba(16,18,24,0.72); border-radius: 3px; padding: 1px 6px; white-space: nowrap; }
.map-tag-on { color: #14161c; background-color: #d6b36a; }
.map-tag-turn { color: #14161c; background-color: #9fd48a; }
.map-step { position: absolute; width: 8px; height: 4px; border-radius: 4px; background-color: rgba(159,212,138,0.75); }
.map-hint { position: absolute; left: 12px; bottom: 10px; font-size: 12px; color: #cfd3dd; background-color: rgba(16,18,24,0.72); border-radius: 3px; padding: 4px 8px; }
.map-status { position: absolute; right: 12px; bottom: 10px; font-size: 12px; color: #9fd48a; background-color: rgba(16,18,24,0.72); border-radius: 3px; padding: 4px 8px; }
.story-line { margin: 5px 0; padding: 4px 7px; border-left: 2px solid #343c52; }
.story-narration { border-left-color: #d6b36a; }
.story-whisper { border-left-color: #8d6ab8; }
.story-who { font-size: 11px; color: #8a90a0; }
.story-words { font-size: 13px; color: #cfd3dd; white-space: pre-wrap; }
.story-entry { display: block; width: 100%; text-align: left; }
.map-tools { position: absolute; left: 12px; bottom: 38px; display: flex; gap: 5px; }
.map-log { position: absolute; left: 12px; bottom: 76px; width: 420px; max-width: 48%; padding: 6px 10px; background-color: rgba(27,30,39,0.94); border: 1px solid #2c3347; border-radius: 4px; }
.map-fight { position: absolute; left: 12px; right: 12px; top: 8px; display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding: 6px 10px; background-color: rgba(27,30,39,0.94); border: 1px solid #2c3347; border-radius: 4px; }
.map-fight-narrow { right: 308px; }
.map-fight-head { font-size: 13px; font-weight: bold; color: #e8ebf2; margin-right: 6px; }
.map-fighter { font-size: 12px; color: #cfd3dd; padding: 3px 8px; border: 1px solid #343c52; border-radius: 3px; }
.map-fighter-turn { color: #14161c; background-color: #9fd48a; border-color: #9fd48a; }
.map-fighter-down { color: #6f7687; text-decoration: line-through; }
.map-fight-left { font-size: 12px; color: #d6b36a; }
.map-sheet { position: absolute; right: 12px; top: 48px; max-height: 86%; width: 284px; box-sizing: border-box; overflow-y: auto; padding: 10px 12px; background-color: rgba(27,30,39,0.96); border: 1px solid #2c3347; border-radius: 4px; }
"#;

fn button(
    label: impl Into<String>,
    on: bool,
    act: impl Fn(&mut UiState) + 'static,
) -> UiChild {
    let label = label.into();
    named(label.clone(), label, on, act)
}

fn named(
    words: String,
    label: String,
    on: bool,
    act: impl Fn(&mut UiState) + 'static,
) -> UiChild {
    let class = if on { "map-button map-button-on" } else { "map-button" };
    Box::new(clickable(
        el("button", text(words))
            .attr("type", "button")
            .attr("class", class)
            .attr("aria-pressed", if on { "true" } else { "false" })
            .attr("aria-label", label),
        move |ui: &mut UiState, _| act(ui),
    ))
}

fn go(label: &str, act: impl Fn(&mut UiState) + 'static) -> UiChild {
    Box::new(clickable(
        el("button", text(label.to_owned()))
            .attr("type", "button")
            .attr("class", "map-button map-go")
            .attr("aria-label", label.to_owned()),
        move |ui: &mut UiState, _| act(ui),
    ))
}

fn ask(label: &str, action: &'static str, payload: Value) -> UiChild {
    button(label, false, move |ui| ui.request_map(action, payload.clone()))
}

fn row(children: Vec<UiChild>) -> UiChild {
    Box::new(el("div", children).attr("class", "map-row"))
}

fn line(class: &'static str, words: impl Into<String>) -> UiChild {
    Box::new(el("div", text(words.into())).attr("class", class))
}

fn board(ui: &UiState, shown: &Shown) -> UiChild {
    let (width, height) = ui.map_size();
    let size = format!("width: {width}px; height: {height}px;");
    let ground = custom_leaf::<UiState, ()>(LEAF, width as u32, height as u32)
        .attr("class", "map-ground")
        .attr("role", "img")
        .attr("aria-label", "The map. Click to select, right-click to walk there.")
        .attr("style", size.clone());
    let ground = on_hover(ground, |ui: &mut UiState, event: HoverEvent| match event.phase {
        HoverPhase::Enter | HoverPhase::Move => ui.map_hover(Some(event.local)),
        HoverPhase::Leave => ui.map_hover(None),
    });
    let ground = on_wheel(ground, |ui: &mut UiState, event: WheelEvent| {
        event.prevent_default();
        ui.table_map.camera.zoom((event.delta.1 / 60.).clamp(-2., 2.));
    });
    let ground = on_pointer(ground, |ui: &mut UiState, event: PointerEvent| {
        match (event.phase, event.button) {
            (PointerPhase::Down, PointerButton::Primary) => ui.map_press(event.local),
            (PointerPhase::Down, PointerButton::Secondary) => ui.map_walk(event.local),
            (PointerPhase::Down, PointerButton::Auxiliary) => ui.map_pan_from(event.local),
            (PointerPhase::Move, _) => ui.map_drag(event.local),
            (PointerPhase::Up, _) => ui.map_release(event.local),
            (PointerPhase::Cancel, _) => ui.table_map.press = None,
        }
    });
    let mut nodes: Vec<UiChild> = vec![Box::new(ground)];
    for at in ui.map_steps() {
        let point = shown.local(at).map(|v| v as f32 + 0.5);
        if let Some((x, y)) = ui.map_pixel([point[0], point[1] - 0.5, point[2]]) {
            nodes.push(Box::new(
                el("div", ())
                    .attr("class", "map-step")
                    .attr("style", format!("left: {}px; top: {}px;", x - 4., y - 2.)),
            ));
        }
    }
    for person in &shown.map.people {
        let Some(at) = person.at.filter(|at| shown.seen(*at)) else { continue };
        let point = shown.local(at).map(|v| v as f32 + 0.5);
        let head = point[1] - 0.5 + (super::scene::PERSON_HEIGHT + 0.5) * shown.feet() as f32;
        let Some((x, y)) = ui.map_pixel([point[0], head, point[2]]) else {
            continue;
        };
        let class = if shown.map.turn == Some(person.body) {
            "map-tag map-tag-turn"
        } else if ui.table_map.selected == Some(person.body) {
            "map-tag map-tag-on"
        } else {
            "map-tag"
        };
        let left = x - person.name.chars().count() as f32 * 3.2 - 6.;
        nodes.push(Box::new(
            el("div", text(person.name.clone()))
                .attr("class", class)
                .attr("style", format!("left: {left}px; top: {}px;", y - 18.)),
        ));
    }
    nodes.extend(fight::strip(ui, shown));
    nodes.push(tools(ui, shown));
    nodes.extend(results::latest(ui, shown));
    nodes.extend(build::labels(ui, shown));
    nodes.push(line("map-hint", hint(ui, shown)));
    if !ui.status.is_empty() {
        nodes.push(line("map-status", crate::table_map::page::panels::plain_words(&ui.status)));
    }
    Box::new(el("div", nodes).attr("class", "map-board").attr("style", size))
}

fn tools(ui: &UiState, shown: &Shown) -> UiChild {
    let inside = shown.lid.is_some();
    let mut offered = vec![
        button("Follow", ui.table_map.follow, |ui| ui.toggle_follow()),
        button("Sightline", ui.table_map.sightline_cut, |ui| {
            ui.table_map.sightline_cut = !ui.table_map.sightline_cut;
        }),
        button("Turn view left", false, |ui| ui.table_map.camera.turn(-1)),
        button("Turn view right", false, |ui| ui.table_map.camera.turn(1)),
        button("Look inside", inside, |ui| ui.toggle_cutaway()),
    ];
    if inside {
        offered.push(button("Show less", false, |ui| ui.move_cutaway(-2)));
        offered.push(button("Show more", false, |ui| ui.move_cutaway(2)));
    }
    offered.extend(panels::sections(ui));
    Box::new(el("div", offered).attr("class", "map-tools"))
}

fn hint(ui: &UiState, shown: &Shown) -> String {
    match ui.table_map.dropping {
        Some(Dropping::File) => return "Click the map where it goes. Esc cancels.".into(),
        Some(Dropping::Corner) => return "Click a corner of the box. Esc cancels.".into(),
        Some(_) => return "Click the map to choose where they stand. Esc cancels.".into(),
        None => {},
    }
    if let Some(stroke) = ui.map_stroke() {
        let [min, max] = stroke.bounds();
        let long = [0, 1, 2].map(|k| shown.length(max[k] - min[k]));
        return format!("{} × {}, {} high", long[0], long[2], long[1]);
    }
    let chosen = ui.table_map.selected.and_then(|body| shown.person(body));
    if shown.map.turn.is_some() && chosen.is_none_or(|person| person.fighting) {
        return "A fight is on. Right-click a marked spot on your turn to move.".into();
    }
    if ui.follow_target().is_some() {
        return "W A S D or arrows to walk, Q and E to turn, F to look around freely.".into();
    }
    "Drag to look around, scroll to zoom, Q and E to turn, F to follow, C to look inside. Right-click to walk.".into()
}

fn regions(shown: &Shown) -> Vec<UiChild> {
    let map = &shown.map;
    let mut out = vec![line("map-head", "Regions")];
    if let Some(address) = map.regions.iter().find(|r| r.site == map.site).and_then(|r| r.address.as_deref()) {
        out.push(row(vec![
            line("map-help", address),
            button("Copy address", false, |ui| ui.table_map.copy_address = true),
        ]));
    }
    if map.regions.iter().any(|region| region.address.is_some()) {
        out.push(crate::fields::field("region:address", "Three-word address"));
        out.push(row(vec![go("Go to address", UiState::find_region)]));
    }
    let middle = map.side / 2;
    for region in &map.regions {
        let site = region.site;
        let mut choice = vec![button(region.name.clone(), site == map.site, move |ui| {
            ui.request_map("vtt.map-look", json!({ "site": site, "at": [middle, middle] }));
        })];
        if let Some(address) = region.address.as_ref().filter(|a| *a != &region.name) {
            choice.push(line("map-help", address.clone()));
        }
        out.push(Box::new(el("div", choice)));
    }
    out
}

fn waiting(ui: &UiState, view: &VttProjectionView) -> UiChild {
    let values = view.cards.first().map_or(&[][..], |card| &card.values);
    let said = values.iter().find(|held| held.label == "Waiting");
    let said = said.map_or(String::new(), |held| held.value.clone());
    if !values.iter().any(|held| held.label == OPEN_VALUE) {
        let mut body = vec![line("map-title", "No map here"), line("map-help", said)];
        body.push(line("map-help", ui.status.clone()));
        if ui.invited_table {
            body.extend(share::guest(ui));
        }
        return Box::new(el("div", body).attr("class", "map-side"));
    }
    let mut body = vec![line("map-title", "Join the map"), line("map-help", said)];
    let me = ui.table_map.open.me;
    for (id, name) in &ui.table_map.open.people {
        body.push(row(vec![ask(
            &format!("Play {name}"),
            "vtt.map-assign",
            json!({ "body": id, "player": me }),
        )]));
    }
    body.extend(people::newcomer(ui, None));
    body.extend(files::arrivals(ui));
    body.push(line("map-help", ui.status.clone()));
    if ui.invited_table {
        body.extend(share::guest(ui));
    }
    Box::new(el("div", body).attr("class", "map-side"))
}

fn sides(ui: &UiState, build: bool, gm:bool) -> UiChild {
    let on = ui.table_map.side;
    let offered = [
        (Side::People, "People"),
        (Side::Build, "Build"),
        (Side::Story, "Story"),
        (Side::World,"World tools"),
        (Side::Share, "Friends"),
        (Side::Files, "Files"),
    ];
    let authoring = ui.vtt_projections.iter().any(|v| v.id == "vtt:authoring");
    let offered = offered.into_iter().filter(|(side, _)| (build || *side != Side::Build)&&((gm && !authoring) || *side!=Side::World));
    let in_map = ui.vtt_selected_projection == super::MAP && !ui.drafts.open;
    let mut offered = offered
        .map(|(side, label)| button(label, in_map && on == side, move |ui| {ui.open_map(false); ui.table_map.side = side;}))
        .collect::<Vec<_>>();
    offered.extend(panels::sections(ui));
    Box::new(el("div", offered).attr("class", "map-row map-sides"))
}

pub(crate) fn root(ui: &UiState) -> Option<UiChild> {
    let view = ui.vtt_projections.iter().find(|view| view.id == super::MAP)?;
    let shown = ui.table_map.shown.clone();
    let place = view.cards.first().map_or("Map", |card| card.title.as_str());
    let campaign = ui.table_map.campaign.as_str();
    let mut top = match campaign {
        "" => vec![line("map-title", place)],
        _ => vec![line("map-title", campaign), line("map-place", place)],
    };
    top.extend(crate::table_map::page::panels::tabs(ui));
    if ui.net_mode == crate::NetMode::Remote && !ui.invited_table {
        top.push(button("Campaigns", false, |ui| ui.leave_requested = true));
    }
    let mut screen: Vec<UiChild> = vec![Box::new(el("div", top).attr("class", "map-top"))];
    let panel = panels::panel(ui);
    match &shown {
        None if panel.is_some() => {
            let mut side = vec![sides(ui, false, false)];
            side.extend(panel);
            screen.push(Box::new(el("div",side).attr("class","map-side")));
        }
        None if ui.table_map.side == Side::Story => {
            screen.push(Box::new(el("div", story::panel(ui, None)).attr("class", "map-side")));
        },
        None => screen.push(waiting(ui, view)),
        Some(shown) => {
            let mut side = vec![sides(ui, shown.map.build,shown.map.gm)];
            let in_map = panel.is_none();
            if let Some(panel) = panel {
                side.push(panel);
            } else { match ui.table_map.side {
                Side::Story => side.extend(story::panel(ui, Some(shown))),
                Side::World if shown.map.gm => {
                    side.push(line("map-head","World tools"));
                    side.push(line("map-help","Review the founding, change a body or compare a different past. Back returns to this table."));
                    side.push(go("Edit world",|ui|ui.world_request=Some(crate::world_editor::WorldRequest::Open)));
                },
                Side::World => side.push(line("map-help","Only a seated GM can change the world.")),
                Side::Share => side.extend(share::panel(ui, Some(shown))),
                Side::Files => side.extend(files::panel(ui, Some(shown))),
                Side::Build => side.extend(build::panel(ui, shown)),
                Side::People => {
                    side.extend(living::time(view));
                    side.extend(regions(shown));
                    side.extend(living::nearby(shown));
                    side.extend(people(ui, shown));
                },
            }}
            screen.push(Box::new(el("div", side).attr("class", "map-side")));
            screen.push(board(ui, shown));
            if in_map {screen.extend(sheet::beside(ui, shown));}
        },
    }
    Some(Box::new(el("div", screen).attr("class", "app map-family")))
}
