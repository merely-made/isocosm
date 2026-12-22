use std::collections::BTreeMap;

use cambium_genet_winit_host::Harness;
use isocosm_campaign::{CampaignMap, EncounterAnchor, MapPoint, MapScale, MapTransition};
use isocosm_core::{MapDocument, TemplateKind, TileCoord};
use layout_dom_api::{LayoutDom as _, LocalName, Namespace};
use taproot::Selector;

use super::*;

type BoardHarness = Harness<UiState, Logic, UiChild>;

const WINDOW: (f32, f32) = (1_100.0, 820.0);
const UNSTYLED: &str = "unstyled";
const KINDS: [&str; 7] = [
    UNSTYLED,
    "grass",
    "water",
    "stone",
    "rubble",
    "forest-floor",
    "forest-path",
];

fn cells() -> impl Iterator<Item = TileCoord> {
    (0..KINDS.len() as i32).flat_map(|col| (0..2).map(move |row| (col, row)))
}

fn board() -> BoardHarness {
    let mut map = MapDocument::new("every ground", KINDS.len() as u32, 2);
    for (col, kind) in KINDS.iter().enumerate() {
        let kind = map.intern_tile_kind(kind);
        map.ground.set(col as u32, 0, kind);
        map.ground.set(col as u32, 1, kind);
    }
    let mut ui = UiState::new(map);
    ui.camera = (420.0, 140.0);
    ui.viewport = (WINDOW.0 - PANEL_W, WINDOW.1);
    let mut harness = Harness::new(board_css(), ui, Box::new(board_root) as Logic);
    harness.layout_at(WINDOW.0, WINDOW.1);
    harness
}

/// Computed ground colours by (alternate square, kind), of the tiles wearing `class`.
fn colours(harness: &BoardHarness, class: &str) -> BTreeMap<(bool, String), String> {
    let nodes = harness.with_dom(|dom| {
        taproot::matching_classes(dom, &Selector::class("tile"))
            .into_iter()
            .map(|node| {
                let classes = dom
                    .attribute(node, &Namespace::from(""), &LocalName::from("class"))
                    .unwrap_or_default()
                    .to_owned();
                (node, classes)
            })
            .collect::<Vec<_>>()
    });
    nodes
        .into_iter()
        .filter(|(_, classes)| classes.split(' ').any(|worn| worn == class))
        .map(|(node, classes)| {
            let kind = classes
                .split(' ')
                .nth(1)
                .and_then(|kind| kind.strip_prefix("tile-"))
                .expect("a tile names its kind second")
                .to_owned();
            let colour = harness
                .computed_value(node, "background-color")
                .expect("a laid-out tile has a ground colour");
            ((classes.split(' ').any(|worn| worn == "alt"), kind), colour)
        })
        .collect()
}

fn assert_shows_on_every_ground(tint: &str, seen: &BTreeMap<(bool, String), String>) {
    let bare = colours(&board(), "tile");
    let mut hidden = Vec::new();
    for alt in [false, true] {
        let expected = &seen[&(alt, UNSTYLED.to_owned())];
        assert_ne!(
            expected,
            &bare[&(alt, UNSTYLED.to_owned())],
            "{tint} paints"
        );
        for kind in KINDS {
            let colour = &seen[&(alt, kind.to_owned())];
            if colour != expected {
                hidden.push(format!("{kind} alt={alt}: {colour}, not {expected}"));
            }
        }
    }
    assert!(hidden.is_empty(), "{tint} is hidden on {hidden:#?}");
}

#[test]
fn the_selection_shows_on_every_ground() {
    let mut harness = board();
    let mut seen = BTreeMap::new();
    for at in cells() {
        harness.update(|ui| ui.click_tile(at));
        harness.relayout();
        seen.extend(colours(&harness, "tile-selected"));
    }
    assert_shows_on_every_ground("tile-selected", &seen);
}

#[test]
fn the_pointer_shows_on_every_ground() {
    let mut harness = board();
    let (ox, oy) = harness
        .resolve(&Selector::class("tile"))
        .expect("the first tile is on screen");
    let first = harness.state().geo.tile_to_screen((0, 0), 0);
    let mut seen = BTreeMap::new();
    for at in cells() {
        let (x, y) = harness.state().geo.tile_to_screen(at, 0);
        harness.move_to(ox + x - first.0, oy + y - first.1);
        harness.relayout();
        let key = ((at.0 + at.1) % 2 == 1, KINDS[at.0 as usize].to_owned());
        let colour = colours(&harness, "tile")[&key].clone();
        seen.insert(key, colour);
    }
    assert_shows_on_every_ground("tile:hover", &seen);
}

#[test]
fn the_reach_and_the_path_show_on_every_ground() {
    let mut harness = board();
    harness.update(|ui| {
        ui.mode = EditMode::Play;
        let mut from = (-1, -1);
        ui.reach.insert(from, from);
        for at in cells() {
            ui.reach.insert(at, from);
            from = at;
        }
    });
    harness.relayout();
    assert_shows_on_every_ground("tile-reach", &colours(&harness, "tile-reach"));

    harness.update(|ui| ui.hover_tile = cells().last());
    harness.relayout();
    assert_shows_on_every_ground("tile-path", &colours(&harness, "tile-path"));
}

#[test]
fn the_template_shows_on_every_ground() {
    let mut harness = board();
    harness.update(|ui| {
        ui.mode = EditMode::Measure;
        ui.template_kind = TemplateKind::Burst;
        ui.template_size = KINDS.len() as u32 + 1;
        ui.click_tile((0, 0));
    });
    harness.relayout();
    assert_shows_on_every_ground("tile-template", &colours(&harness, "tile-template"));
}

#[test]
fn the_doors_and_the_encounters_show_on_every_ground() {
    let point = |at: TileCoord| MapPoint {
        col: at.0 as u32,
        row: at.1 as u32,
    };
    let mut harness = board();
    harness.update(|ui| {
        let field = CampaignMap {
            id: "field".to_owned(),
            scale: MapScale::Local,
            document: ui.map.clone(),
            spawn_zones: Vec::new(),
            transitions: cells()
                .map(|at| MapTransition {
                    id: format!("door-{at:?}"),
                    at: point(at),
                    target_map: "hut".to_owned(),
                    target_entry: None,
                })
                .collect(),
            encounter_anchors: Vec::new(),
        };
        ui.campaign_maps.insert("field".to_owned(), field);
        ui.active_map = Some("field".to_owned());
    });
    harness.relayout();
    assert_shows_on_every_ground("tile-door", &colours(&harness, "tile-door"));

    harness.update(|ui| {
        let field = ui
            .campaign_maps
            .get_mut("field")
            .expect("the field is laid");
        field.transitions.clear();
        field.encounter_anchors = cells()
            .map(|at| EncounterAnchor {
                id: format!("site-{at:?}"),
                at: point(at),
                tags: Vec::new(),
            })
            .collect();
    });
    harness.relayout();
    assert_shows_on_every_ground("tile-encounter", &colours(&harness, "tile-encounter"));
}
