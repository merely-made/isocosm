use super::*;

#[derive(Clone, Debug, Default)]
pub struct SheetSchema {
    pub fields: Vec<(String, String, bool)>,
    pub derived: Vec<(String, String)>,
    pub actions: Vec<(String, String, bool)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterCreateRequest {
    pub token: Token,
    pub name: String,
    pub appearance: isocosm_core::TokenAppearance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitiativeMode {
    Individual,
    SideBased,
}

impl InitiativeMode {
    pub fn label(self) -> &'static str {
        match self {
            InitiativeMode::Individual => "individual",
            InitiativeMode::SideBased => "side",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            InitiativeMode::Individual => InitiativeMode::SideBased,
            InitiativeMode::SideBased => InitiativeMode::Individual,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FogLevel {
    Clear,
    Dim,
    Hidden,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditMode {
    Select,
    PaintGround,
    PaintProp,
    Fill,
    Raise,
    Lower,
    Token,
    Play,
    Measure,
}

impl EditMode {
    pub const ALL: [EditMode; 9] = [
        EditMode::Select,
        EditMode::PaintGround,
        EditMode::PaintProp,
        EditMode::Fill,
        EditMode::Raise,
        EditMode::Lower,
        EditMode::Token,
        EditMode::Play,
        EditMode::Measure,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EditMode::Select => "Select",
            EditMode::PaintGround => "Paint",
            EditMode::PaintProp => "Prop",
            EditMode::Fill => "Fill",
            EditMode::Raise => "Raise",
            EditMode::Lower => "Lower",
            EditMode::Token => "Token",
            EditMode::Play => "Play",
            EditMode::Measure => "Measure",
        }
    }

    pub fn drags(self) -> bool {
        matches!(
            self,
            EditMode::PaintGround | EditMode::PaintProp | EditMode::Raise | EditMode::Lower
        )
    }
}

pub(crate) type Step = Vec<SessionEvent>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetMode {
    Local,
    Remote,
}

#[derive(Clone)]
pub struct ActionRow {
    pub name: String,
    pub to_hit: Option<i32>,
    pub damage: Option<String>,
    pub desc: String,
}

#[derive(Clone)]
pub struct MonsterRow {
    pub key: String,
    pub name: String,
    pub cr: f32,
    pub cr_label: String,
    pub kind: String,
    pub size: String,
    pub alignment: String,
    pub hp: i32,
    pub hit_dice: String,
    pub ac: i32,
    pub speed_ft: i32,
    pub xp: i32,
    pub abilities: [i32; 6],
    pub actions: Vec<ActionRow>,
    pub sprite: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompendiumTab {
    Monsters,
    Spells,
    Items,
}

impl CompendiumTab {
    pub const ALL: [CompendiumTab; 3] = [Self::Monsters, Self::Spells, Self::Items];
    pub fn label(self) -> &'static str {
        match self {
            Self::Monsters => "Monsters",
            Self::Spells => "Spells",
            Self::Items => "Items",
        }
    }
}

#[derive(Clone)]
pub struct SpellRow {
    pub key: String,
    pub name: String,
    pub level: u8,
    pub level_label: String,
    pub school: String,
    pub casting_time: String,
    pub range: String,
    pub components: String,
    pub duration: String,
    pub desc: String,
}

#[derive(Clone)]
pub struct ItemRow {
    pub key: String,
    pub name: String,
    pub category: String,
    pub cost: String,
    pub weight: String,
    pub detail: String,
    pub desc: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InventoryRequest {
    AddCompendiumItem {
        token: TokenId,
        template: String,
        name: String,
        category: String,
    },
    Equip {
        token: TokenId,
        slot: EquipmentSlot,
        item: ItemId,
    },
    Unequip {
        token: TokenId,
        slot: EquipmentSlot,
    },
    Transfer {
        from: TokenId,
        to: TokenId,
        item: ItemId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerationRequest {
    Generate,
    Commit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratorSelectionRequest {
    pub seed: String,
    pub domain: String,
    pub prompt: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryletRow {
    pub key: String,
    pub entry: String,
    pub available: bool,
    pub status: String,
    pub cast: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactionMoveRow {
    pub faction: String,
    pub verb: String,
    pub text: String,
    pub has_change: bool,
    pub struck: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GovernanceBindingRow {
    pub proposal: [u8; 32],
    pub moot: String,
    pub policy: String,
    pub endorsements: u32,
    pub required: u32,
    pub claims: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GovernanceConflict {
    pub candidates: Vec<GovernanceBindingRow>,
    pub can_adopt: bool,
    pub can_branch: bool,
    pub restriction: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GovernanceResolutionRequest {
    Adopt { selected: [u8; 32] },
    Branch { candidates: Vec<[u8; 32]> },
}

pub const PACE_PCTS: [i64; 3] = [50, 100, 200];

pub const STANCE_KEYS: [&str; 4] = ["scout", "search", "forage", ""];

pub fn pace_items() -> Vec<SelectionItem> {
    ["Fast", "Normal", "Slow"]
        .into_iter()
        .map(SelectionItem::new)
        .collect()
}

pub fn stance_items() -> Vec<SelectionItem> {
    ["Scout", "Search", "Forage", "Walk"]
        .into_iter()
        .map(SelectionItem::new)
        .collect()
}

pub fn mode_items() -> Vec<SelectionItem> {
    EditMode::ALL
        .iter()
        .map(|mode| SelectionItem::new(mode.label()))
        .collect()
}
