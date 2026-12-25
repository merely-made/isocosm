use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use isocosm_campaign::{
    CampaignWorld, EquipmentSlot, GenValue, GenerationRecord, GeneratorChoice, Inventory, ItemId,
};
use isocosm_campaign::CampaignMap;
use isocosm_core::{
    Facing, IsoGeometry, Layer, MapDocument, MoveRules, Rng, RollRecord, SessionEvent,
    TemplateKind, TileCoord, TileKindId, Token, TokenAppearance, TokenId, TurnList, apply, distance,
    reachable,
    roll, template_tiles,
};
use isonetry::{GameEvent, GameSnapshot, ROLL_LOG_CAP, apply_game};

use cambium::{
    CommandState, DisclosureState, SelectionItem, SelectionState, Slider, TabStrip, TextInput,
};

use crate::scene::{BoardPick, ScenePick};

pub const PANEL_W: f32 = 228.0;

pub const WHEEL_NOTCH_PX: f32 = 48.0;

pub const WHEEL_BOARD_TILES: f32 = 2.0;

const MOVE_BUDGET: u32 = 5;

const SIGHT_RADIUS: u32 = 6;

pub const MESSAGES_CAP: usize = 50;

fn point_selection(state: &mut SelectionState, index: usize) {
    state.active = index;
    state.selected = vec![index];
}

pub mod native;
mod character;
mod drafts;
mod interaction;
mod lanes;
mod look;
mod overmap_interaction;
mod overmap_motion;
mod pixels;
mod play;
mod rows;
mod session;
mod site;
mod source_time;
mod init;
mod vtt;
mod terrain;
pub use overmap_motion::{OvermapMotionState, OvermapMotionTick};
pub use terrain::TerrainSettings;
mod surfaces;

use rows::Step;
pub use rows::*;
pub use site::Sites;
pub use drafts::{DraftAlternative, DraftFactRow, DraftPane, DraftPublish, DraftReviewGroup, DraftsWindow};
pub use vtt::{TableBoard, VttActionRequest, VttActionView, VttCardValue, VttCardView, VttProjectionView};

pub use pixels::BOARD_UNIT;

pub struct UiState {
    pub map: MapDocument,
    pub geo: IsoGeometry,
    pub integer_pixel_rounding: bool,
    pub board_scale: f32,
    pub pixel_grid: (f32, f32),
    pub camera: (f32, f32),
    pub viewport: (f32, f32),
    pub scene_board: bool,
    pub scene_body_quality: crate::scene::BoardBodyQuality,
    pub terrain_settings: TerrainSettings,
    pub board_pick: Option<ScenePick>,
    pub focus_elevation: Option<i32>,
    pub selected: Option<TileCoord>,
    pub mode: EditMode,
    pub brush: TileKindId,
    undo: Vec<Step>,
    redo: Vec<Step>,
    pub status: String,
    pub save_requested: bool,
    pub load_requested: bool,
    pub net_mode: NetMode,
    pub net_outbox: Vec<GameEvent>,
    pub viewer: Option<String>,
    pub sight_radius: u32,
    pub visible: HashSet<TileCoord>,
    pub explored: HashSet<TileCoord>,
    pub roll_log: Vec<RollRecord>,
    pub inventories: BTreeMap<TokenId, Inventory>,
    rng: Rng,
    pub initiative_mode: InitiativeMode,
    pub measure_anchor: Option<TileCoord>,
    pub template_kind: TemplateKind,
    pub template_size: u32,
    pub messages: Vec<String>,
    pub command_active: bool,
    pub command_draft: TextInput,
    pub command_results: Vec<String>,
    pub character_open: bool,
    pub character_name: TextInput,
    pub character_owner: TextInput,
    pub look: crate::appearance::LookDraft,
    pub look_open: bool,
    pub appearance: std::rc::Rc<crate::appearance::Library>,
    pub appearance_bakes: crate::appearance::Bakes,
    pub composing: bool,
    pub whisper_draft: TextInput,
    pub whisper_target: Option<String>,
    pub whisper_outbox: Vec<(String, String)>,
    pub connected_players: Vec<String>,
    pub sheet_schema: SheetSchema,
    pub open_sheet: Option<TokenId>,
    pub sheet_effective: Option<isocosm_core::SheetData>,
    pub sheet_derived: BTreeMap<String, i64>,
    pub bind_sheet_request: Option<TokenId>,
    pub character_create_request: Option<CharacterCreateRequest>,
    pub sheet_edit: Option<(TokenId, String, i64)>,
    pub sheet_action: Option<(TokenId, String)>,
    pub action_pick: Option<(TokenId, String)>,
    pub action_intent: Option<(TokenId, TokenId, String)>,
    pub beats: BTreeMap<TokenId, String>,
    pub beat_seq: u64,
    pub(crate) travel_requests: u64,
    pub spawn_sheet_request: Option<(TokenId, String)>,
    pub clear_condition_request: Option<(TokenId, String)>,
    pub inventory_request: Option<InventoryRequest>,
    pub can_edit_inventory: bool,
    pub generations: Vec<GenerationRecord>,
    pub campaign_maps: BTreeMap<String, CampaignMap>,
    pub clocks: BTreeMap<String, u64>,
    pub party_cap: u32,
    pub active_map: Option<String>,
    pub world: CampaignWorld,
    pub native: native::NativeUi,
    pub generator_open: bool,
    pub generator_preview: Option<GenerationRecord>,
    pub generator_choices: Vec<GeneratorChoice>,
    pub generator_selected: usize,
    pub generator_locks: BTreeMap<String, GenValue>,
    pub generation_request: Option<GenerationRequest>,
    pub generator_selection_request: Option<GeneratorSelectionRequest>,
    pub storylets: Vec<StoryletRow>,
    pub storylet_open: bool,
    pub storylet_selected: usize,
    pub storylet_request: Option<String>,
    pub faction_moves: Vec<FactionMoveRow>,
    pub downtime_open: bool,
    pub downtime_selected: usize,
    pub downtime_roll_request: bool,
    pub downtime_commit_request: bool,
    pub overmap_open: bool,
    pub overmap_travel_request: Option<String>,
    pub overmap_pace_request: Option<i64>,
    pub overmap_stance_request: Option<String>,
    pub overmap_read_request: bool,
    pub overmap_hover: Option<String>,
    pub overmap_selected_relation: Option<String>,
    pub overmap_hovered_relation: Option<String>,
    pub overmap_hidden_relations: BTreeSet<String>,
    pub overmap_position_overrides: BTreeMap<String, (f32, f32)>,
    pub overmap_motion: OvermapMotionState,
    pub overmap_return_strength: Slider,
    pub overmap_return_damping: Slider,
    pub overmap_reduced_motion: bool,
    pub overmap_motion_selected: Option<String>,
    pub overmap_drag_start: Option<(String, (f32, f32))>,
    pub overmap_drag_grab_offset: Option<(f32, f32)>,
    pub overmap_dragged_node: Option<String>,
    overmap_source: Option<isonetry::GameSourceHistory>,
    overmap_source_cursor: Option<u64>,
    overmap_source_snapshot: Option<GameSnapshot>,
    pub overmap_source_slider: Slider,
    pub(crate) overmap_atlas_terrain_cache: RefCell<Option<crate::overmap::AtlasTerrainCache>>,
    pub mode_selection: SelectionState,
    pub pace_selection: SelectionState,
    pub stance_selection: SelectionState,
    pub compendium_tabs: TabStrip,
    pub governance_conflict: Option<GovernanceConflict>,
    pub governance_conflict_open: bool,
    pub governance_selected: usize,
    pub governance_resolution_request: Option<GovernanceResolutionRequest>,
    pub token_sprite: String,
    pub turns: TurnList,
    pub turns_disclosure: DisclosureState,
    pub selected_token: Option<TokenId>,
    pub reach: HashMap<TileCoord, TileCoord>,
    pub hover_tile: Option<TileCoord>,
    pub drag_token: Option<TokenId>,
    pub drag_tile: Option<TileCoord>,
    pub context_menu: Option<(TokenId, (f32, f32))>,
    pub context_menu_state: CommandState,
    pub bestiary: Vec<MonsterRow>,
    pub emotes: Vec<(String, String)>,
    pub compendium_open: bool,
    pub compendium_scroll: f32,
    pub compendium_sort: (usize, bool),
    pub compendium_selected: Option<String>,
    pub compendium_search: TextInput,
    pub compendium_tab: CompendiumTab,
    pub spells: Vec<SpellRow>,
    pub items: Vec<ItemRow>,
    pub invited_table: bool,
    pub table_board: Option<TableBoard>,
    pub sites: Sites,
    pub flat_ground: bool,
    pub table_pages: bool,
    pub vtt_projections: Vec<VttProjectionView>,
    pub(crate) encounters: crate::encounter::Encounters,
    pub(crate) pages: crate::vtt_page::Pages,
    pub(crate) table_map: crate::table_map::TableMapUi,
    pub start: Option<crate::StartScreen>,
    pub fields: crate::Fields,
    pub story: crate::StoryUi,
    pub share: crate::ShareUi,
    pub files: crate::FilesUi,
    pub leave_requested: bool,
    pub drafts: DraftsWindow,
    pub vtt_selected_projection: String,
    pub vtt_action_payload: TextInput,
    pub vtt_action_request: Option<VttActionRequest>,
}

fn facing_between(from: TileCoord, to: TileCoord) -> Facing {
    match (to.0 - from.0, to.1 - from.1) {
        (1, _) => Facing::East,
        (-1, _) => Facing::West,
        (_, -1) => Facing::North,
        _ => Facing::South,
    }
}

#[cfg(test)]
mod tests;
