use cosmograph::Session;
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_campaign::{Inventory, ItemId};
use isocosm_core::{FieldValue, MapDocument, Rng, RollRecord, SheetData, TokenId};
use isocosm_system::active_effects::{self as effects, Clock, Records};
use isocosm_system::pf2e::{self, draft::Draft};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scale {
    pub(crate) cells_per_square: u32,
}

mod actions;
pub mod ars;
mod bounds;
mod copies;
pub(crate) mod dnd;
mod elapsed;
pub(crate) mod fight;
pub(crate) mod forms;
mod frame;
pub mod initiative;
#[cfg(test)]
mod log_tests;
mod names;
pub(crate) mod sight;
pub(crate) mod pathfinder;
pub mod spells;
pub mod world;

pub use dnd::{Deed, Lean, Stats, TurnUse};
pub use elapsed::{ElapsedClock, elapsed_clock};
pub use names::{character_name, named};

const LOG_LIMIT: usize = 4096;
const LOG_KEPT: usize = 3072;
const LOG_BYTE_LIMIT: usize = 768 * 1024;
const LOG_BYTES_KEPT: usize = 512 * 1024;

pub const SECTION: &str = "isocosm-native:edition";
pub(crate) const ARS_RULES: &str = "isocosm-native:ars-rules";
use crate::founding::CAMPAIGN_SECTION as CAMPAIGN;

pub use crate::founding::{PackSet, default_edition, editions};

pub fn pack_set(sections: &BTreeMap<String, Vec<u8>>) -> Result<PackSet, String> {
    #[derive(Deserialize)]
    struct Founded {
        content: Founding,
    }
    #[derive(Deserialize)]
    struct Founding {
        #[serde(default = "default_edition")]
        edition: PackSet,
    }
    let Some(bytes) = sections.get(CAMPAIGN) else {
        if sections.contains_key(ARS_RULES) { return Err("saved Ars rules have no campaign".into()); }
        return Ok(default_edition());
    };
    let founded: Founded =
        serde_json::from_slice(bytes).map_err(|e| format!("campaign founding: {e}"))?;
    let mut set = founded.content.edition;
    ars::add_books(&mut set, sections)?;
    if let Some(bytes) = sections.get(ARS_RULES) {
        set.rules = serde_json::from_slice(bytes).map_err(|e| format!("campaign rule choices: {e}"))?;
    }
    set.validate()?;
    Ok(set)
}

pub fn edition(sections: &BTreeMap<String, Vec<u8>>) -> Result<String, String> {
    Ok(pack_set(sections)?.edition)
}

pub(crate) use frame::playing;
pub use crate::founding::edition_label as label;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Create(u64),
    Make {
        actor: u64,
        stats: Stats,
    },
    Creature {
        actor: u64,
        creature: String,
    },
    EditSheet {
        actor: u64,
        numbers: BTreeMap<String, i64>,
        flags: BTreeMap<String, bool>,
    },
    GiveItem {
        actor: u64,
        item: String,
        count: u32,
    },
    Teach {
        actor: u64,
        spell: String,
        ability: String,
    },
    Heal {
        target: u64,
        amount: u32,
    },
    Strike {
        actor: u64,
        target: u64,
        with: String,
    },
    Roll {
        dice: String,
    },
    CombatGear {
        actor: u64,
        weapon_initiative: i64,
        burden: i64,
    },
    Adjust {
        actor: u64,
        field: String,
        delta: i64,
    },
    Learn(u64),
    Give {
        actor: u64,
        template: String,
    },
    Equip {
        actor: u64,
        item: ItemId,
    },
    Cast {
        actor: u64,
        item: ItemId,
        rank: u8,
    },
    Attack {
        actor: u64,
        target: u64,
    },
    RuleAttack {
        actor: u64,
        target: u64,
    },
    Damage {
        target: u64,
        amount: u32,
    },
    Dismiss {
        actor: u64,
        effect: u64,
    },
    Calibrate,
    UseRulings,
    Choose {
        actor: u64,
        slot: String,
        value: String,
    },
    Undo(u64),
    Finish(u64),
    Discard(u64),
    ScheduleEvent(initiative::Trigger),
    CancelEvent(String),
    ReopenPassage(String),
    JoinEncounterAt { site: u64, bodies: Vec<u64> },
    StartEncounter,
    StartEncounterAt { site: u64, bodies: Vec<u64> },
    EndEncounter,
    EndTurn(u64),
    RaiseShield(u64),
    Check {
        actor: u64,
        skill: String,
    },
    SetDc(i64),
    Stride {
        actor: u64,
        to: [i64; 3],
    },
    RuleStride {
        actor: u64,
        to: [i64; 3],
    },
    OffGuard {
        target: u64,
        on: bool,
    },
    Block {
        target: u64,
        block: bool,
    },
    BattleMedicine {
        actor: u64,
        target: u64,
    },
    Begin {
        actor: u64,
        target: u64,
        kind: String,
    },
    Complete(u64),
    CastSpell {
        actor: u64,
        spell: String,
    },
    Ars(ars::Deed),
    Dnd(dnd::Deed),
    AddSumma,
    BindSumma { copy: ItemId },
    Study {
        actor: u64,
        summa: usize,
    },
    StudyCopy {
        actor: u64,
        copy: ItemId,
    },
    RuleUse {
        actor: u64,
        record: String,
        aim: world::UseAim,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        damage: Option<String>,
    },
    MapMaterial {
        name: String,
        key: Option<String>,
    },
    GrantSpell {
        actor: u64,
        spell: spells::Spell,
        grant: Option<spells::Grant>,
    },
    Inorganic { actor: u64, inorganic: bool },
    SpellFocus { actor: u64, available: bool },
    CastNative {
        actor: u64,
        spell: spells::Spell,
        target: spells::SpellTarget,
        rank: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Log {
    pub by: u64,
    pub tick: u64,
    pub action: Action,
    pub note: String,
    pub rolls: Vec<RollRecord>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub version: u32,
    #[serde(default = "experimental")]
    pub experimental: bool,
    pub sheets: BTreeMap<TokenId, SheetData>,
    pub inventories: BTreeMap<TokenId, Inventory>,
    pub weapon_damage: BTreeMap<ItemId, String>,
    pub system_data: BTreeMap<String, FieldValue>,
    pub rng: Rng,
    pub next_item: u64,
    pub cells_per_square: Option<u32>,
    pub log: Vec<Log>,
    #[serde(default, skip_serializing_if = "cosmograph::schema::is_zero_tick")]
    pub folded: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub drafts: BTreeMap<TokenId, Draft>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encounter: Option<pf2e::play::Encounter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<initiative::Event>,
    #[serde(default, skip_serializing_if = "cosmograph::schema::is_zero_tick")]
    pub elapsed_remainder_microseconds: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_dc: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<pf2e::play::Pending>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activities: Vec<pf2e::play::Activity>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub immunities: Vec<pf2e::play::Immunity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covenant: Option<ars::Covenant>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub materials: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub conditions: BTreeMap<TokenId, BTreeMap<String, i64>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub turns: BTreeMap<TokenId, TurnUse>,
}

impl State {
    /// Only the visible frame. Do not project an entire build, an unfinished
    /// draft, numerical abilities or the person's ancestry record to a seat.
    pub(crate) fn suggested_frame(&self, entity: u64) -> Option<&'static str> {
        let id = token(entity).ok()?;
        let sheet = self.sheets.get(&id)?;
        match sheet.system.as_str() {
            pf2e::SYSTEM => {
                // The completed draft has already been validated at admission.
                let ancestry = self.drafts.get(&id)?.choices.iter().find(|c| c.slot=="ancestry")?;
                match ancestry.value.as_str() {
                    "dwarf" => Some("frame:stocky"),
                    _ => None,
                }
            },
            "5e-srd" => match sheet.text("creature")? {
                "wolf" | "dire-wolf" => Some("frame:wolf"),
                "goblin" => Some("frame:goblin"),
                "orc" => Some("frame:orc"),
                "skeleton" => Some("frame:bones"),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn new(seed: u64) -> Self {
        Self {
            version: 1,
            experimental: true,
            sheets: BTreeMap::new(),
            inventories: BTreeMap::new(),
            weapon_damage: BTreeMap::new(),
            system_data: BTreeMap::new(),
            rng: Rng::new(seed),
            next_item: 1,
            cells_per_square: None,
            log: Vec::new(),
            folded: 0,
            drafts: BTreeMap::new(),
            encounter: None,
            events: Vec::new(),
            elapsed_remainder_microseconds: 0,
            check_dc: None,
            pending: None,
            activities: Vec::new(),
            immunities: Vec::new(),
            covenant: None,
            materials: BTreeMap::new(),
            conditions: BTreeMap::new(),
            turns: BTreeMap::new(),
        }
    }
    pub fn read(sections: &BTreeMap<String, Vec<u8>>) -> Result<Option<Self>, String> {
        sections
            .get(SECTION)
            .map(|bytes| {
                let mut state: Self =
                    serde_json::from_slice(bytes).map_err(|e| format!("edition state: {e}"))?;
                bounds::settle(&mut state);
                let set = pack_set(sections)?;
                let edition = set.edition.as_str();
                if state.version != 1
                    || !state.experimental
                    || state.next_item == 0
                    || state.log.iter().filter(|entry| !keeps(&entry.action)).count() > LOG_LIMIT
                    || state.cells_per_square == Some(0)
                    || state.sheets.values().any(|sheet| sheet.system != edition)
                    || (edition != pf2e::SYSTEM
                        && (!state.events.is_empty() || state.pending.is_some() || !state.activities.is_empty()
                            || !state.immunities.is_empty()))
                    || (edition != pf2e::SYSTEM && edition != isocosm_system::ars::SYSTEM && !state.drafts.is_empty())
                    || (edition != isocosm_system::ars::SYSTEM && state.covenant.is_some())
                {
                    return Err("unsupported or invalid edition state".into());
                }
                if edition == isocosm_system::ars::SYSTEM {
                    ars::check(&state, &ars::catalog(&set)?.records)?;
                } else {
                    pathfinder::check(&state)?;
                }
                initiative::check(&state, sections)?;
                Records::read(&state.map())?;
                Ok(state)
            })
            .transpose()
    }
    pub fn entries_made(&self) -> u64 {
        self.folded + self.log.len() as u64
    }
    fn fold_log(&mut self) {
        let before = self.log.len();
        let sizes: Vec<usize> = self.log.iter().map(stored_bytes).collect();
        let mut bytes: usize = sizes.iter().sum();
        if before < LOG_LIMIT && bytes < LOG_BYTE_LIMIT {
            return;
        }
        let most_entries = if before < LOG_LIMIT { before } else { LOG_KEPT };
        let most_bytes = if bytes < LOG_BYTE_LIMIT { bytes } else { LOG_BYTES_KEPT };
        let mut left = before;
        let mut sizes = sizes.into_iter();
        self.log.retain(|entry| {
            let size = sizes.next().unwrap_or(0);
            let dropped = (left > most_entries || bytes > most_bytes) && !keeps(&entry.action);
            if dropped {
                left -= 1;
                bytes -= size;
            }
            !dropped
        });
        self.folded += (before - self.log.len()) as u64;
    }
    pub fn map(&self) -> MapDocument {
        let mut map = MapDocument::new("Edition rules input", 1, 1);
        map.sheets = self.sheets.clone();
        map.conditions = self.conditions.clone();
        map.system_data = self.system_data.clone();
        map.tokens = self
            .sheets
            .keys()
            .map(|id| isocosm_core::Token {
                id: *id,
                at: (0, 0),
                facing: Default::default(),
                sprite: String::new(),
                owner: None,
            })
            .collect();
        map
    }
    pub fn current_map(&self, session: &Session) -> Result<MapDocument, String> {
        elapsed_clock(session, Some(self))?;
        let mut map = self.map();
        effects::advance(&mut map, clock(session))?;
        Ok(map)
    }
    fn take_map(&mut self, map: MapDocument) {
        self.sheets = map.sheets;
        self.conditions = map.conditions;
        let sheets = &self.sheets;
        self.conditions.retain(|id, _| sheets.get(id).is_some_and(|sheet| sheet.system == "5e-srd"));
        self.system_data = map.system_data;
    }
    pub(crate) fn store(&self, sections: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
        sections.insert(
            SECTION.into(),
            serde_json::to_vec(self).map_err(|e| e.to_string())?,
        );
        Ok(())
    }
}

fn stored_bytes(entry: &Log) -> usize {
    serde_json::to_vec(entry).map_or(0, |bytes| bytes.len())
}

fn keeps(action: &Action) -> bool {
    matches!(action, Action::ScheduleEvent(_))
}

fn experimental() -> bool {
    true
}

pub fn token(id: u64) -> Result<TokenId, String> {
    u32::try_from(id)
        .map(TokenId)
        .map_err(|_| "ID exceeds this edition adapter's token range".into())
}

pub fn clock(session: &Session) -> Clock {
    Clock::from_native(&session.sim, None).unwrap_or(Clock {
        tick: session.sim.state().tick,
        tick_microseconds: session.sim.genesis().rules.tick_microseconds(),
        next_sun: None,
        next_daily_preparation: None,
    })
}

pub fn typical_part_cells(session: &Session, body: u64, percent: u64) -> Result<u32, String> {
    let entity = session.sim.state().population.get(body).ok_or("no character")?;
    let (cells, parts) = entity.living().fold((0u64, 0u64), |(cells, parts), (id, _)|
        (cells + u64::from(cosmograph::anatomy::capacity(entity.extent(id))), parts + 1));
    if parts == 0 {
        return Err("the character has no cells to wound".into());
    }
    u32::try_from((cells * percent).div_ceil(parts * 100).max(1)).map_err(|_| "wound cells overflow".into())
}

pub fn controls(session: &Session, access: OrdinaryAccess, actor: u64) -> bool {
    crate::native::seat_controls(session, access, actor).is_ok()
        && !crate::native::handoff::waits(session, actor)
        && session
            .sim
            .state()
            .population
            .get(actor)
            .is_some_and(|body| body.alive)
}

pub fn measured_reach(
    state: &State,
    session: &Session,
    sections: &BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    actor: u64,
    target: u64,
) -> Result<(), String> {
    if state.cells_per_square.is_none() {
        return Err("physical scale is undeclared".into());
    }
    frame::reach(state, session, sections, access, actor, target, &[]).map(|_| ())
}

pub(crate) fn free_roll(
    session: &Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    expr: &str,
) -> Result<(i32, Vec<u16>), String> {
    let mut state =
        State::read(sections)?.unwrap_or_else(|| State::new(session.sim.genesis().seed));
    let rolled = isocosm_core::roll(expr, &mut state.rng)
        .ok_or("the dice do not understand that; try 2d6+3")?;
    state.store(sections)?;
    Ok(rolled)
}

pub fn settle(session: &Session, sections: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    if let Some(mut state) = State::read(sections)? {
        let mut map = state.current_map(session)?;
        initiative::settle(&mut state, &mut map, session, sections)?;
        state.take_map(map);
        state.store(sections)?;
    }
    Ok(())
}

pub fn apply(
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    action: &Action,
    payload: &[u8],
) -> Result<(), String> {
    crate::native::current_access(session, access)?;
    crate::native::seats::require_held(sections.get(crate::MODE).map_or(&[][..], Vec::as_slice), access)?;
    if let Some(body) = action.lands_on(payload) {
        playing(session, body)?;
    }
    sight::require(session, sections, access, action, payload)?;
    let set = pack_set(sections)?;
    let edition = set.edition.as_str();
    let mut state =
        State::read(sections)?.unwrap_or_else(|| State::new(session.sim.genesis().seed));
    state.fold_log();
    let mut map = state.current_map(session)?;
    let poses = if matches!(action, Action::RuleUse { .. } | Action::CastNative { .. }) {
        let game = crate::native::GameBindings::decode(sections.get(crate::MODE).map_or(&[],Vec::as_slice))?;
        let current = game.current_positions(session);
        Some((game, current))
    } else { None };
    let (note, rolls) = if let Some(ruled) = world::rule(&set, &mut state, session, sections, access, action)? {
        ruled
    } else if let Some(done) = fight::apply(edition, &mut state, &mut map, session, sections, access, action, payload)? {
        done
    } else if edition == pf2e::SYSTEM {
        pathfinder::apply(&mut state, &mut map, session, sections, access, action, payload)?
    } else if edition == isocosm_system::ars::SYSTEM {
        ars::apply(ars::catalog(&set)?.as_ref(), &mut state, &mut map, session, sections, access, action, payload)?
    } else {
        actions::apply(&mut state, &mut map, session, sections, access, action, payload)?
    };
    crate::endpoint::board_hunks::settle(session, sections)?;
    if let Some((mut game, current)) = poses && crate::native::keep_standing(session, &mut game, current) {
        sections.insert(crate::MODE.into(), game.encode()?);
    }
    initiative::settle(&mut state, &mut map, session, sections)?;
    names::name_sheets(&mut map, session);
    state.take_map(map);
    let note = named(&note, session);
    let rolls = rolls.into_iter().map(|roll| RollRecord { by: names::roller(&roll.by, session), ..roll }).collect();
    state.log.push(Log {
        by: access.participant.0,
        tick: session.sim.state().tick,
        action: action.clone(),
        note,
        rolls,
    });
    state.store(sections)
}
