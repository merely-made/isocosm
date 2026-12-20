use std::collections::{BTreeMap, BTreeSet};

use isocosm_campaign::{
    CampaignWorld, GenerationRecord, Inventory, ItemId, ItemModifierReveal, WorldEvent, WorldFact,
};
use isocosm_campaign::CampaignMap;
use isocosm_core::{
    Beat, MapDocument, RollRecord, SessionEvent, SheetData, SheetDelta, TileCoord, TokenAppearance,
    TokenId, TurnList,
};
use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u16 = 26;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PeerId(pub u64);

impl PeerId {
    pub const HOST: PeerId = PeerId(0);
    pub const UNATTRIBUTED: PeerId = PeerId(u64::MAX);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RequestId {
    pub peer: PeerId,
    pub nonce: u64,
}

impl RequestId {
    pub const UNSTAMPED: RequestId = RequestId {
        peer: PeerId::UNATTRIBUTED,
        nonce: 0,
    };

    pub const fn host(nonce: u64) -> Self {
        Self {
            peer: PeerId::HOST,
            nonce,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameSnapshot {
    pub map: MapDocument,
    pub turns: TurnList,
    #[serde(default)]
    pub roll_log: Vec<RollRecord>,
    #[serde(default)]
    pub journal: Vec<WorldFact>,
    #[serde(default)]
    pub inventories: BTreeMap<TokenId, Inventory>,
    #[serde(default)]
    pub generations: Vec<GenerationRecord>,
    #[serde(default)]
    pub maps: BTreeMap<String, CampaignMap>,
    #[serde(default)]
    pub active_map: Option<String>,
    #[serde(default)]
    pub world: CampaignWorld,
    #[serde(default)]
    pub native: Option<isocosm_native::founding::NativeWorld>,
    #[serde(default)]
    pub clocks: BTreeMap<String, u64>,
    #[serde(default = "default_party_cap")]
    pub party_cap: u32,
    #[serde(default)]
    pub last_beats: Vec<Beat>,
    #[serde(default)]
    pub beat_seq: u64,
    #[serde(default)]
    pub applied_actions: BTreeSet<RequestId>,
    #[serde(default)]
    pub native_table: Option<crate::native_table::NativeTable>,
}

pub const ROLL_LOG_CAP: usize = 50;

pub fn default_party_cap() -> u32 {
    4
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActionResolved {
    pub request: RequestId,
    pub actor: TokenId,
    pub target: TokenId,
    pub action_key: String,
    pub label: String,
    pub attack: RollRecord,
    pub hit: bool,
    pub damage: Option<RollRecord>,
    pub deltas: Vec<SheetDelta>,
    pub beats: Vec<Beat>,
    #[serde(default)]
    pub defeated: Vec<TokenId>,
    #[serde(default)]
    pub displaced: Vec<(TokenId, TileCoord)>,
    #[serde(default)]
    pub conditions: Vec<(TokenId, String, i64)>,
    #[serde(default)]
    pub mobility: Vec<(TokenId, Option<(u32, u32)>)>,
    #[serde(default)]
    pub owner_changes: Vec<(TokenId, Option<String>)>,
    #[serde(default)]
    pub turn_counters: Vec<(TokenId, String, i64)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransitionResolved {
    pub request: RequestId,
    pub token: TokenId,
    pub from_map: String,
    pub to_map: String,
    pub landing: TileCoord,
    pub arrival: TokenId,
    #[serde(default)]
    pub inventory_remaps: Vec<(TokenId, TokenId)>,
    pub destination_clock: u64,
    #[serde(default)]
    pub activated: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GameEvent {
    Map(SessionEvent),
    TurnAdd(TokenId),
    TurnRemove(TokenId),
    TurnAdvance,
    TurnSetOrder(Vec<TokenId>),
    Rolled(RollRecord),
    SheetSet { token: TokenId, sheet: SheetData },
    AppearanceSet {
        token: TokenId,
        sprite: String,
        appearance: TokenAppearance,
    },
    Fact(WorldFact),
    InventorySet {
        token: TokenId,
        inventory: Inventory,
    },
    ItemTransfer {
        from: TokenId,
        to: TokenId,
        item: ItemId,
    },
    ItemModifierRevealed(ItemModifierReveal),
    Generation(GenerationRecord),
    MapStored(CampaignMap),
    MapActivated { id: String },
    World(WorldEvent),
    ActionResolved(ActionResolved),
    Emoted { token: TokenId, beat: String },
    StanceSet { token: TokenId, stance: String },
    ConditionSet {
        token: TokenId,
        condition: String,
        value: i64,
        mobility: Option<(u32, u32)>,
    },
    TransitionResolved(TransitionResolved),
    TimeAdvanced { ticks: u64 },
    TravelResolved {
        party: String,
        to: String,
        ticks: u64,
        roll: RollRecord,
        lost: bool,
        #[serde(default)]
        exhaustion: i64,
        #[serde(default)]
        encounter: bool,
        #[serde(default)]
        forage: i64,
    },
    CharacterCreated { token: isocosm_core::Token, sheet: SheetData },
    NativePublished(crate::session::NativePublication),
    NativeTravelResolved(crate::session::NativeTravelResolved),
    NativeTableResolved(crate::native_table::NativeTableResolved),
    NativeTimeResolved(crate::session::NativeTimeResolved),
    NativePartyResolved(crate::session::NativePartyResolved),
    NativeJourneyResolved(crate::session::NativeJourneyResolved),
    NativeHookResolved(crate::session::NativeHookResolved),
    NativePackResolved(crate::session::NativePackResolved),
    NativePhysicalResolved(crate::session::NativePhysicalResolved),
    NativeItemsResolved(crate::session::NativeItemsResolved),
    NativeInstitutionsResolved(crate::session::NativeInstitutionsResolved),
    NativeSecretResolved(crate::session::NativeSecretResolved),
    NativeComposedStoryletResolved(crate::session::NativeComposedStoryletResolved),
    NativeEditResolved(crate::session::NativeEditResolved),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum NetMessage {
    Snapshot {
        version: u16,
        seq: u64,
        log_hash: u64,
        state: GameSnapshot,
    },
    Applied { seq: u64, event: GameEvent },
    Intent { event: GameEvent },
    Rejected { reason: String },
    Hello { version: u16, name: String },
    Whisper { from: String, text: String },
    Action(ActionIntent),
    VersionRefused { offered: u16, supported: u16 },
    NativeTime(cosmograph_overlay::vtt::VttIntentEnvelope),
    NativeParty(cosmograph_overlay::vtt::VttIntentEnvelope),
    NativeJourney(isocosm_native::native::joint_journey::JourneyEnvelope),
    NativeItem(isocosm_native::native::items::ItemInput),
    NativeInstitution(crate::session::NativeInstitutionInput),
    NativeEdit(isocosm_native::native::EditInput),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionIntent {
    pub request: RequestId,
    pub actor: TokenId,
    pub target: TokenId,
    pub action_key: String,
}

impl ActionIntent {
    pub fn new(actor: TokenId, target: TokenId, action_key: impl Into<String>) -> Self {
        Self {
            request: RequestId::UNSTAMPED,
            actor,
            target,
            action_key: action_key.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recipient {
    All,
    One(PeerId),
    Host,
}

pub type Outbound = (Recipient, NetMessage);

pub(crate) fn fnv1a(mut hash: u64, bytes: &[u8]) -> u64 {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

pub(crate) const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

pub(crate) fn fold_event(hash: u64, seq: u64, event: &GameEvent) -> u64 {
    let mut h = fnv1a(hash, &seq.to_le_bytes());
    if let Ok(bytes) = postcard::to_allocvec(event) {
        h = fnv1a(h, &bytes);
    }
    h
}
