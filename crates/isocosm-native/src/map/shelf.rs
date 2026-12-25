use cosmograph::schema::{Id, Key};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use super::ShareCopy;
use isocosm_core::table_map::Structure;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(super) const SECTION: &str = "isocosm-native:building";
const MOST_STRUCTURES: usize = 32;
const MOST_BLOCKS: usize = 80_000;
pub(super) const LARGEST_STRUCTURE: usize = 20_000;
const MOST_STROKES: usize = 200;
const MOST_NAMES: usize = 512;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Shelf {
    #[serde(default)]
    pub structures: BTreeMap<String, Structure>,
    #[serde(default)]
    pub names: BTreeMap<String, String>,
    #[serde(default)]
    pub strokes: Vec<Vec<Key>>,
}

impl Shelf {
    pub fn read(sections: &BTreeMap<String, Vec<u8>>) -> Result<Self, String> {
        match sections.get(SECTION) {
            None => Ok(Self::default()),
            Some(bytes) => serde_json::from_slice(bytes)
                .map_err(|_| "the saved structures could not be read".into()),
        }
    }

    pub fn write(&self, sections: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
        let bytes = serde_json::to_vec(self).map_err(|error| error.to_string())?;
        sections.insert(SECTION.into(), bytes);
        Ok(())
    }

    pub fn usable(&self, name: &str, access: OrdinaryAccess) -> Result<&Structure, String> {
        let gm = access.seat == Seat::Dm;
        self.structures
            .get(name)
            .filter(|held| gm || held.shared || held.by == access.participant.0)
            .ok_or_else(|| "that saved copy is gone".into())
    }

    pub fn visible(&self, access: OrdinaryAccess) -> impl Iterator<Item = &Structure> {
        self.structures
            .keys()
            .filter_map(move |name| self.usable(name, access).ok())
    }

    pub fn share(&mut self, access: OrdinaryAccess, input: &ShareCopy) -> Result<(), String> {
        if access.seat != Seat::Dm {
            return Err("only a GM may share a saved copy".into());
        }
        let held = self.structures.get_mut(&input.name).ok_or("that saved copy is gone")?;
        held.shared = input.shared;
        Ok(())
    }

    pub fn keep(&mut self, structure: Structure) -> Result<(), String> {
        let others = self.structures.values().filter(|held| held.name != structure.name);
        let held: usize = others.map(|held| held.blocks().len()).sum();
        let new = !self.structures.contains_key(&structure.name);
        if new && self.structures.len() >= MOST_STRUCTURES {
            return Err("there are already 32 saved copies; forget one first".into());
        }
        if held + structure.blocks().len() > MOST_BLOCKS {
            return Err("the saved copies are full; forget one first".into());
        }
        self.structures.insert(structure.name.clone(), structure);
        Ok(())
    }

    pub fn name(&mut self, site: Id, object: u64, name: String) {
        while self.names.len() >= MOST_NAMES {
            self.names.pop_first();
        }
        self.names.insert(format!("{site}:{object}"), name);
    }

    pub fn name_of(&self, site: Id, object: u64) -> String {
        self.names.get(&format!("{site}:{object}")).cloned().unwrap_or_default()
    }

    pub fn together(&mut self, entries: Vec<Key>) {
        if entries.len() > 1 {
            self.strokes.push(entries);
        }
        let over = self.strokes.len().saturating_sub(MOST_STROKES);
        self.strokes.drain(..over);
    }

    pub fn stroke_of(&self, entry: &Key) -> Vec<Key> {
        let held = self.strokes.iter().find(|stroke| stroke.contains(entry));
        held.cloned().unwrap_or_else(|| vec![entry.clone()])
    }
}
