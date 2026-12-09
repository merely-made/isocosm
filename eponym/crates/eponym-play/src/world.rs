// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

//! Eponym's world on Cosmograph (wing ruling 755): a native session founded by
//! Eponym's pack, the one site it is played in lifted by isometer (670,
//! 696), and Eponym's meanings over its sites. A carve is an edit the sim
//! keeps, made through its carver's ledger; an inherited site a fact the
//! sim keeps. Saves carry genesis facts and ordered intents; restore
//! regrows the world and replays them.

use std::collections::BTreeMap;

use cosmograph::history::Command;
use cosmograph::schema::Id;
use cosmograph::{Execution, Session};
use cosmograph_overlay::eponym::{ActTarget, Actuation, EponymIntent, TimedAct};
use cosmograph_overlay::{ActKey, EntityHandle, WorldPoint};
use isometer_core::ground::Ground;
use isometer_core::snapshot::{self, hash_bytes};
use isometer_space::volume::Volume;
use isometer_space::{Edit, Op, edit::Shape};
use serde::{Deserialize, Serialize};

use crate::identity::{SubjectId, Tick};
use crate::{HistoryFactId, NativeFixtureProfile, NativeFixtureRecipe, SiteKind, SlotId, WorldMap};
use crate::founding::materials::{MaterialProfile, GENERATOR_VERSION as MATERIAL_GENERATOR_VERSION};
use crate::founding::materials::OWNED_GENERATOR_VERSION;
use crate::founding::spread::GENERATOR_VERSION as SPREAD_GENERATOR_VERSION;

mod spread;
mod restoring;
mod rounds;

pub const GENERATOR_VERSION: u32 = 4;
/// Rock held under the lifted window's lowest soil.
const DEPTH: i64 = 8;

/// `side` sites a side, each `2 * extent` cells across.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldConfig {
    pub side: u16,
    pub extent: i32,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            side: 8,
            extent: 64,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldIntent {
    Carve {
        tick: Tick,
        by: SubjectId,
        centre: [i32; 3],
        radius: i32,
    },
    InheritSite {
        tick: Tick,
        slot: SlotId,
        kind: SiteKind,
        fact: HistoryFactId,
    },
    /// Founding-only grammar appended after the original wire variants.
    /// Exactly one first marker is required by the material generator tag.
    MaterialProfile { profile: Box<MaterialProfile> },
    /// A distinct founding grammar preserves earlier material-profile bytes.
    OwnedMaterialProfile { profile: Box<MaterialProfile>, stock: cosmograph::projects::StockRules },
    SpreadMaterialProfile { profile: Box<crate::SpreadMaterialProfile> },
    /// An authored native material edit, appended to preserve archive tags.
    MaterialEdit { tick: Tick, edit: Edit },
    /// The world plays in rounds (case 1102): a founding marker after any
    /// profile marker, appended to preserve archive tags.
    Rounds,
}

impl WorldIntent {
    pub const fn tick(&self) -> Tick {
        match self {
            Self::Carve { tick, .. } | Self::InheritSite { tick, .. }
            | Self::MaterialEdit { tick, .. } => *tick,
            Self::MaterialProfile { .. } | Self::OwnedMaterialProfile { .. }
                | Self::SpreadMaterialProfile { .. } | Self::Rounds => Tick(0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldEvent {
    Carved {
        tick: Tick,
        by: SubjectId,
        centre: [i32; 3],
        radius: i32,
        removed: u32,
        ground_revision: u64,
    },
    SiteInherited {
        tick: Tick,
        slot: SlotId,
        kind: SiteKind,
        fact: HistoryFactId,
    },
    MaterialEdited { tick: Tick, moved: u32, ground_revision: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldSave {
    pub generator_version: u32,
    pub seed: u64,
    pub config: WorldConfig,
    pub base_hash: u64,
    pub intents: Vec<WorldIntent>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldError {
    InvalidSide,
    InvalidExtent,
    InvalidRadius,
    MissingSlot(SlotId),
    OutOfOrder {
        previous: Tick,
        next: Tick,
    },
    GeneratorDiverged {
        saved: u32,
        current: u32,
    },
    BaseDiverged {
        saved: u64,
        regrown: u64,
    },
    /// The sim refused what was asked of it.
    Refused,
    /// An intent named a sophont its participant does not play (152).
    NotPlayed,
    /// The contract carried what native cannot take yet (794).
    Unbuilt(&'static str),
    /// Play offered at the founding door, which takes none (794).
    NotFounding,
    /// A fixture recipe was offered outside its declared founding profile.
    NotFixture,
    InvalidMaterialProfile,
    Encode,
    Decode,
}

#[derive(Clone, Debug)]
pub struct World {
    seed: u64,
    config: WorldConfig,
    generator_version: u32,
    base_hash: u64,
    session: Session,
    site: Id,
    volume: Volume,
    map: WorldMap,
    /// Each subject's entity in the sim.
    subjects: BTreeMap<SubjectId, Id>,
    intents: Vec<WorldIntent>,
    events: Vec<WorldEvent>,
    last_tick: Option<Tick>,
}

impl World {
    /// Move the sole native owner out; the old world can no longer run.
    pub(crate) fn into_native(self) -> Session { self.session }

    pub fn generate(seed: u64, config: WorldConfig) -> Result<Self, WorldError> {
        Self::generate_version(seed, config, GENERATOR_VERSION)
    }
    pub fn generate_native_fixture(
        seed: u64, config: WorldConfig, profile: NativeFixtureProfile,
    ) -> Result<Self, WorldError> {
        let version = match profile {
            NativeFixtureProfile::PreciseCombatV1 => crate::founding::fixture::GENERATOR_VERSION,
        };
        Self::generate_version(seed, config, version)
    }

    /// A new material world requires its authored profile. Older generators
    /// and saved pooled holdings are not reconstructed or reissued here.
    pub fn generate_materials(seed: u64, config: WorldConfig, profile: MaterialProfile)
        -> Result<Self, WorldError> {
        Self::generate_material_profile(seed, config, profile, None)
    }

    pub fn generate_owned_materials(seed: u64, config: WorldConfig, profile: MaterialProfile,
        stock: cosmograph::projects::StockRules) -> Result<Self, WorldError> {
        Self::generate_material_profile(seed, config, profile, Some(stock))
    }

    fn generate_material_profile(seed: u64, config: WorldConfig, profile: MaterialProfile,
        stock: Option<cosmograph::projects::StockRules>) -> Result<Self, WorldError> {
        Self::check_config(config)?;
        let mut genesis = profile.genesis(seed, u32::from(config.side), config.extent as u64 * 2)
            .map_err(|_| WorldError::InvalidMaterialProfile)?;
        genesis.rules.owned_stock = stock.clone();
        genesis.validate().map_err(|_| WorldError::InvalidMaterialProfile)?;
        let (version, marker) = match stock {
            Some(stock) => (OWNED_GENERATOR_VERSION,
                WorldIntent::OwnedMaterialProfile { profile:Box::new(profile.clone()), stock }),
            None => (MATERIAL_GENERATOR_VERSION,
                WorldIntent::MaterialProfile { profile:Box::new(profile.clone()) }),
        };
        let mut world = Self::from_genesis(seed, config, version, genesis,
            cosmograph::schema::Movement::Journey, vec![marker])?;
        world.arrive_material_items(&profile)?;
        Ok(world)
    }

    pub fn material_profile(&self) -> Option<&MaterialProfile> {
        if ![MATERIAL_GENERATOR_VERSION, OWNED_GENERATOR_VERSION, SPREAD_GENERATOR_VERSION].contains(&self.generator_version) { return None; }
        match self.intents.first()? {
            WorldIntent::MaterialProfile { profile }
                | WorldIntent::OwnedMaterialProfile { profile, .. } => Some(profile),
            WorldIntent::SpreadMaterialProfile { profile } => Some(&profile.materials), _ => None,
        }
    }

    /// Each selected recipe is tied to its actual founding Arrive receipt.
    pub(crate) fn material_items(&self) -> Vec<(crate::ItemId, [i32; 3])> {
        let Some(profile) = self.material_profile() else { return Vec::new(); };
        profile.items.iter().zip(&self.session.entries).filter_map(|(item, entry)| {
            if !matches!(entry.command, Command::Arrive(_)) { return None; }
            let id = entry.outcome.strip_prefix("entity:")?.parse().ok()?;
            Some((crate::ItemId(id), item.at))
        }).collect()
    }

    /// The selected recipe, resolved from its genuine arrival or project output.
    pub fn material_recipe(&self, item: crate::ItemId) -> Option<&str> {
        let profile = self.material_profile()?;
        if let Some(index) = self.session.entries.iter().take(profile.items.len()).position(|entry|
            entry.outcome == format!("entity:{}", item.0))
        { return Some(&profile.items[index].recipe); }
        let project = self.sim().state().projects.records.values()
            .find(|project| project.output == Some(item.0))?;
        profile.recipes.contains_key(&project.recipe).then_some(project.recipe.as_str())
    }

    pub(crate) fn material_consumption(&self, item: crate::ItemId) -> Option<&str> {
        self.material_profile()?.recipes.get(self.material_recipe(item)?)?.consume.as_deref()
    }

    // Version 3 is an explicit source proposal, not a claimed released archive format.
    fn generate_version(seed: u64, config: WorldConfig, version: u32) -> Result<Self, WorldError> {
        let movement = match version {
            2 => cosmograph::schema::Movement::ImmediateV3,
            3 | GENERATOR_VERSION | crate::founding::fixture::GENERATOR_VERSION => cosmograph::schema::Movement::Journey,
            _ => return Err(WorldError::GeneratorDiverged { saved:version, current:GENERATOR_VERSION }),
        };
        Self::check_config(config)?;
        let side = config.extent as u64 * 2;
        let founding = match version {
            GENERATOR_VERSION => crate::founding::genesis,
            crate::founding::fixture::GENERATOR_VERSION => crate::founding::fixture_genesis,
            _ => crate::founding::legacy_genesis_v2,
        };
        let genesis = founding(seed, u32::from(config.side), side)
            .map_err(|_| WorldError::InvalidExtent)?;
        Self::from_genesis(seed, config, version, genesis, movement, Vec::new())
    }

    fn check_config(config: WorldConfig) -> Result<(), WorldError> {
        if !(2..=16).contains(&config.side) {
            return Err(WorldError::InvalidSide);
        }
        if !(8..=1 << 19).contains(&config.extent) {
            return Err(WorldError::InvalidExtent);
        }
        Ok(())
    }

    pub(crate) fn from_genesis(seed: u64, config: WorldConfig, version: u32,
        genesis: cosmograph::simulation::Genesis, movement: cosmograph::schema::Movement,
        intents: Vec<WorldIntent>) -> Result<Self, WorldError> {
        let side = config.extent as u64 * 2;
        let base_hash = hash_bytes(cosmograph::digest(&genesis).as_bytes());
        let session =
            Session::new_with_movement(genesis, Execution::Individuals, movement).map_err(|_| WorldError::Refused)?;
        let map = WorldMap::generate(&session.sim);
        let site = map
            .slots_of_kind(SiteKind::Settlement)
            .next()
            .map_or(0, |s| s.site);
        let end = [side as i64; 2];
        let volume = session
            .sim
            .volume(site, [0, 0], end, DEPTH)
            .map_err(|_| WorldError::Refused)?;
        Ok(Self {
            seed,
            config,
            base_hash,
            generator_version: version,
            session,
            site,
            volume,
            map,
            subjects: BTreeMap::new(),
            intents,
            events: Vec::new(),
            last_tick: None,
        })
    }

    pub const fn generator_version(&self) -> u32 { self.generator_version }
    pub(crate) const fn developed_bodies(&self) -> bool {
        matches!(self.generator_version, GENERATOR_VERSION | MATERIAL_GENERATOR_VERSION | OWNED_GENERATOR_VERSION
            | SPREAD_GENERATOR_VERSION | crate::founding::fixture::GENERATOR_VERSION)
    }
    pub(crate) fn select_native_recipe(&mut self, recipe: Option<NativeFixtureRecipe>) -> Result<(), WorldError> {
        if self.generator_version != crate::founding::fixture::GENERATOR_VERSION {
            return if recipe.is_none() { Ok(()) } else { Err(WorldError::NotFixture) };
        }
        let development = crate::founding::fixture::development(self.sim().genesis(), recipe)
            .ok_or(WorldError::Refused)?;
        self.run(Command::Revise { lineage: crate::founding::SOPHONT.into(), development })?;
        Ok(())
    }
    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub const fn config(&self) -> WorldConfig {
        self.config
    }
    pub const fn base_hash(&self) -> u64 {
        self.base_hash
    }

    pub(crate) fn borrowed_contract(&mut self) -> crate::contract::Borrowed<'_> {
        crate::contract::Borrowed::over_volume(&mut self.session, self.site, &self.volume)
    }
    /// The native session the world runs in.
    pub fn session(&self) -> &Session {
        &self.session
    }
    pub fn sim(&self) -> &cosmograph::Simulation {
        &self.session.sim
    }
    /// The site Eponym is played in.
    pub fn site(&self) -> Id {
        self.site
    }
    /// The played site, lifted with every edit.
    pub fn volume(&self) -> &Volume {
        &self.volume
    }
    pub fn ground(&self) -> &Ground {
        self.volume.ground()
    }
    pub fn map(&self) -> &WorldMap {
        &self.map
    }
    pub fn intents(&self) -> &[WorldIntent] {
        &self.intents
    }
    pub fn events(&self) -> &[WorldEvent] {
        &self.events
    }
    /// The sim's entity for `subject`.
    pub fn entity(&self, subject: SubjectId) -> Option<Id> {
        self.subjects.get(&subject).copied()
    }
    pub fn subjects(&self) -> impl Iterator<Item = (SubjectId, Id)> + '_ {
        self.subjects.iter().map(|(s, e)| (*s, *e))
    }
    pub fn bind(&mut self, subject: SubjectId, entity: Id) {
        self.subjects.insert(subject, entity);
    }

    /// Runs `command` in the sim, logged in its session: the contract's
    /// lowering and the founding door only.
    pub(crate) fn run(&mut self, command: Command) -> Result<String, WorldError> {
        self.session
            .command(command)
            .map_err(|_| WorldError::Refused)
    }

    /// The host's founding door: arrivals, bodies admitted and authored
    /// content, never play, which crosses the contract (794).
    pub fn found(&mut self, command: Command) -> Result<String, WorldError> {
        match command {
            Command::Arrive(_) | Command::Embody { .. } | Command::Develop { .. }
            | Command::Assert(_) => self.run(command),
            Command::Edit { by: cosmograph::schema::EditBy::Dev, .. } => self.run(command),
            _ => Err(WorldError::NotFounding),
        }
    }

    /// The sim's clock moves one tick.
    pub fn tick(&mut self) -> Result<(), WorldError> {
        self.session
            .advance(1)
            .map(|_| ())
            .map_err(|_| WorldError::Refused)
    }

    pub fn apply(&mut self, intent: WorldIntent) -> Result<WorldEvent, WorldError> {
        let tick = intent.tick();
        if let Some(previous) = self.last_tick
            && tick < previous
        {
            return Err(WorldError::OutOfOrder {
                previous,
                next: tick,
            });
        }
        let event = match intent.clone() {
            WorldIntent::MaterialProfile { .. } | WorldIntent::OwnedMaterialProfile { .. } | WorldIntent::SpreadMaterialProfile { .. }
                => return Err(WorldError::InvalidMaterialProfile),
            WorldIntent::Rounds => return Err(WorldError::Refused),
            WorldIntent::Carve {
                tick,
                by,
                centre,
                radius,
            } => {
                if radius < 0 {
                    return Err(WorldError::InvalidRadius);
                }
                let at = crate::walking::to_site(&self.volume, centre);
                let shape = Shape::Sphere {
                    centre: at,
                    radius: radius as u64,
                };
                let edit = Edit {
                    op: Op::Carve,
                    shape,
                };
                match self.entity(by) {
                    Some(body) => {
                        let act = TimedAct {
                            act: ActKey(crate::contract::CARVE.into()),
                            target: Some(ActTarget::Region {
                                centre: WorldPoint(centre),
                                radius: radius as u32,
                            }),
                        };
                        let drive = Actuation {
                            body: EntityHandle(body),
                            motion: None,
                            acts: vec![act],
                        };
                        self.submit(None, &EponymIntent::Drive(drive))?;
                    },
                    None => {
                        self.found(Command::Edit {
                            site: self.site,
                            edit: edit.clone(),
                            by: Default::default(),
                            to: Default::default(),
                        })?;
                    },
                }
                let atlas = self.session.sim.atlas().map_err(|_| WorldError::Refused)?;
                let removed = self
                    .volume
                    .apply(&atlas, self.site, &edit)
                    .map_err(|_| WorldError::Refused)?;
                let ground_revision = self.volume.revision();
                WorldEvent::Carved {
                    tick,
                    by,
                    centre,
                    radius,
                    removed,
                    ground_revision,
                }
            },
            WorldIntent::MaterialEdit { tick, edit } => {
                let atlas = self.session.sim.atlas().map_err(|_| WorldError::Refused)?;
                let mut projection = self.volume.clone();
                let moved = projection.apply(&atlas, self.site, &edit).map_err(|_| WorldError::Refused)?;
                self.found(Command::Edit { site: self.site, edit, by: Default::default(), to: Default::default() })?;
                let ground_revision = projection.revision();
                self.volume = projection;
                WorldEvent::MaterialEdited { tick, moved, ground_revision }
            }
            WorldIntent::InheritSite {
                tick,
                slot,
                kind,
                fact,
            } => {
                if !self.map.inherit(slot, kind, fact) {
                    return Err(WorldError::MissingSlot(slot));
                }
                let assertion = cosmograph::asserted::Assertion::Fact(cosmograph::asserted::Fact {
                    about: format!("site:{}", slot.site),
                    key: format!("inherit:{}", fact.0),
                    kind: crate::founding::SITE_FACT.into(),
                    text: kind.name().into(),
                    tags: Default::default(),
                });
                self.found(Command::Assert(assertion))?;
                WorldEvent::SiteInherited {
                    tick,
                    slot,
                    kind,
                    fact,
                }
            },
        };
        self.intents.push(intent);
        self.events.push(event);
        self.last_tick = Some(tick);
        Ok(event)
    }

    /// The sim's state hash beside the game's own record.
    pub fn state_hash(&self) -> Result<u64, WorldError> {
        let record = (self.base_hash, &self.subjects, &self.intents, &self.events);
        let game = snapshot::encode(&record).map_err(|_| WorldError::Encode)?;
        Ok(hash_bytes(&game) ^ self.session.sim.state_hash())
    }

    pub fn save_record(&self) -> WorldSave {
        WorldSave {
            generator_version: self.generator_version,
            seed: self.seed,
            config: self.config,
            base_hash: self.base_hash,
            intents: self.intents.clone(),
        }
    }

    pub fn save(&self) -> Result<Vec<u8>, WorldError> {
        snapshot::encode(&self.save_record()).map_err(|_| WorldError::Encode)
    }

    pub fn restore(bytes: &[u8]) -> Result<Self, WorldError> {
        let save: WorldSave = snapshot::decode(bytes).map_err(|_| WorldError::Decode)?;
        Self::restore_record(save)
    }

}

#[cfg(test)]
mod journey_tests;
