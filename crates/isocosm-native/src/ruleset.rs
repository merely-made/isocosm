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
mod elapsed;
mod frame;
pub mod initiative;
pub(crate) mod pathfinder;
pub mod spells;
pub mod world;

pub use elapsed::{ElapsedClock, elapsed_clock};

pub const SECTION: &str = "isocosm-native:edition";
pub(crate) const ARS_RULES: &str = "isocosm-native:ars-rules";
const CAMPAIGN: &str = "isocosm-native:campaign";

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
    if let Some(bytes) = sections.get(ARS_RULES) {
        set.rules = serde_json::from_slice(bytes).map_err(|e| format!("campaign rule choices: {e}"))?;
    }
    set.validate()?;
    Ok(set)
}

pub fn edition(sections: &BTreeMap<String, Vec<u8>>) -> Result<String, String> {
    Ok(pack_set(sections)?.edition)
}

pub use crate::founding::edition_label as label;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Create(u64),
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
}

impl State {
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
        }
    }
    pub fn read(sections: &BTreeMap<String, Vec<u8>>) -> Result<Option<Self>, String> {
        sections
            .get(SECTION)
            .map(|bytes| {
                let state: Self =
                    serde_json::from_slice(bytes).map_err(|e| format!("edition state: {e}"))?;
                let set = pack_set(sections)?;
                let edition = set.edition.as_str();
                if state.version != 1
                    || !state.experimental
                    || state.next_item == 0
                    || state.log.len() > 4096
                    || state.cells_per_square == Some(0)
                    || state.sheets.values().any(|sheet| sheet.system != edition)
                    || (edition != pf2e::SYSTEM
                        && (state.encounter.is_some() || !state.events.is_empty() || state.check_dc.is_some()
                            || state.pending.is_some() || !state.activities.is_empty() || !state.immunities.is_empty()))
                    || (edition != pf2e::SYSTEM && edition != isocosm_system::ars::SYSTEM && !state.drafts.is_empty())
                    || (edition != isocosm_system::ars::SYSTEM && state.covenant.is_some())
                {
                    return Err("unsupported or invalid edition state".into());
                }
                if edition == isocosm_system::ars::SYSTEM {
                    ars::check(&state, &ars::catalog(&set)?.records)?;
                } else {
                    pathfinder::check(&state)?;
                    if edition == pf2e::SYSTEM { initiative::check(&state, sections)?; }
                }
                Records::read(&state.map())?;
                Ok(state)
            })
            .transpose()
    }
    pub fn map(&self) -> MapDocument {
        let mut map = MapDocument::new("Edition rules input", 1, 1);
        map.sheets = self.sheets.clone();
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
        self.system_data = map.system_data;
    }
    fn store(&self, sections: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
        sections.insert(
            SECTION.into(),
            serde_json::to_vec(self).map_err(|e| e.to_string())?,
        );
        Ok(())
    }
}

fn experimental() -> bool {
    true
}

pub fn token(id: u64) -> Result<TokenId, String> {
    u32::try_from(id)
        .map(TokenId)
        .map_err(|_| "native ID exceeds this edition adapter's token range".into())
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
    let entity = session.sim.state().population.get(body).ok_or("no native body")?;
    let (cells, parts) = entity.living().fold((0u64, 0u64), |(cells, parts), (id, _)|
        (cells + u64::from(cosmograph::anatomy::capacity(entity.extent(id))), parts + 1));
    if parts == 0 {
        return Err("the native body has no cells to wound".into());
    }
    u32::try_from((cells * percent).div_ceil(parts * 100).max(1)).map_err(|_| "wound cells overflow".into())
}

pub fn controls(session: &Session, access: OrdinaryAccess, actor: u64) -> bool {
    crate::native::seat_controls(session, access, actor).is_ok()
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
    let set = pack_set(sections)?;
    let edition = set.edition.as_str();
    let mut state =
        State::read(sections)?.unwrap_or_else(|| State::new(session.sim.genesis().seed));
    if state.log.len() >= 4096 {
        return Err("edition history limit reached".into());
    }
    let mut map = state.current_map(session)?;
    let poses = if matches!(action, Action::RuleUse { .. } | Action::CastNative { .. }) {
        let game = crate::native::GameBindings::decode(sections.get(crate::MODE).map_or(&[],Vec::as_slice))?;
        let current = game.current_positions(session);
        Some((game, current))
    } else { None };
    let (note, rolls) = if let Some(ruled) = world::rule(&set, &mut state, session, sections, access, action)? {
        ruled
    } else if edition == pf2e::SYSTEM {
        pathfinder::apply(&mut state, &mut map, session, sections, access, action, payload)?
    } else if edition == isocosm_system::ars::SYSTEM {
        ars::apply(ars::catalog(&set)?.as_ref(), &mut state, &mut map, session, sections, access, action, payload)?
    } else {
        actions::apply(&mut state, &mut map, session, sections, access, action, payload)?
    };
    crate::endpoint::board_hunks::settle(session, sections)?;
    if let Some((mut game, current)) = poses && game.recheck_positions(session, current) {
        sections.insert(crate::MODE.into(), game.encode()?);
    }
    initiative::settle(&mut state, &mut map, session, sections)?;
    state.take_map(map);
    state.log.push(Log {
        by: access.participant.0,
        tick: session.sim.state().tick,
        action: action.clone(),
        note,
        rolls,
    });
    state.store(sections)
}
