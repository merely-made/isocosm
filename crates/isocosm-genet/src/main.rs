use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use isocosm_campaign::{
    CampaignWorld, EntropyTape, GenValue, GeneratorRequest, ItemId, ItemInstance,
    MapScale, WorldEvent, WorldFact,
};
use isocosm_campaign::CampaignStore;
use isocosm_campaign::LowerMap;
use isocosm_core::{
    Facing, FieldValue, MapDocument, Rng, SessionEvent, SheetData, TileCoord, Token, TokenId, apply,
};
use isocosm_system::{
    ActionError, GeneratorCatalog, GeneratorLimits, System, monster_sheet, sheet_with_conditions,
    sheet_with_turn_counters, srd_5e, srd_bestiary, srd_items, srd_spells,
};
use isocosm_views::{
    ActionRow, EditMode, GenerationRequest, InventoryRequest, ItemRow, MonsterRow,
    NetMode, PANEL_W, SheetSchema, SpellRow, StoryletRow, UiChild, UiState, board_css, board_root,
    demo_map, synth_map,
};
use isonetry::family_network::AdmittedRequestPump;
use isonetry::{
    ActionIntent, ActionResolved, GameEvent, GameSnapshot, HostSession, RequestId, apply_game,
};
use muniment::Journal;

mod adjudicate;
mod atlas_labels;
mod atlas_motion;
mod boot;
#[cfg(test)]
mod board_census;
mod campaign_store;
mod catalog;
mod seeded_selection;
use seeded_selection as generator_selection;
mod dispatch;
mod exchange;
mod family_table;
mod family_guest;
mod campaign_authoring;
mod peer_session;
mod generators;
mod hooks;
mod scenario;
#[cfg(test)]
mod host_routing;
#[cfg(test)]
mod host_zoom;
mod net;
mod native_table;
mod native_party;
mod native_journey;
mod native_pack;
mod native_physical;
mod native_items;
mod native_composed_storylet;
mod native_institutions;
mod native_scene;
mod native_events;
mod native_time;
mod overmap;
mod product;
mod quickstart;
mod scene_board;
mod share;
#[cfg(test)]
mod scene_routing;
mod selection_rows;
mod selftest;
mod sheets;
mod source_time;
mod start;
mod storylets;
mod table_board;
mod terrain_preferences;
#[cfg(test)]
mod tile_tints;
#[cfg(test)]
mod watchtower_tests;

pub(crate) use boot::{campaign_path, map_path};
use campaign_store::{CampaignCheckpoint, CampaignRepository};
use catalog::{bestiary_of, items_of, schema_of, spells_of};
use net::NetBridge;
use sprigging::ColorF;

pub(crate) type Logic = Box<dyn FnMut(&UiState) -> UiChild>;
pub(crate) type Runner = cambium_genet_winit_host::Runner<UiState, Logic, UiChild>;
pub(crate) type Ctx<'a> = cambium_genet_winit_host::AppCtx<'a, UiState, Logic, UiChild>;

pub(crate) const BEAT_HOLD: Duration = Duration::from_millis(750);

pub(crate) const DESIGN_SIZE: (f32, f32) = (1_100.0, 820.0);
const TITLE_HEIGHT: f32 = 36.0;
const WINDOW_DESIGN_SIZE: (f32, f32) = (DESIGN_SIZE.0, DESIGN_SIZE.1 + TITLE_HEIGHT);

fn board_viewport(size: (f32, f32), window: Option<&dyn cambium_genet_winit_host::HostWindow>, zoom: f32) -> (f32, f32) {
    let title_height = window.map_or(0.0, |window| {
        (window.titlebar_insets().height / zoom).max(TITLE_HEIGHT)
    });
    ((size.0 - PANEL_W).max(0.0), (size.1 - title_height).max(0.0))
}

fn overmap_node_color(kind: &isocosm_views::OvermapNodeKind) -> ColorF {
    match kind {
        isocosm_views::OvermapNodeKind::Here => ColorF {
            r: 0.62,
            g: 0.83,
            b: 0.54,
            a: 1.0,
        },
        isocosm_views::OvermapNodeKind::Elsewhere => ColorF {
            r: 0.72,
            g: 0.75,
            b: 0.82,
            a: 1.0,
        },
    }
}

struct App {
    campaign: CampaignStore,
    journal: Vec<WorldFact>,
    history: Journal<GameEvent>,
    history_origin: Option<GameSnapshot>,
    source_history_len: Option<usize>,
    source_history_attached: bool,
    last_overmap_swatch:
        Option<cambium::GraphCanvasSwatch<String, isocosm_views::OvermapNodeKind>>,
    atlas_label_cache: HashMap<String, cambium::GraphCanvasAtlasCallout<String>>,
    last_storylet_inputs: Option<storylets::StoryletInputs>,
    action_rng: Rng,
    own_requests: u64,
    beat_until: Option<Instant>,
    overmap_frame_at: Option<Instant>,
    sheet: String,
    native_choreography: Vec<isocosm_native::native::pack::Choreography>,
    last_viewport: (f32, f32),
    scene_board: Option<scene_board::SceneBoard>,
    family_scenes: isocosm_views::FamilyScenes,
    profile: bool,
    net_intent: Option<NetIntent>,
    net_is_host: bool,
    viewer_arg: Option<String>,
    campaign_arg: Option<String>,
    net: Option<NetBridge>,
    family_table: Option<family_table::FamilyTable>,
    table_board_sequence: Option<u64>,
    family_request_pumps: Vec<AdmittedRequestPump>,
    pub(crate) family_wake: Option<cambium_genet_winit_host::HostWake>,
    family_host_net: Option<family_table::host_net::HostNet>,
    family_guest: Option<family_guest::FamilyGuest>,
    sharing: share::Sharing,
    last_net_version: u64,
    net_selftest: bool,
    pack_emotes: Vec<(String, String)>,
    pack_appearance: std::rc::Rc<isocosm_views::appearance::Library>,
    travel_emitted: Vec<TokenId>,
    travel_selftest: bool,
    travel_fired: bool,
    cmd_selftest: bool,
    cmd_fired: bool,
    watchtower_selftest: bool,
    watchtower_fired: bool,
    convince_selftest: bool,
    convince_fired: bool,
    storylet_selftest: bool,
    storylet_fired: bool,
    overmap_selftest: bool,
    overmap_fired: bool,
    overmap_source_time_selftest: bool,
    compendium_selftest: bool,
    compendium_fired: bool,
    whisper_selftest: bool,
    whisper_fired: bool,
    turns_selftest: bool,
    terrain_receipt: Option<selftest::TerrainReceipt>,
    turns_fired: bool,
    family_selftest: Option<selftest::FamilySelftest>,
    magic_selftest: Option<selftest::MagicSelftest>,
    region_selftest: Option<selftest::RegionSelftest>,
    look_selftest: Option<selftest::LookSelftest>,
    pathfinder_selftest: Option<selftest::PathfinderSelftest>,
    ars_selftest: Option<selftest::ArsSelftest>,
    select_selftest: bool,
    select_fired: bool,
    overlay_selftest: Option<selftest::OverlayArm>,
    overlay_fired: bool,
    combat_selftest: bool,
    combat_swings: u8,
    last_swing: Option<Instant>,
    combat_emoted: bool,
    started: Option<Instant>,
    selftest_fired: bool,
    system: Option<System>,
    last_sheet_open: Option<isocosm_core::TokenId>,
    generation_tape: EntropyTape,
    generation_ordinal: u64,
    generator_catalog: GeneratorCatalog,
    last_generator_selection: Option<generator_selection::GeneratorSelection>,
}

enum NetIntent {
    Host,
    Join(String),
    ResumeHandoff(String),
}
fn owner_token_count(ui: &UiState, owner: &str) -> u32 {
    let on = |m: &isocosm_core::MapDocument| {
        m.tokens
            .iter()
            .filter(|t| t.owner.as_deref() == Some(owner))
            .count()
    };
    let active = on(&ui.map);
    let stored: usize = ui
        .campaign_maps
        .iter()
        .filter(|(id, _)| Some(id.as_str()) != ui.active_map.as_deref())
        .map(|(_, m)| on(&m.document))
        .sum();
    (active + stored) as u32
}

fn free_snapshot_tile(map: &MapDocument) -> TileCoord {
    let occupied: std::collections::HashSet<TileCoord> = map.tokens.iter().map(|t| t.at).collect();
    let free = |at: TileCoord| map.ground.in_bounds(at.0, at.1) && !occupied.contains(&at);
    for d in 0..256 {
        let at = (2 + (d % 16), 2 + (d / 16));
        if free(at) {
            return at;
        }
    }
    let (w, h) = (map.ground.width() as i32, map.ground.height() as i32);
    for row in 0..h {
        for col in 0..w {
            if free((col, row)) {
                return (col, row);
            }
        }
    }
    (0, 0)
}

fn next_snapshot_id(snapshot: &GameSnapshot) -> TokenId {
    let max = snapshot
        .maps
        .values()
        .flat_map(|m| m.document.tokens.iter())
        .chain(snapshot.map.tokens.iter())
        .map(|t| t.id.0)
        .chain(snapshot.inventories.keys().map(|id| id.0))
        .max()
        .unwrap_or(0);
    TokenId(max + 1)
}

fn main() {
    let app = Rc::new(RefCell::new(App::boot()));
    let init_app = app.clone();
    let options = cambium_genet_winit_host::HostOptions {
        title: "Isocosm".into(),
        initial_logical_size: (
            f64::from(WINDOW_DESIGN_SIZE.0),
            f64::from(WINDOW_DESIGN_SIZE.1),
        ),
        fit_design: Some(WINDOW_DESIGN_SIZE),
        window_frame: cambium_genet_winit_host::WindowFrame::App,
        ..Default::default()
    };
    isomere::host::Assembly::new(product::Isocosm(app))
        .with_optional_lane(scenario::lane())
        .with_capture(scenario::capture())
        .run(options, move |window, commands, wake| {
            hooks::init(&init_app, window, commands, wake)
        })
        .expect("run app");
}
