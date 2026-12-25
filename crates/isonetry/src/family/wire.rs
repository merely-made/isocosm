use std::collections::{BTreeMap, BTreeSet, HashMap};

use base64::{Engine, engine::general_purpose::STANDARD};
use cosmograph::history::{Entry, Saved};
use cosmograph_host::save::WorldSave;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{AcceptedRecord, Checkpoint, Digest, SessionId};

const BLOCK: usize = 64;
const SMALLEST_COMPARED_SECTION: usize = 4096;
const BYTES_PER_PIECE: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packed(pub Vec<u8>);

impl Serialize for Packed {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&STANDARD.encode(&self.0))
    }
}

impl<'de> Deserialize<'de> for Packed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Stored {
            Text(String),
            Listed(Vec<u8>),
        }
        match Stored::deserialize(deserializer)? {
            Stored::Text(text) => STANDARD
                .decode(text)
                .map(Packed)
                .map_err(serde::de::Error::custom),
            Stored::Listed(bytes) => Ok(Packed(bytes)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Piece {
    Keep(usize, usize),
    Add(Packed),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionChange(pub Vec<Piece>);

impl SectionChange {
    fn between(old: &[u8], new: &[u8]) -> Self {
        let mut index = HashMap::new();
        for (number, block) in old.chunks_exact(BLOCK).enumerate() {
            index.entry(block).or_insert(number * BLOCK);
        }
        let mut pieces = Vec::new();
        let (mut at, mut unwritten, mut expected) = (0, 0, 0);
        while at + BLOCK <= new.len() {
            let window = &new[at..at + BLOCK];
            let along = expected + (at - unwritten);
            let found = if old.get(along..along + BLOCK) == Some(window) {
                Some(along)
            } else {
                index.get(window).copied()
            };
            let Some(mut from) = found else {
                at += 1;
                continue;
            };
            let mut start = at;
            while start > unwritten && from > 0 && old[from - 1] == new[start - 1] {
                from -= 1;
                start -= 1;
            }
            let mut length = at - start + BLOCK;
            while from + length < old.len()
                && start + length < new.len()
                && old[from + length] == new[start + length]
            {
                length += 1;
            }
            if start > unwritten {
                pieces.push(Piece::Add(Packed(new[unwritten..start].to_vec())));
            }
            pieces.push(Piece::Keep(from, length));
            at = start + length;
            unwritten = at;
            expected = from + length;
        }
        if unwritten < new.len() {
            pieces.push(Piece::Add(Packed(new[unwritten..].to_vec())));
        }
        Self(pieces)
    }

    fn weight(&self) -> usize {
        self.0
            .iter()
            .map(|piece| match piece {
                Piece::Keep(..) => BYTES_PER_PIECE,
                Piece::Add(bytes) => BYTES_PER_PIECE + bytes.0.len() * 4 / 3,
            })
            .sum()
    }

    fn applied(&self, old: &[u8], most: usize) -> Result<Vec<u8>, String> {
        let outside = || "accepted record change does not fit its section".to_owned();
        let mut new = Vec::new();
        for piece in &self.0 {
            let bytes = match piece {
                Piece::Keep(from, length) => from
                    .checked_add(*length)
                    .and_then(|end| old.get(*from..end))
                    .ok_or_else(outside)?,
                Piece::Add(bytes) => &bytes.0,
            };
            if bytes.len() > most - new.len() {
                return Err(outside());
            }
            new.extend_from_slice(bytes);
        }
        Ok(new)
    }
}

pub(super) type SectionUpdates = BTreeMap<String, Option<Vec<u8>>>;
pub(super) type SectionChanges = BTreeMap<String, SectionChange>;

pub(super) fn section_diff(
    before: &BTreeMap<String, Vec<u8>>,
    after: &BTreeMap<String, Vec<u8>>,
) -> (SectionUpdates, SectionChanges) {
    let keys: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    let mut updates = SectionUpdates::new();
    let mut changes = SectionChanges::new();
    for key in keys {
        match (before.get(key), after.get(key)) {
            (old, Some(new)) if old != Some(new) => {
                let change = old
                    .filter(|_| new.len() >= SMALLEST_COMPARED_SECTION)
                    .map(|old| SectionChange::between(old, new))
                    .filter(|change| change.weight() < new.len() / 2);
                match change {
                    Some(change) => {
                        changes.insert(key.clone(), change);
                    },
                    None => {
                        updates.insert(key.clone(), Some(new.clone()));
                    },
                }
            },
            (Some(_), None) => {
                updates.insert(key.clone(), None);
            },
            _ => {},
        }
    }
    (updates, changes)
}

pub(super) fn resolved_updates(
    record: &AcceptedRecord,
    before: &BTreeMap<String, Vec<u8>>,
    most: usize,
) -> Result<SectionUpdates, String> {
    let mut updates = record.section_updates.clone();
    for (key, change) in &record.section_changes {
        let old = before
            .get(key)
            .ok_or("accepted record changes a section that is absent")?;
        let new = change.applied(old, most)?;
        if updates.insert(key.clone(), Some(new)).is_some() {
            return Err("accepted record names a section twice".into());
        }
    }
    Ok(updates)
}

pub(super) mod packed_updates {
    use super::*;

    pub fn serialize<S: Serializer>(
        updates: &SectionUpdates,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_map(
            updates
                .iter()
                .map(|(key, bytes)| (key, bytes.clone().map(Packed))),
        )
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<SectionUpdates, D::Error> {
        let updates = BTreeMap::<String, Option<Packed>>::deserialize(deserializer)?;
        Ok(updates
            .into_iter()
            .map(|(key, bytes)| (key, bytes.map(|packed| packed.0)))
            .collect())
    }
}

pub(super) mod packed_world {
    use super::*;

    #[derive(Serialize)]
    struct Written<'a> {
        format: u32,
        native: &'a Saved,
        sections: BTreeMap<&'a String, Packed>,
    }

    #[derive(Deserialize)]
    struct Read {
        format: u32,
        native: Saved,
        sections: BTreeMap<String, Packed>,
    }

    pub fn serialize<S: Serializer>(world: &WorldSave, serializer: S) -> Result<S::Ok, S::Error> {
        Written {
            format: world.format,
            native: &world.native,
            sections: world
                .sections
                .iter()
                .map(|(key, bytes)| (key, Packed(bytes.clone())))
                .collect(),
        }
        .serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<WorldSave, D::Error> {
        let read = Read::deserialize(deserializer)?;
        Ok(WorldSave {
            format: read.format,
            native: read.native,
            sections: read
                .sections
                .into_iter()
                .map(|(key, packed)| (key, packed.0))
                .collect(),
        })
    }
}

#[derive(Serialize)]
struct SignedRecord<'a> {
    format: u16,
    session: SessionId,
    sequence: u64,
    parent_digest: &'a Digest,
    native_cut: usize,
    final_tick: u64,
    native_hash: u64,
    section_updates: &'a SectionUpdates,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    section_changes: &'a SectionChanges,
    section_digest: &'a Digest,
    revision: u64,
    native_suffix: &'a [Entry],
    digest: &'a str,
}

pub(super) fn record_digest(record: &AcceptedRecord) -> Digest {
    cosmograph::digest(&SignedRecord {
        format: record.format,
        session: record.session,
        sequence: record.sequence,
        parent_digest: &record.parent_digest,
        native_cut: record.native_cut,
        final_tick: record.final_tick,
        native_hash: record.native_hash,
        section_updates: &record.section_updates,
        section_changes: &record.section_changes,
        section_digest: &record.section_digest,
        revision: record.revision,
        native_suffix: &record.native_suffix,
        digest: "",
    })
}

#[derive(Serialize)]
struct SignedCheckpoint<'a> {
    format: u16,
    session: SessionId,
    sequence: u64,
    parent_digest: &'a Digest,
    native_cut: usize,
    native_hash: u64,
    final_tick: u64,
    section_digest: &'a Digest,
    revision: u64,
    world: &'a WorldSave,
    digest: &'a str,
}

pub(super) fn checkpoint_digest(checkpoint: &Checkpoint) -> Digest {
    cosmograph::digest(&SignedCheckpoint {
        format: checkpoint.format,
        session: checkpoint.session,
        sequence: checkpoint.sequence,
        parent_digest: &checkpoint.parent_digest,
        native_cut: checkpoint.native_cut,
        native_hash: checkpoint.native_hash,
        final_tick: checkpoint.final_tick,
        section_digest: &checkpoint.section_digest,
        revision: checkpoint.revision,
        world: &checkpoint.world,
        digest: "",
    })
}
