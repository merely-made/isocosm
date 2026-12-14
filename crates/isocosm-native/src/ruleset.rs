//! Edition state beside the native world, accepted only by its current host.
//! No position, body, terrain or native custody is saved a second time here.
use cosmograph::Session;
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_campaign::{Inventory, ItemId};
use isocosm_core::{FieldValue, MapDocument, Rng, RollRecord, SheetData, TokenId};
use isocosm_system::active_effects::{self as effects, Clock, Records};
use isocosm_system::pf2e::{self, draft::Draft};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The payload of `vtt.ruleset-scale`: native cells per five-foot square.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scale {
    pub(crate) cells_per_square: u32,
}

mod actions;
pub mod ars;
mod elapsed;
mod frame;
pub(crate) mod pathfinder;
pub mod spells;
pub mod world;

pub use elapsed::{ElapsedClock, elapsed_clock};

pub const SECTION: &str = "isocosm-native:edition";
pub(crate) const ARS_RULES: &str = "isocosm-native:ars-rules";
const CAMPAIGN: &str = "isocosm-native:campaign";

pub use crate::founding::{PackSet, default_edition, editions};

/// The edition the campaign was founded under (case 1029); a world with no
/// campaign record plays the 5e adapter it always has.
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
    /// Answer the pending decision of a creation draft.
    Choose {
        actor: u64,
        slot: String,
        value: String,
    },
    /// Take back a draft's last choice.
    Undo(u64),
    /// Record a complete draft as the character's sheet.
    Finish(u64),
    /// Abandon an unfinished draft.
    Discard(u64),
    /// Earlier ledgers logged a start without its native site or confirmed roster.
    StartEncounter,
    /// Roll initiative for the confirmed residents of one native site (GM only).
    StartEncounterAt { site: u64, bodies: Vec<u64> },
    EndEncounter,
    EndTurn(u64),
    RaiseShield(u64),
    /// A skill check against the table's current DC.
    Check {
        actor: u64,
        skill: String,
    },
    /// A GM seat moves the DC that skill checks are made against.
    SetDc(i64),
    /// One action moving to a native cell, measured against Speed.
    Stride {
        actor: u64,
        to: [i64; 3],
    },
    /// A GM seat rules a Stride within Speed where no scale is set.
    RuleStride {
        actor: u64,
        to: [i64; 3],
    },
    /// A GM seat's ruling that a creature is, or is no longer, off-guard.
    OffGuard {
        target: u64,
        on: bool,
    },
    /// The defender's choice on a paused hit: Shield Block or take it.
    Block {
        target: u64,
        block: bool,
    },
    /// Battle Medicine: one action, a healer's toolkit, an adjacent target.
    BattleMedicine {
        actor: u64,
        target: u64,
    },
    /// Begin Treat Wounds (10 minutes) or rest (8 hours); completes once
    /// consented native downtime has passed.
    Begin {
        actor: u64,
        target: u64,
        kind: String,
    },
    Complete(u64),
    /// Cast a learned Ars formulaic spell on oneself (case 1063).
    CastSpell {
        actor: u64,
        spell: String,
    },
    /// A GM seat adds a summa to the Ars covenant's library; the payload
    /// names its subject, Level and Quality.
    AddSumma,
    /// Associate a library copy with its already admitted physical item.
    BindSumma { copy: ItemId },
    /// Begin a season of study from the covenant library's summa.
    Study {
        actor: u64,
        summa: usize,
    },
    StudyCopy {
        actor: u64,
        copy: ItemId,
    },
    /// A GM seat rules a use of a world record (a spell, action or item
    /// that edits matter; destructible volumes brief §11.2) by `actor`,
    /// aimed on the actor's site. `damage` is the dice the use rolls where
    /// the record's strike states none.
    RuleUse {
        actor: u64,
        record: String,
        aim: world::UseAim,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        damage: Option<String>,
    },
    /// A GM seat names the world material a pack's material name reads as
    /// at this table; no key puts the name back to the world's own.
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
    /// Authored native base cells per five-foot square. None needs a DM ruling.
    pub cells_per_square: Option<u32>,
    pub log: Vec<Log>,
    /// Creation drafts: the choices only, the character rebuilt from them.
    /// A finished draft stays as the record of how its sheet was made.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub drafts: BTreeMap<TokenId, Draft>,
    /// Encounter mode as the edition declares it (case 1026): initiative
    /// order, actions, reaction and attacks per turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encounter: Option<pf2e::play::Encounter>,
    /// Accepted elapsed time below the next native tick, across encounters.
    #[serde(default, skip_serializing_if = "cosmograph::schema::is_zero_tick")]
    pub elapsed_remainder_microseconds: u64,
    /// The DC a GM seat set for skill checks; absent is the 1st-level 15.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_dc: Option<i64>,
    /// A hit waiting on the defender's reaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<pf2e::play::Pending>,
    /// Activities waiting on native time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activities: Vec<pf2e::play::Activity>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub immunities: Vec<pf2e::play::Immunity>,
    /// Ars Magica's covenant, in edition state for now (case 1063).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covenant: Option<ars::Covenant>,
    /// Pack material names to the world material keys this table reads
    /// them as, where a GM seat named one ([`world`]).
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
                        && (state.encounter.is_some() || state.check_dc.is_some()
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
                }
                Records::read(&state.map())?;
                Ok(state)
            })
            .transpose()
    }
    /// Pure rules input. These zero coordinates are never published as a pose.
    /// Self-touch casting is local; attacks validate range separately.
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

/// The native clock and sky: Sun durations end at the next native sunrise or
/// sunset (case 1063). A clock unit the sky cannot read leaves Sun refused.
pub fn clock(session: &Session) -> Clock {
    Clock::from_native(&session.sim, None).unwrap_or(Clock {
        tick: session.sim.state().tick,
        tick_microseconds: session.sim.genesis().rules.tick_microseconds(),
        next_sun: None,
        next_daily_preparation: None,
    })
}

/// The native cells a wound costs on `body` (case 1069): `percent` of the
/// body's typical part (its cells over its living parts), at least one. A
/// native wound lands on one part, so a share of the whole body would sever.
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
        state.take_map(state.current_map(session)?);
        state.store(sections)?;
    }
    Ok(())
}

/// This runs inside World::product_sections, hence a refusal publishes no
/// prefix, no dice advance and no accepted family record.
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
    // An action's edits land within its resolution, and what they set
    // moving settles before the next turn reads the board (brief §11.7).
    crate::endpoint::board_hunks::settle(session, sections)?;
    if let Some((mut game, current)) = poses && game.recheck_positions(session, current) {
        sections.insert(crate::MODE.into(), game.encode()?);
    }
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
