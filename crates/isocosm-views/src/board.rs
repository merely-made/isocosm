use std::collections::HashSet;

use cambium::{
    AnyView, CommandEvent, CommandItem, CommandState, ElementView, GenetCtx, GenetElement,
    HoverEvent, HoverPhase, OverlayDismiss, OverlayRole, OverlaySurface, Placement, PointerButton,
    PointerEvent, PointerPhase, WheelEvent, clickable, command_menu, custom_leaf, el, lens,
    map_action, on_hover, on_pointer, on_wheel, overlay_surface,
};
use isocosm_core::{MapDocument, TileCoord, TileKindId, Token, depth_key, path_to};

use crate::panel::side_panel;
use crate::projection::tile_board_cells;
use crate::state::{EditMode, FogLevel, PANEL_W, UiState};

pub type UiChild = Box<dyn AnyView<UiState, (), GenetCtx, GenetElement>>;

const TILE_BOX: (f32, f32) = (32.0, 16.0);
const PROP_BOX: (f32, f32) = (20.0, 24.0);
const TOKEN_BOX: (f32, f32) = (24.0, 36.0);
const MARKER_BOX: (f32, f32) = (28.0, 14.0);

fn placed(ui: &UiState, (x, y): (f32, f32), size: (f32, f32), z: i32) -> String {
    let mut style = format!("left: {x}px; top: {y}px; z-index: {z};");
    if ui.board_scale != 1.0 {
        let (w, h) = (size.0 * ui.board_scale, size.1 * ui.board_scale);
        style.push_str(&format!(" width: {w}px; height: {h}px;"));
    }
    style
}

fn standing_on<V>(child: V, at: TileCoord) -> UiChild
where
    V: ElementView<UiState, ()> + 'static,
{
    Box::new(on_hover(
        child,
        move |ui: &mut UiState, event: HoverEvent| match event.phase {
            HoverPhase::Enter => ui.hover_tile_enter(Some(at)),
            HoverPhase::Leave => ui.hover_tile_enter(None),
            HoverPhase::Move => {},
        },
    ))
}

fn tile_el(
    ui: &UiState,
    at: TileCoord,
    elevation: i32,
    class: String,
    label: Option<String>,
    accessible_label: Option<String>,
) -> UiChild {
    let geo = &ui.geo;
    let (cx, cy) = geo.tile_to_screen(at, elevation);
    let (x, y) = (cx - geo.tile_w / 2.0, cy - geo.tile_h / 2.0);
    let z = depth_key(at, elevation);
    let mut tile = el("div", ())
        .attr("class", class)
        .attr("style", placed(ui, (x, y), TILE_BOX, z));
    if let Some(label) = label {
        tile = tile.attr("title", label);
    }
    if let Some(label) = accessible_label {
        tile = tile.attr("aria-label", label);
    }
    standing_on(
        clickable(tile, move |ui: &mut UiState, _| {
            ui.click_tile(at);
        }),
        at,
    )
}

fn kind_name(map: &MapDocument, kind: TileKindId) -> &str {
    map.tile_kinds
        .get(kind.0 as usize)
        .map(String::as_str)
        .unwrap_or("empty")
}

const CULL_MARGIN_X: f32 = 32.0;
const CULL_MARGIN_ABOVE: f32 = 24.0;
const CULL_MARGIN_BELOW: f32 = 176.0;

fn in_view(ui: &UiState, at: TileCoord) -> bool {
    let (vw, vh) = ui.viewport;
    if vw <= 0.0 || vh <= 0.0 {
        return true;
    }
    let (bx, by) = ui.geo.tile_to_screen(at, 0);
    let px = bx + ui.camera.0;
    let py = by + ui.camera.1;
    px >= -CULL_MARGIN_X
        && px <= vw + CULL_MARGIN_X
        && py >= -CULL_MARGIN_ABOVE
        && py <= vh + CULL_MARGIN_BELOW
}

mod menu;
mod tiles;
mod tokens;

use menu::context_menu_overlay;
use tiles::{ground_tiles, prop_tiles};
use tokens::{marker_el, token_el};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BoardCensus {
    ground: usize,
    props: usize,
    tokens: usize,
    markers: usize,
    leaves: usize,
}

impl BoardCensus {
    fn elements(&self) -> usize {
        self.ground + self.props + self.tokens
    }

    fn line(&self) -> String {
        format!(
            "board census in .board: ground {}, props {}, tokens {} = {} board elements; \
             allowed beside them: markers {}, scene leaves {}",
            self.ground,
            self.props,
            self.tokens,
            self.elements(),
            self.markers,
            self.leaves,
        )
    }
}

fn board_elements(ui: &UiState) -> (Vec<UiChild>, BoardCensus) {
    let ground = ground_tiles(ui);
    let props = prop_tiles(ui);
    let markers = marker_elements(ui);
    let tokens: Vec<UiChild> = ui
        .map
        .tokens
        .iter()
        .filter(|t| ui.token_visible(t))
        .map(|t| token_el(ui, t))
        .collect();
    let census = BoardCensus {
        ground: ground.len(),
        props: props.len(),
        tokens: tokens.len(),
        markers: markers.len(),
        leaves: 0,
    };
    let mut layers: Vec<UiChild> = ground;
    layers.extend(props);
    layers.extend(markers);
    layers.extend(tokens);
    (layers, census)
}

fn marker_elements(ui: &UiState) -> Vec<UiChild> {
    if ui.scene_board && ui.site_cells().is_some() {
        return Vec::new();
    }
    let shown = |id: isocosm_core::TokenId| {
        ui.map.token(id).is_some_and(|token| {
            ui.token_visible(token)
                && ui.focus_elevation.is_none_or(|focus| {
                    i32::from(
                        *ui.map
                            .elevation
                            .get(token.at.0.max(0) as u32, token.at.1.max(0) as u32)
                            .unwrap_or(&0),
                    ) <= focus
                })
        })
    };
    let mut out: Vec<UiChild> = Vec::new();
    if let Some(id) = ui.selected_token.filter(|id| shown(*id)) {
        out.extend(marker_el(ui, id, "marker marker-select"));
    }
    if let Some(active) = ui.turns.active().filter(|id| shown(*id)) {
        out.extend(marker_el(ui, active, "marker marker-turn"));
    }
    out
}

fn scene_leaf(ui: &UiState) -> UiChild {
    let (w, h) = ui.viewport;
    let (w, h) = if w > 0.0 && h > 0.0 {
        (w, h)
    } else {
        (SCENE_FALLBACK.0, SCENE_FALLBACK.1)
    };
    Box::new(on_hover(
        custom_leaf::<UiState, ()>(crate::scene::BOARD_SCENE_LEAF_KEY, w as u32, h as u32)
            .attr("id", "scene-board")
            .attr("class", "scene-board")
            .attr("role", "img")
            .attr("aria-label", format!("Scene board: {}", ui.map.name)),
        |ui: &mut UiState, event: HoverEvent| {
            if event.phase == HoverPhase::Leave {
                ui.hover_tile_enter(None);
            }
        },
    ))
}

const SCENE_FALLBACK: (f32, f32) = (1180.0, 820.0);

pub fn board_root(ui: &UiState) -> UiChild {
    if let Some(page) = crate::start::root(ui)
        .or_else(|| crate::table_map::page::join_screen(ui))
        .or_else(|| (!ui.shows_table_board()).then(|| crate::table_map::page::root(ui)).flatten())
    {
        return page;
    }
    if let Some(page) = crate::vtt_page::overlay(ui) {
        return Box::new(el("div", page).attr("class", "app vtt-family"));
    }
    let (layers, mut census) = if ui.scene_board {
        (
            vec![scene_leaf(ui)],
            BoardCensus {
                leaves: 1,
                ..BoardCensus::default()
            },
        )
    } else {
        board_elements(ui)
    };
    let (camx, camy) = if ui.scene_board {
        (0.0, 0.0)
    } else {
        ui.camera
    };
    let mut pane_children: Vec<UiChild> = vec![Box::new(
        el("div", layers)
            .attr("class", "board")
            .attr("style", format!("left: {camx}px; top: {camy}px;")),
    )];
    if ui.scene_board {
        let markers = marker_elements(ui);
        census.markers = markers.len();
        if !markers.is_empty() {
            pane_children.push(Box::new(el("div", markers).attr("class", "board").attr(
                "style",
                format!("left: {}px; top: {}px;", ui.camera.0, ui.camera.1),
            )));
        }
    }
    if std::env::var_os("ISOCOSM_PROFILE").is_some() {
        eprintln!("[isocosm] {}", census.line());
    }
    if let Some(overlay) = crate::character::character_overlay(ui) {
        pane_children.push(overlay);
    }
    if let Some(overlay) = crate::look::look_overlay(ui) {
        pane_children.push(overlay);
    }
    if let Some(overlay) = crate::sheet::sheet_overlay(ui) {
        pane_children.push(overlay);
    }
    if let Some(overlay) = crate::compendium::compendium_overlay(ui) {
        pane_children.push(overlay);
    }
    if let Some(overlay) = crate::generator::generator_overlay(ui) {
        pane_children.push(overlay);
    }
    if let Some(overlay) = crate::storylet::storylet_overlay(ui) {
        pane_children.push(overlay);
    }
    if let Some(overlay) = crate::downtime::downtime_overlay(ui) {
        pane_children.push(overlay);
    }
    if let Some(overlay) = crate::overmap::overmap_overlay(ui) {
        pane_children.push(overlay);
    }
    if let Some(overlay) = crate::governance::governance_overlay(ui) {
        pane_children.push(overlay);
    }
    let panel = crate::vtt_page::table_panel(ui).unwrap_or_else(|| side_panel(ui));
    let mut screen: Vec<UiChild> = vec![panel, board_pane(pane_children)];
    if let Some(menu) = context_menu_overlay(ui) {
        screen.push(menu);
    }
    Box::new(el("div", screen).attr("class", "app"))
}

fn board_pane(children: Vec<UiChild>) -> UiChild {
    let pane = el("div", children).attr("class", "pane");
    let pane = on_wheel(pane, |ui: &mut UiState, event: WheelEvent| {
        event.prevent_default();
        ui.board_wheel(event.delta.0, event.delta.1);
    });
    Box::new(on_pointer(pane, |ui: &mut UiState, event: PointerEvent| {
        match (event.phase, event.button) {
            (PointerPhase::Down, PointerButton::Secondary) => ui.board_context_menu(event.local),
            (PointerPhase::Down, PointerButton::Primary) => {
                if std::env::var_os("ISOCOSM_PROFILE").is_some() {
                    eprintln!(
                        "[isocosm] board press at {:?} shows {:?}",
                        event.local,
                        ui.board_at(event.local)
                    );
                }
                ui.board_press(event.local);
            },
            (PointerPhase::Move, PointerButton::Primary) => ui.board_drag(event.local),
            (PointerPhase::Up, PointerButton::Primary) => ui.board_release(event.local),
            (PointerPhase::Cancel, _) => ui.board_cancel(),
            (PointerPhase::Down, PointerButton::Auxiliary) => {},
            (PointerPhase::Move | PointerPhase::Up, _) => {},
        }
    }))
}
