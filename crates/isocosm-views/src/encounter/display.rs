// SPDX-License-Identifier: MIT OR Apache-2.0
//! Terrain and moving voxels belong to the single scene leaf. The DOM
//! supplies only the input, settled markers, token labels and controls.
use super::*;
use crate::UiChild;
use cambium::{
    PointerButton, PointerEvent, PointerPhase, clickable, custom_leaf, el, on_pointer, text,
};
use std::collections::BTreeSet;

pub(crate) fn shatter(item: &VttCardView) -> bool {
    item.actions
        .iter()
        .any(|a| a.id.starts_with("vtt.shatter-") && a.requires_payload())
}

/// A landing is a point for an area spell, not an object or the ground
/// just beneath it. This works on the old board without any solid layer.
pub(crate) fn landing(
    view: &VttProjectionView,
    item: &VttCardView,
    at: Cell,
    style: String,
) -> UiChild {
    let label = format!("Aim Shatter at {at:?}");
    let cut = (view.epoch, view.revision);
    let card = item.id.clone();
    Box::new(clickable(
        el("button", ())
            .attr("class", "tile vtt-point")
            .attr("type", "button")
            .attr("aria-label", label.clone())
            .attr("title", label)
            .attr("style", style),
        move |ui: &mut UiState, _| {
            if ui.vtt_selected_projection == TABLE
                && !ui.drafts.open
                && ui.vtt_projections.iter().any(|v| {
                    v.id == TABLE
                        && (v.epoch, v.revision) == cut
                        && v.cards.iter().any(|c| c.id == card && shatter(c))
                })
            {
                ui.select_cell(
                    &card,
                    Some(Target {
                        at,
                        material: None,
                        id: None,
                    }),
                );
            }
        },
    ))
}

pub(crate) fn render(
    ui: &UiState,
    view: &VttProjectionView,
    item: &VttCardView,
) -> Option<(UiChild, BTreeSet<String>)> {
    if view.id != TABLE {
        return None;
    }
    let picture = ui.encounters.cards.get(&item.id)?;
    let [w, h] = SIZE;
    let mut nodes = Vec::<UiChild>::new();
    let size = format!("width:{w}px;height:{h}px;");
    let shown = picture.clone();
    nodes.push(Box::new(on_pointer(
        custom_leaf::<UiState, ()>(picture.key, w, h)
            .attr("role", "img")
            .attr("class", "vtt-scene")
            .attr("style", size.clone())
            .attr(
                "aria-label",
                "Disclosed terrain and objects. Select a settled cell to inspect and aim.",
            ),
        move |ui: &mut UiState, event: PointerEvent| {
            if matches!(
                (event.phase, event.button),
                (PointerPhase::Down, PointerButton::Primary)
            ) {
                ui.aim(&shown, shown.pick(event.local));
            }
        },
    )));
    // Preserve PF2e's advertised, keyboard-reachable strides. The destination
    // is the landing cell, not the underlying terrain's occupied voxel.
    let actions: BTreeMap<_, _> = item
        .actions
        .iter()
        .filter(|a| !a.requires_payload())
        .map(|a| (&a.id, a))
        .collect();
    let mut strides = BTreeSet::new();
    for cell in &picture.board.cells {
        let Some((x, y)) = picture.pixel(cell.at, 0.) else {
            continue;
        };
        let Some(action) = cell.stride.as_ref().and_then(|id| actions.get(id)) else {
            if shatter(item) {
                nodes.push(landing(
                    view,
                    item,
                    cell.at,
                    format!("left:{}px;top:{}px;width:8px;height:6px;", x - 4., y - 3.),
                ));
            }
            continue;
        };
        let (id, card, cut) = (action.id.clone(), item.id.clone(), picture.cut);
        strides.insert(id.clone());
        nodes.push(Box::new(clickable(
            el(
                "button",
                el("span", ()).attr("class", "vtt-board-stride-mark"),
            )
            .attr("class", "tile vtt-board-cell vtt-board-stride")
            .attr("type", "button")
            .attr("aria-label", action.label.clone())
            .attr("title", action.label.clone())
            .attr("data-native-at", format!("{:?}", cell.at))
            .attr(
                "style",
                format!("left:{}px;top:{}px;width:14px;height:9px;", x - 7., y - 4.5),
            ),
            move |ui: &mut UiState, _| ui.request_vtt_action(TABLE, &card, &id, cut),
        )));
    }
    let mut legend = Vec::new();
    for (i, t) in picture.board.tokens.iter().enumerate() {
        let number = (i + 1).to_string();
        let mut name = if t.active {
            format!("{} (current turn)", t.name)
        } else {
            t.name.clone()
        };
        if let Some((x, y)) = picture.pixel(t.at, 0.) {
            let class = if t.active {
                "vtt-board-token vtt-board-turn"
            } else {
                "vtt-board-token"
            };
            nodes.push(Box::new(
                el("div", text(number.clone()))
                    .attr("class", class)
                    .attr("aria-label", name.clone())
                    .attr("data-body", t.body.to_string())
                    .attr("data-native-at", format!("{:?}", t.at))
                    .attr("style", format!("left:{}px;top:{}px;", x - 8., y - 12.)),
            ));
        } else {
            name.push_str(&format!(" · outside this view at {:?}", t.at));
        }
        legend.push(format!("{number}  {name}"));
    }
    let selected = ui
        .encounters
        .selected
        .as_ref()
        .filter(|(card, t)| card == &picture.card && ui.vtt_action_payload.text() == t.json())
        .map(|(_, t)| *t);
    // One keyboard stop per object. Any of its cells (and the terrain)
    // can be picked precisely through the scene. Never target a 'from'.
    let mut marked = BTreeSet::new();
    for target in picture.targets().filter(|t| t.id.is_some()) {
        let id = target.id?;
        if !marked.insert(id) {
            continue;
        }
        let target = selected.filter(|t| t.id == Some(id)).unwrap_or(target);
        let Some((x, y)) = picture.pixel(target.at, 0.5) else {
            continue;
        };
        let label = format!("Inspect settled {}", target.description());
        let p = picture.clone();
        let class = if Some(target) == selected {
            "vtt-object vtt-aimed"
        } else {
            "vtt-object"
        };
        nodes.push(Box::new(clickable(
            el("button", ())
                .attr("class", class)
                .attr("type", "button")
                .attr("aria-label", label.clone())
                .attr("title", label)
                .attr("data-native-at", format!("{:?}", target.at))
                .attr("data-object", id.to_string())
                .attr("style", format!("left:{}px;top:{}px;", x - 6., y - 6.)),
            move |ui: &mut UiState, _| ui.aim(&p, Some(target)),
        )));
    }
    if let Some((x, y)) = selected
        .filter(|t| t.id.is_none())
        .and_then(|t| picture.pixel(t.at, if t.material.is_some() { 1. } else { 0. }))
    {
        nodes.push(Box::new(
            el("span", ()).attr("class", "vtt-object vtt-aimed").attr(
                "style",
                format!("pointer-events:none;left:{}px;top:{}px;", x - 6., y - 6.),
            ),
        ));
    }
    let target = selected.map_or_else(
        || "Select terrain or an object to inspect. Rings mark settled targets.".to_owned(),
        |t| format!("Aiming at {}", t.description()),
    );
    let canvas = el("div", nodes)
        .attr("class", "vtt-board-canvas")
        .attr("style", size);
    let viewport = el("div", canvas)
        .attr("class", "vtt-board-viewport")
        .attr("role", "group")
        .attr("aria-label", item.title.clone());
    let legend = el("div", text(legend.join("    ·    "))).attr("class", "vtt-board-legend");
    let target = el("div", text(target))
        .attr("class", "vtt-target")
        .attr("role", "status");
    let stride = (!strides.is_empty())
        .then(|| el("div", text("Select a marked square to Stride.")).attr("class", "vtt-value"));
    Some((
        Box::new(el("div", (viewport, target, legend, stride))),
        strides,
    ))
}
