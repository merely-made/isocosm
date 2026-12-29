use super::RecipeBinding;
use cosmograph::{Command, Session, schema::{Id, Key}};
use isometer_space::places::{Cap, PlaceId, Places, Rules};
use serde::{Deserialize, Serialize};
mod spatial;
pub use spatial::{CharacterSpatialPlacement,SpatialSense};
pub(crate) use spatial::{place_spatial_character,rotate};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacementWindow { pub min: [i64; 2], pub max: [i64; 2], pub depth: i64 }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterPlacement {
    pub character: Key,
    pub site: Id,
    pub patch: PlaceId,
    pub body_revision: u64,
    pub terrain_revision: String,
    pub at: [i64; 3],
    pub window: PlacementWindow,
    pub places: Rules,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PositionBinding {
    pub entity: Id,
    pub placement: CharacterPlacement,
    pub patch_entry: Key,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resident_since: Option<cosmograph::schema::Tick>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial: Option<SpatialSense>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParticipantInput { Existing(Id), Join }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterControl { pub character: Key, pub participant: ParticipantInput }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlBinding {
    pub entity: Id,
    pub participant: Id,
    pub join_entry: Option<Key>,
    pub take_entry: Key,
}

pub(crate) struct PlacementGeometry {
    pub volume: isometer_space::volume::Volume,
    pub places: std::rc::Rc<Places>,
}

#[derive(PartialEq, Eq)]
struct GeometryKey {
    site: Id,
    window: PlacementWindow,
    places: Rules,
    terrain: String,
    matter: u64,
}

const KEPT_GEOMETRY: usize = 8;

std::thread_local! {
    static GEOMETRY: std::cell::RefCell<std::collections::VecDeque<(GeometryKey, std::rc::Rc<PlacementGeometry>)>> =
        const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
    static MATTER: std::cell::RefCell<Vec<(isometer_space::store::SiteStore<u8>, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
}
const KEPT_MATTER: usize = 16;

fn deviated(session: &Session, site: Id) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let Some(store) = session.sim.state().stores.get(&site) else { return 0 };
    let root = store.root();
    if let Some(known) = MATTER.with_borrow(|held| held.iter().find(|(read, _)| read.root() == root).map(|(_, m)| *m)) {
        return known;
    }
    let mut hasher = DefaultHasher::new();
    for (chunk, cells) in store.deviations() { (chunk, cells).hash(&mut hasher); }
    let matter = hasher.finish();
    MATTER.with_borrow_mut(|held| { held.insert(0, (store.clone(), matter)); held.truncate(KEPT_MATTER); });
    matter
}

pub(crate) fn matter(session: &Session, site: Id) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    deviated(session, site).hash(&mut hasher);
    if let Some(table) = session.sim.state().hunks.get(&site).filter(|table| **table != Default::default()) {
        cosmograph::digest(table).hash(&mut hasher);
    }
    hasher.finish()
}

pub(crate) fn geometry(session: &Session, site: Id, window: &PlacementWindow, places: Rules)
    -> Result<std::rc::Rc<PlacementGeometry>, String> {
    let key = GeometryKey { site, window: window.clone(), places,
        terrain: session.sim.terrain_revision(), matter: matter(session, site) };
    let hit = GEOMETRY.with_borrow(|kept| kept.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone()));
    if let Some(hit) = hit { return Ok(hit); }
    let volume = session.sim.volume(site, window.min, window.max, window.depth)?;
    let places = std::rc::Rc::new(Places::derive(&volume, places)?);
    let ground = std::rc::Rc::new(PlacementGeometry { volume, places });
    GEOMETRY.with_borrow_mut(|kept| {
        kept.truncate(KEPT_GEOMETRY - 1);
        kept.push_front((key, ground.clone()));
    });
    Ok(ground)
}

impl CharacterPlacement {
    pub(crate) fn geometry(&self, session: &Session) -> Result<std::rc::Rc<PlacementGeometry>, String> {
        geometry(session, self.site, &self.window, self.places)
    }
    pub(crate) fn check(&self, session: &Session, entity: Id, placed: bool) -> Result<(), String> {
        if self.window.depth < 0 || matches!(self.places.cap, Cap::Own(sides) if sides.contains(&0)) {
            return Err("character geometry contains an invalid authored depth or patch cap".into());
        }
        let native = session.sim.state().population.get(entity).ok_or("placement character is absent")?;
        if native.authored.as_ref().map(|fill| &fill.key) != Some(&self.character)
            || (!placed && !native.alive) || native.body.is_none() || native.body_revision != self.body_revision
            || native.resident_site() != Some(self.site) || self.patch.site != self.site
            || session.sim.terrain_revision() != self.terrain_revision
            || placed && native.patch != Some(self.patch)
        { return Err("character geometry names a stale character, site, patch or terrain".into()); }
        let geometry = self.geometry(session)?;
        let volume = &geometry.volume;
        if !volume.holds(self.at[0], self.at[2]) || self.at[1] < volume.datum
            || self.at[1] >= volume.ceiling()
        { return Err("character position is outside the authored window".into()); }
        let places = &geometry.places;
        if !places.places.contains_key(&self.patch) || places.place_at(self.at) != Some(self.patch)
            || !volume.material(self.at).is_some_and(|material|
                material == volume.materials.air || material == volume.materials.water)
        { return Err("character position is outside the realized clear patch".into()); }
        Ok(())
    }
}

impl super::GameBindings {
    pub(crate) fn current_positions(&self, session: &Session) -> Vec<Key> {
        self.positions().iter().filter(|(_, p)| p.current(session).is_ok())
            .map(|(key, _)| key.clone()).collect()
    }

    pub(crate) fn recheck_positions(&mut self, session: &Session, keys: Vec<Key>) -> bool {
        let revision = session.sim.terrain_revision();
        let mut changed = false;
        for key in keys {
            let Some(mut p) = self.positions().get(&key).cloned() else {continue};
            if p.placement.terrain_revision == revision { continue; }
            p.placement.terrain_revision.clone_from(&revision);
            if p.current(session).is_ok() {
                self.record_position(key, p);
                changed = true;
            }
        }
        changed
    }
}

impl PositionBinding {
    pub(crate) fn validate(&self, session: &Session, character: &str, recipe: &RecipeBinding)
        -> Result<(), String> {
        if self.entity != recipe.entity || self.placement.character != character {
            return Err("position binding differs from its admitted character".into());
        }
        if let Some(spatial)=&self.spatial {spatial.validate()?;}
        let entry = session.entries.iter().find(|entry| entry.id == self.patch_entry)
            .ok_or("position binding's patch entry is absent")?;
        let developed = session.entries.iter().find(|entry| entry.id == recipe.develop_entry)
            .ok_or("position binding's development entry is absent")?;
        if !matches!(&entry.command, Command::Patch { entity, patch }
            if *entity == self.entity && *patch == Some(self.placement.patch))
            || entry.outcome != "placed" || entry.order <= developed.order
        { return Err("position binding differs from accepted placement history".into()); }
        Ok(())
    }

    pub fn current(&self, session: &Session) -> Result<[i64; 3], String> {
        self.placement.check(session, self.entity, true)?;
        let native = session.sim.state().population.get(self.entity).ok_or("position character is absent")?;
        if self.resident_since != Some(native.arrived) {
            return Err("character position belongs to an unstamped or earlier visit".into());
        }
        if let Some(spatial)=&self.spatial {spatial.check(session,&self.placement)?;}
        Ok(self.placement.at)
    }
}

impl ControlBinding {
    pub(crate) fn validate(&self, session: &Session, recipe: &RecipeBinding) -> Result<(), String> {
        if self.entity != recipe.entity || !session.sim.state().population.get(self.participant)
            .is_some_and(cosmograph::directing::is_participant)
        { return Err("control binding names another character or no participant".into()); }
        let taken = session.entries.iter().find(|entry| entry.id == self.take_entry)
            .ok_or("control binding's take entry is absent")?;
        let developed = session.entries.iter().find(|entry| entry.id == recipe.develop_entry)
            .ok_or("control binding's development entry is absent")?;
        if !matches!(&taken.command, Command::Take { participant, critter } | Command::TakeAlso { participant, critter }
            if *participant == self.participant && *critter == self.entity)
            || taken.outcome != "taken" || taken.order <= developed.order
        { return Err("control binding differs from accepted take history".into()); }
        if let Some(join) = &self.join_entry {
            let joined = session.entries.iter().find(|entry| &entry.id == join)
                .ok_or("control binding's join entry is absent")?;
            if !matches!(&joined.command, Command::Join)
                || joined.outcome != format!("participant:{}", self.participant)
                || joined.order >= taken.order || joined.tick != taken.tick
            { return Err("control binding differs from accepted join history".into()); }
        }
        Ok(())
    }

    pub fn current(&self, session: &Session) -> bool {
        session.sim.plays_body(self.participant, self.entity)
    }
}

pub(crate) fn place_character(session: &mut Session, input: &CharacterPlacement,
    recipe: &RecipeBinding) -> Result<PositionBinding, String> {
    record_placement(&mut cosmograph_host::world::Recorded::new(session), input, recipe)
}

pub(super) fn record_placement(session: &mut cosmograph_host::world::Recorded<'_>,
    input: &CharacterPlacement, recipe: &RecipeBinding) -> Result<PositionBinding, String> {
    input.check(session, recipe.entity, false)?;
    session.command(Command::Patch { entity: recipe.entity, patch: Some(input.patch) })?;
    let binding = PositionBinding { entity: recipe.entity, placement: input.clone(),
        patch_entry: session.entries.last().ok_or("patch entry is absent")?.id.clone(),
        resident_since: Some(session.sim.state().population.get(recipe.entity)
            .ok_or("position character is absent")?.arrived), spatial:None };
    binding.validate(session, &input.character, recipe)?;
    binding.current(session)?;
    Ok(binding)
}

pub(crate) fn take_character(session: &mut Session, input: &CharacterControl,
    recipe: &RecipeBinding) -> Result<ControlBinding, String> {
    let (participant, join_entry) = match input.participant {
        ParticipantInput::Existing(id) => (id, None),
        ParticipantInput::Join => {
            let joined = session.command(Command::Join)?;
            let id = joined.strip_prefix("participant:").ok_or("join returned no participant")?
                .parse::<Id>().map_err(|_| "join returned an invalid participant")?;
            let entry = session.entries.last().ok_or("join entry is absent")?.id.clone();
            (id, Some(entry))
        },
    };
    if super::handoff::holders(session, recipe.entity).any(|held| held != participant) {
        return Err("someone else plays that character".into());
    }
    if session.sim.played(participant).is_empty() {
        session.command(Command::Take { participant, critter: recipe.entity })?;
    } else {
        session.command(Command::TakeAlso { participant, critter: recipe.entity })?;
    }
    let binding = ControlBinding { entity: recipe.entity, participant, join_entry,
        take_entry: session.entries.last().ok_or("take entry is absent")?.id.clone() };
    binding.validate(session, recipe)?;
    Ok(binding)
}
