use super::*;
use crate::appearance::{LookDraft, colour_hex};
use isometer_mesh::bake::BakeParams;

const PICTURE: BakeParams = BakeParams { half_w: 6, cube_h: 6, facings: 4, margin: 2 };

#[derive(Clone, Copy)]
enum Draft {
    New,
    Worn,
}

fn draft(ui: &mut UiState, which: Draft) -> Option<&mut LookDraft> {
    match which {
        Draft::New => Some(&mut ui.table_map.look),
        Draft::Worn => ui.table_map.dressing.as_mut().map(|(_, look)| look),
    }
}

fn part(layer: &str) -> String {
    match layer.rsplit(':').next() {
        Some("") | None => "None".into(),
        Some(_) => palette::label(layer),
    }
}

fn picture(ui: &UiState, look: &LookDraft) -> UiChild {
    let baked = ui.appearance_bakes.uri(&ui.appearance, &look.input(), look.facing, &PICTURE);
    let style = baked.map_or_else(String::new, |uri| format!("background-image: url(\"{uri}\");"));
    Box::new(
        el("div", ())
            .attr("class", "map-look")
            .attr("role", "img")
            .attr("aria-label", "How they look")
            .attr("style", style),
    )
}

fn turn(which: Draft) -> UiChild {
    button("Turn them", false, move |ui| {
        if let Some(look) = draft(ui, which) {
            look.turn();
        }
    })
}

fn parts(ui: &UiState, look: &LookDraft, which: Draft) -> Vec<UiChild> {
    let library = ui.appearance.clone();
    let mut out = Vec::new();
    for slot in library.slots() {
        let worn = library.slot_layer(&look.sprite, Some(&look.appearance), slot).unwrap_or("");
        let choices = library.choices(slot).iter().map(|layer| {
            let (slot, layer) = (slot.clone(), layer.clone());
            let (words, kind) = (part(&layer), palette::label(&slot));
            named(words.clone(), format!("{kind}: {words}"), layer == worn, move |ui| {
                let library = ui.appearance.clone();
                if let Some(look) = draft(ui, which) {
                    look.set_layer(&library, &slot, &layer);
                }
            })
        });
        out.push(line("map-help", palette::label(slot)));
        out.push(row(choices.collect()));
    }
    for swatch in library.swatches() {
        let worn = library.colour(&look.sprite, Some(&look.appearance), swatch.index);
        let kind = palette::label(&swatch.label);
        let chips = swatch.colours.iter().enumerate().map(|(nth, colour)| {
            let (index, colour) = (swatch.index, *colour);
            let on = worn == Some(colour);
            let class = if on { "map-colour map-colour-on" } else { "map-colour" };
            Box::new(clickable(
                el("button", ())
                    .attr("type", "button")
                    .attr("class", class)
                    .attr("aria-pressed", if on { "true" } else { "false" })
                    .attr("aria-label", format!("{kind} colour {}", nth + 1))
                    .attr("style", format!("background-color: {};", colour_hex(colour))),
                move |ui: &mut UiState, _| {
                    let library = ui.appearance.clone();
                    if let Some(look) = draft(ui, which) {
                        look.set_colour(&library, index, colour);
                    }
                },
            )) as UiChild
        });
        let chips: Vec<UiChild> = chips.collect();
        out.push(line("map-help", format!("{kind} colour")));
        out.push(row(chips));
    }
    out
}

pub(super) fn chosen(ui: &UiState) -> Vec<UiChild> {
    let look = &ui.table_map.look;
    let looks = ui.appearance.looks().into_iter().map(|class| {
        let class = class.to_owned();
        button(palette::label(&class), look.sprite == class, move |ui| {
            ui.table_map.look = LookDraft::new(&class);
        })
    });
    let open = ui.table_map.designing;
    let details = button("Body, hair and colours", open, move |ui| ui.table_map.designing = !open);
    let mut out = vec![
        row(looks.collect()),
        row(vec![picture(ui, look), turn(Draft::New), details]),
    ];
    if open {
        out.extend(parts(ui, look, Draft::New));
    }
    out
}

pub(super) fn worn(ui: &UiState, person: &MapPerson) -> Vec<UiChild> {
    let body = person.body;
    let Some((_, look)) = ui.table_map.dressing.as_ref().filter(|(held, _)| *held == body) else {
        let now = ui.appearance.person(&person.tags, person.appearance.as_ref());
        return vec![row(vec![button("Change how they look", false, move |ui| {
            let look = LookDraft::worn(&now.sprite, now.appearance.as_ref());
            ui.table_map.dressing = Some((body, look));
        })])];
    };
    let mut out = vec![row(vec![picture(ui, look), turn(Draft::Worn)])];
    out.extend(parts(ui, look, Draft::Worn));
    out.push(row(vec![
        go("Keep this look", |ui| ui.keep_look()),
        button("Leave it as it was", false, |ui| ui.table_map.dressing = None),
    ]));
    out
}

impl UiState {
    pub(crate) fn keep_look(&mut self) {
        let Some((body, look)) = self.table_map.dressing.take() else { return };
        let change = json!({ "body": body, "appearance": look.appearance });
        self.request_map("vtt.map-appearance", change);
    }
}
