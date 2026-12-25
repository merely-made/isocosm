use super::{Shown, button, go, line, named, palette, row};
use crate::table_map::build::{Making, Shaping};
use crate::table_map::{Tool, ToolShape};
use crate::{UiChild, UiState, fields};
use cambium::{clickable, el, text};
use isocosm_core::table_map::{
    CATALOG_VALUE, MapPlayer, PieceKind, STRUCTURES_VALUE, Structure,
};
use serde_json::{Value, json};
use std::rc::Rc;

const SIZES: [(i64, &str); 4] = [(1, "1 ft"), (2, "2 ft"), (5, "5 ft"), (10, "10 ft")];
const HEIGHTS: [i64; 4] = [5, 10, 15, 20];
const BRUSHES: [i64; 5] = [1, 2, 4, 6, 10];
const STRENGTHS: [(u8, &str); 3] = [(1, "Gently"), (2, "Firmly"), (5, "Hard")];
const DEPTHS: [u8; 4] = [1, 2, 3, 5];
const SHOWN_ITEMS: usize = 12;

fn held<T: serde::de::DeserializeOwned + Default>(ui: &UiState, label: &str) -> T {
    let view = ui.vtt_projections.iter().find(|view| view.id == crate::table_map::MAP);
    let value = view
        .into_iter()
        .flat_map(|view| &view.cards)
        .flat_map(|card| &card.values)
        .find(|value| value.label == label);
    value
        .and_then(|value| serde_json::from_str(&value.value).ok())
        .unwrap_or_default()
}

fn choices(children: impl Iterator<Item = UiChild>) -> UiChild {
    row(children.collect())
}

pub(super) fn panel(ui: &UiState, shown: &Shown) -> Vec<UiChild> {
    let tools = &ui.table_map.tool;
    let tool = tools.tool;
    let mut out = vec![line("map-head", "Tool")];
    out.push(choices(Tool::ALL.into_iter().map(|next| {
        button(next.label(), tool == next, move |ui| ui.table_map.tool.tool = next)
    })));
    out.push(line("map-help", tool.help()));
    match tool {
        Tool::Place | Tool::Remove | Tool::Paint | Tool::Loosen => blocks(ui, &mut out),
        Tool::Select => objects(ui, shown, &mut out),
        Tool::Make => make(ui, shown, &mut out),
        Tool::Copy => copy(ui, &mut out),
        Tool::Land => land(ui, &mut out),
        Tool::Water => water(ui, &mut out),
    }
    out.push(row(vec![
        super::ask("Undo", "vtt.map-undo", Value::Null),
        super::ask("Redo", "vtt.map-redo", Value::Null),
    ]));
    if matches!(tool, Tool::Place | Tool::Paint) {
        out.push(line("map-head", "Material"));
        let chosen = ui.map_material(shown);
        out.push(materials(shown, chosen, |ui, index| ui.table_map.tool.material = index));
    }
    if shown.map.gm {
        out.extend(rights(shown));
    }
    out
}

fn blocks(ui: &UiState, out: &mut Vec<UiChild>) {
    let tools = &ui.table_map.tool;
    if tools.tool != Tool::Paint {
        out.push(line("map-head", "Shape"));
        out.push(choices(ToolShape::ALL.into_iter().map(|shape| {
            let on = tools.shape == shape;
            button(shape.label(), on, move |ui| ui.table_map.tool.shape = shape)
        })));
    }
    out.push(line("map-head", "Block size"));
    out.push(choices(SIZES.into_iter().map(|(size, label)| {
        button(label, tools.size == size, move |ui| ui.table_map.tool.size = size)
    })));
    if tools.shape == ToolShape::Walls && tools.tool != Tool::Paint {
        heights(ui, "Wall height", out);
    }
}

fn heights(ui: &UiState, title: &'static str, out: &mut Vec<UiChild>) {
    let held = ui.table_map.tool.height;
    out.push(line("map-head", title));
    out.push(choices(HEIGHTS.into_iter().map(|height| {
        button(format!("{height} ft"), held == height, move |ui| {
            ui.table_map.tool.height = height;
        })
    })));
}

fn objects(ui: &UiState, shown: &Shown, out: &mut Vec<UiChild>) {
    let chosen = ui.table_map.tool.chosen;
    let Some(object) = shown.objects.iter().find(|object| chosen == Some(object.id)) else {
        if shown.objects.is_empty() {
            out.push(line("map-help", "There are no loose objects in view."));
        }
        return;
    };
    let name = if object.name.is_empty() { "Loose object" } else { &object.name };
    out.push(line("map-head", name));
    let id = object.id;
    let change = move |label: &str, change: Value| {
        button(label, false, move |ui| ui.change_object(id, change.clone()))
    };
    out.push(row(vec![
        change("Turn left", json!({ "Turn": 1 })),
        change("Turn right", json!({ "Turn": 3 })),
    ]));
    out.push(row(vec![
        change("Fix into the ground", json!("Set")),
        change("Take away", json!("Remove")),
    ]));
}

fn make(ui: &UiState, shown: &Shown, out: &mut Vec<UiChild>) {
    let tools = &ui.table_map.tool;
    out.push(line("map-head", "Ready made"));
    out.push(choices(PieceKind::ALL.into_iter().map(|kind| {
        let on = tools.making == Making::Piece(kind);
        button(kind.label(), on, move |ui| ui.table_map.tool.choose_piece(kind))
    })));
    if let Making::Piece(kind) = tools.making {
        piece(ui, shown, kind, out);
    }
    saved(ui, shown, out);
    items(ui, out);
    if tools.making != Making::Nothing {
        out.push(line("map-head", "Facing"));
        let turns = tools.turns;
        let mut ends = vec![button("Turn", false, |ui| {
            ui.table_map.tool.turns = (ui.table_map.tool.turns + 1) % 4;
        })];
        if !matches!(tools.making, Making::Item(_)) {
            let loose = tools.loose;
            ends.push(button("Keep it loose", loose, move |ui| {
                ui.table_map.tool.loose = !loose;
            }));
        }
        out.push(row(ends));
        out.push(line("map-help", format!("Turned {} degrees", u16::from(turns) * 90)));
    }
}

fn piece(ui: &UiState, shown: &Shown, kind: PieceKind, out: &mut Vec<UiChild>) {
    let tools = &ui.table_map.tool;
    for (axis, name) in kind.axes().into_iter().enumerate() {
        let Some(name) = name else { continue };
        let mut sizes = vec![line("map-size-name", format!("{name}: {} ft", tools.piece[axis]))];
        sizes.extend([-5, -1, 1, 5].into_iter().map(|by: i8| {
            named(format!("{by:+}"), format!("{name} {by:+}"), false, move |ui| {
                ui.table_map.tool.resize(axis, by);
            })
        }));
        out.push(Box::new(el("div", sizes).attr("class", "map-row map-sizes")));
    }
    let [main, trim] = tools.materials_of(shown, kind);
    out.push(line("map-head", "Main material"));
    out.push(materials(shown, main, |ui, index| ui.table_map.tool.main = index));
    out.push(line("map-head", "Second material"));
    out.push(materials(shown, trim, |ui, index| ui.table_map.tool.trim = index));
}

fn saved(ui: &UiState, shown: &Shown, out: &mut Vec<UiChild>) {
    let saved: Vec<Structure> = held(ui, STRUCTURES_VALUE);
    if saved.is_empty() {
        return;
    }
    out.push(line("map-head", "Saved copies"));
    let making = &ui.table_map.tool.making;
    let chosen = match making {
        Making::Saved(held) => Some(held.name.clone()),
        _ => None,
    };
    let lent = saved
        .iter()
        .find(|held| chosen.as_deref() == Some(held.name.as_str()))
        .is_some_and(|held| held.shared);
    out.push(choices(saved.into_iter().map(|structure| {
        let on = chosen.as_deref() == Some(structure.name.as_str());
        let structure = Rc::new(structure);
        button(structure.name.clone(), on, move |ui| {
            ui.table_map.tool.making = Making::Saved(structure.clone());
            ui.table_map.tool.loose = false;
        })
    })));
    if let Some(name) = chosen {
        let mut actions = Vec::new();
        if shown.map.gm {
            let payload = json!({ "name": name, "shared": !lent });
            actions.push(button("Builders may use it", lent, move |ui| {
                ui.request_map("vtt.map-share-copy", payload.clone());
            }));
        }
        actions.push(button(format!("Forget {name}"), false, move |ui| {
            ui.table_map.tool.making = Making::Nothing;
            ui.request_map("vtt.map-forget", json!(name));
        }));
        out.push(row(actions));
    }
}

fn items(ui: &UiState, out: &mut Vec<UiChild>) {
    out.push(line("map-head", "Items"));
    out.push(fields::field("build:item", "Name an item, or search the list"));
    let typed = ui.fields.text("build:item").trim().to_owned();
    if let Making::Item(name) = &ui.table_map.tool.making {
        out.push(line("map-help", format!("Putting down: {name}")));
    }
    if !typed.is_empty() {
        let name = typed.clone();
        out.push(row(vec![go(&format!("Use the name {typed}"), move |ui| {
            ui.table_map.tool.making = Making::Item(name.clone());
        })]));
    }
    let catalog: Vec<String> = held(ui, CATALOG_VALUE);
    let wanted = typed.to_lowercase();
    let found = catalog
        .into_iter()
        .filter(|name| name.to_lowercase().contains(&wanted))
        .take(SHOWN_ITEMS);
    out.push(choices(found.map(|name| {
        let on = ui.table_map.tool.making == Making::Item(name.clone());
        button(name.clone(), on, move |ui| {
            ui.table_map.tool.making = Making::Item(name.clone());
        })
    })));
}

fn copy(ui: &UiState, out: &mut Vec<UiChild>) {
    out.push(line("map-head", "Block size"));
    out.push(choices(SIZES.into_iter().map(|(size, label)| {
        let on = ui.table_map.tool.size == size;
        button(label, on, move |ui| ui.table_map.tool.size = size)
    })));
    heights(ui, "At least this tall", out);
    let Some([min, max]) = ui.table_map.tool.copied else {
        return;
    };
    let Some(shown) = ui.table_map.shown.as_ref() else { return };
    let long = [0, 1, 2].map(|k| shown.length(max[k] - min[k]));
    let marked = format!("Marked {} × {}, {} high", long[0], long[2], long[1]);
    out.push(line("map-help", marked));
    out.push(fields::field("build:copy", "Name of the copy"));
    out.push(row(vec![go("Keep this copy", |ui| ui.keep_copy())]));
}

fn brushes(ui: &UiState, out: &mut Vec<UiChild>) {
    let held = ui.table_map.tool.radius;
    out.push(line("map-head", "Brush"));
    out.push(choices(BRUSHES.into_iter().map(|radius| {
        button(format!("{} ft wide", radius * 2 + 1), held == radius, move |ui| {
            ui.table_map.tool.radius = radius;
        })
    })));
}

fn land(ui: &UiState, out: &mut Vec<UiChild>) {
    let tools = &ui.table_map.tool;
    out.push(line("map-head", "Change"));
    out.push(choices(Shaping::ALL.into_iter().map(|shaping| {
        let on = tools.shaping == shaping;
        button(shaping.label(), on, move |ui| ui.table_map.tool.shaping = shaping)
    })));
    brushes(ui, out);
    if matches!(tools.shaping, Shaping::Raise | Shaping::Lower) {
        out.push(line("map-head", "How much"));
        out.push(choices(STRENGTHS.into_iter().map(|(step, label)| {
            let on = tools.step == step;
            button(label, on, move |ui| ui.table_map.tool.step = step)
        })));
    }
}

fn water(ui: &UiState, out: &mut Vec<UiChild>) {
    let tools = &ui.table_map.tool;
    let drain = tools.drain;
    out.push(row(vec![
        button("Fill", !drain, |ui| ui.table_map.tool.drain = false),
        button("Drain", drain, |ui| ui.table_map.tool.drain = true),
    ]));
    brushes(ui, out);
    if !drain {
        out.push(line("map-head", "Depth"));
        out.push(choices(DEPTHS.into_iter().map(|depth| {
            let on = tools.depth == depth;
            button(format!("{depth} ft"), on, move |ui| ui.table_map.tool.depth = depth)
        })));
    }
}

fn materials(shown: &Shown, chosen: u16, pick: fn(&mut UiState, u16)) -> UiChild {
    let materials = shown.map.materials.iter().enumerate();
    let offered = materials.filter(|(index, key)| {
        *index <= usize::from(palette::LARGEST)
            && (key.starts_with("build:") || matches!(key.as_str(), "world:soil" | "world:rock"))
    });
    choices(offered.map(|(index, key)| swatch(index as u16, key, chosen, pick)))
}

fn swatch(index: u16, key: &str, chosen: u16, pick: fn(&mut UiState, u16)) -> UiChild {
    let [r, g, b] = palette::colour(key);
    let label = palette::label(key);
    let class = if index == chosen { "map-swatch map-swatch-on" } else { "map-swatch" };
    Box::new(clickable(
        el(
            "button",
            (
                el("span", ())
                    .attr("class", "map-chip")
                    .attr("style", format!("background-color: rgb({r},{g},{b});")),
                el("span", text(label.clone())),
            ),
        )
        .attr("type", "button")
        .attr("class", class)
        .attr("aria-label", label),
        move |ui: &mut UiState, _| pick(ui, index),
    ))
}

fn rights(shown: &Shown) -> Vec<UiChild> {
    let others: Vec<&MapPlayer> = shown.map.players.iter().filter(|p| !p.gm).collect();
    if others.is_empty() {
        return Vec::new();
    }
    let site = shown.map.site;
    let mut out = vec![line("map-head", "Who may build")];
    for player in others {
        let id = player.participant;
        let here = player.builds && player.region == Some(site);
        let everywhere = player.builds && player.region.is_none();
        let ask = |label: &str, on: bool, payload: Value| {
            button(label, on, move |ui| ui.request_map("vtt.map-builder", payload.clone()))
        };
        out.push(line("map-help", player.name.clone()));
        out.push(row(vec![
            ask("Not at all", !player.builds, json!({ "player": id, "may": false })),
            ask("Anywhere", everywhere, json!({ "player": id, "may": true })),
            ask("This region", here, json!({ "player": id, "may": true, "site": site })),
        ]));
    }
    out
}

pub(super) fn labels(ui: &UiState, shown: &Shown) -> Vec<UiChild> {
    let named = shown.objects.iter().filter(|object| {
        !object.name.is_empty() && object.cells.iter().any(|(at, _)| shown.seen(*at))
    });
    named
        .filter_map(|object| {
            let top = object.cells.iter().map(|(at, _)| at[1]).max()?;
            let middle = isocosm_core::table_map::anchor(object.cells.iter().map(|(at, _)| *at))?;
            let point = shown.local([middle[0], top + 1, middle[2]]).map(|v| v as f32 + 0.5);
            let (x, y) = ui.map_pixel(point)?;
            let left = x - object.name.chars().count() as f32 * 3.2 - 6.;
            let tag: UiChild = Box::new(
                el("div", text(object.name.clone()))
                    .attr("class", "map-tag")
                    .attr("style", format!("left: {left}px; top: {}px;", y - 18.)),
            );
            Some(tag)
        })
        .collect()
}
