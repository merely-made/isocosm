use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{CampaignDraft, LocalMapProposal, StoryletProposal, WorldFact};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenValue {
    Text { value: String },
    Object { fields: BTreeMap<String, GenValue> },
    List { values: Vec<GenValue> },
    Item { item: ItemProposal },
    Npc { npc: NpcProposal },
    MapPatch { patch: MapPatchProposal },
    WorldFact { fact: WorldFact },
    Storylet { storylet: StoryletProposal },
    LocalMap { map: LocalMapProposal },
    Campaign { campaign: CampaignDraft },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "GenValue", tag = "type", rename_all = "snake_case")]
enum GenValueJson {
    Text { value: String },
    Object { fields: BTreeMap<String, GenValue> },
    List { values: Vec<GenValue> },
    Item { item: ItemProposal },
    Npc { npc: NpcProposal },
    MapPatch { patch: MapPatchProposal },
    WorldFact { fact: WorldFact },
    Storylet { storylet: StoryletProposal },
    LocalMap { map: LocalMapProposal },
    Campaign { campaign: CampaignDraft },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "GenValue")]
enum GenValueWire {
    Text { value: String },
    Object { fields: BTreeMap<String, GenValue> },
    List { values: Vec<GenValue> },
    Item { item: ItemProposal },
    Npc { npc: NpcProposal },
    MapPatch { patch: MapPatchProposal },
    WorldFact { fact: WorldFact },
    Storylet { storylet: StoryletProposal },
    LocalMap { map: LocalMapProposal },
    Campaign { campaign: CampaignDraft },
}

impl Serialize for GenValue {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if serializer.is_human_readable() {
            GenValueJson::serialize(self, serializer)
        } else {
            GenValueWire::serialize(self, serializer)
        }
    }
}

impl<'de> Deserialize<'de> for GenValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        if deserializer.is_human_readable() {
            GenValueJson::deserialize(deserializer)
        } else {
            GenValueWire::deserialize(deserializer)
        }
    }
}

impl GenValue {
    pub fn validate_depth(&self, max_depth: usize) -> Result<(), GenValueError> {
        self.validate_at_depth(0, max_depth)
    }

    fn validate_at_depth(&self, depth: usize, max_depth: usize) -> Result<(), GenValueError> {
        if depth > max_depth {
            return Err(GenValueError::TooDeep { max_depth });
        }
        match self {
            Self::Object { fields } => fields
                .values()
                .try_for_each(|value| value.validate_at_depth(depth + 1, max_depth)),
            Self::List { values } => values
                .iter()
                .try_for_each(|value| value.validate_at_depth(depth + 1, max_depth)),
            Self::Text { .. }
            | Self::Item { .. }
            | Self::Npc { .. }
            | Self::MapPatch { .. }
            | Self::WorldFact { .. }
            | Self::Storylet { .. }
            | Self::LocalMap { .. }
            | Self::Campaign { .. } => Ok(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenValueError {
    TooDeep { max_depth: usize },
}

impl std::fmt::Display for GenValueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooDeep { max_depth } => {
                write!(f, "generated value exceeds maximum depth of {max_depth}")
            }
        }
    }
}

impl std::error::Error for GenValueError {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemProposal {
    pub template: String,
    pub name: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NpcProposal {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapPatchProposal {
    pub target: String,
    #[serde(default)]
    pub operations: Vec<GenValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratorRequest {
    pub generator: String,
    pub args: GenValue,
    #[serde(default)]
    pub locks: BTreeMap<String, GenValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratorFixture {
    pub name: String,
    pub seed: u64,
    pub request: GeneratorRequest,
    pub expected: GenValue,
    #[serde(default)]
    pub expected_draws: Vec<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerationRecord {
    pub id: String,
    pub request: GeneratorRequest,
    pub entropy: u64,
    pub proposal: GenValue,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenerationRecordError {
    MissingId,
    MissingGenerator,
    InvalidValue(GenValueError),
}

impl GenerationRecord {
    pub fn validate(&self, max_depth: usize) -> Result<(), GenerationRecordError> {
        if self.id.trim().is_empty() {
            return Err(GenerationRecordError::MissingId);
        }
        if self.request.generator.trim().is_empty() {
            return Err(GenerationRecordError::MissingGenerator);
        }
        self.request
            .args
            .validate_depth(max_depth)
            .map_err(GenerationRecordError::InvalidValue)?;
        self.request
            .locks
            .values()
            .try_for_each(|value| value.validate_depth(max_depth))
            .map_err(GenerationRecordError::InvalidValue)?;
        self.proposal
            .validate_depth(max_depth)
            .map_err(GenerationRecordError::InvalidValue)
    }
}

impl std::fmt::Display for GenerationRecordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingId => write!(f, "generation record id is required"),
            Self::MissingGenerator => write!(f, "generation record generator is required"),
            Self::InvalidValue(error) => write!(f, "generation record has invalid value: {error}"),
        }
    }
}

impl std::error::Error for GenerationRecordError {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CastRoleRequest {
    pub role: String,
    #[serde(default)]
    pub constraints: BTreeMap<String, GenValue>,
    #[serde(default)]
    pub locks: BTreeMap<String, GenValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntropyTape {
    pub seed: u64,
    state: u64,
    #[serde(default)]
    pub draws: Vec<u64>,
}

impl EntropyTape {
    pub fn from_seed(seed: u64) -> Self {
        Self {
            seed,
            state: seed,
            draws: Vec::new(),
        }
    }

    pub fn draw(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^= value >> 31;
        self.draws.push(value);
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entropy_tape_is_repeatable_and_records_draws() {
        let mut first = EntropyTape::from_seed(42);
        let mut second = EntropyTape::from_seed(42);
        assert_eq!(first.draw(), second.draw());
        assert_eq!(first.draw(), second.draw());
        assert_eq!(first.draws, second.draws);
    }

    #[test]
    fn locks_round_trip_as_visible_generator_inputs() {
        let request = GeneratorRequest {
            generator: "castle".to_owned(),
            args: GenValue::Text {
                value: "coast".to_owned(),
            },
            locks: BTreeMap::from([(
                "culture".to_owned(),
                GenValue::Text {
                    value: "river-clans".to_owned(),
                },
            )]),
        };
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"type\":\"text\""));
        assert!(json.contains("river-clans"));
        assert_eq!(
            serde_json::from_str::<GeneratorRequest>(&json).unwrap(),
            request
        );
    }

    #[test]
    fn generator_values_round_trip_over_the_binary_carrier() {
        let value = GenValue::Object {
            fields: BTreeMap::from([
                (
                    "text".into(),
                    GenValue::Text {
                        value: "river".into(),
                    },
                ),
                (
                    "list".into(),
                    GenValue::List {
                        values: vec![GenValue::Text {
                            value: "stone".into(),
                        }],
                    },
                ),
                (
                    "item".into(),
                    GenValue::Item {
                        item: ItemProposal {
                            template: "river-key".into(),
                            name: "River Key".into(),
                            tags: vec![],
                        },
                    },
                ),
                (
                    "npc".into(),
                    GenValue::Npc {
                        npc: NpcProposal {
                            key: "warden".into(),
                            name: "Mara".into(),
                            tags: vec![],
                        },
                    },
                ),
                (
                    "patch".into(),
                    GenValue::MapPatch {
                        patch: MapPatchProposal {
                            target: "shore".into(),
                            operations: vec![GenValue::Text {
                                value: "raise".into(),
                            }],
                        },
                    },
                ),
                (
                    "fact".into(),
                    GenValue::WorldFact {
                        fact: WorldFact {
                            id: "oath".into(),
                            kind: "reveal".into(),
                            text: "The oath is known.".into(),
                            tags: vec![],
                        },
                    },
                ),
                (
                    "storylet".into(),
                    GenValue::Storylet {
                        storylet: StoryletProposal {
                            key: "oath".into(),
                            entry: "The oath speaks.".into(),
                            tags: vec![],
                            requirements: Default::default(),
                            roles: vec![],
                            effects: vec![],
                        },
                    },
                ),
                (
                    "map".into(),
                    GenValue::LocalMap {
                        map: LocalMapProposal {
                            id: "shore".into(),
                            name: "Shore".into(),
                            width: 2,
                            height: 2,
                            default_ground: "sand".into(),
                            cells: vec![],
                            spawn_zones: vec![],
                            transitions: vec![],
                            encounter_anchors: vec![],
                        },
                    },
                ),
                (
                    "campaign".into(),
                    GenValue::Campaign {
                        campaign: CampaignDraft {
                            id: "river-oath".into(),
                            name: "River Oath".into(),
                            world: Default::default(),
                            maps: vec![],
                            secrets: vec![],
                            rewards: vec![],
                            starting_map: "shore".into(),
                            final_storylet: "oath".into(),
                        },
                    },
                ),
            ]),
        };
        let bytes = postcard::to_allocvec(&value).expect("encode generator value");
        assert_eq!(
            postcard::from_bytes::<GenValue>(&bytes).expect("decode generator value"),
            value
        );
    }

    #[test]
    fn depth_validation_rejects_nested_collections_over_limit() {
        let value = GenValue::List {
            values: vec![GenValue::List {
                values: vec![GenValue::Text {
                    value: "too deep".to_owned(),
                }],
            }],
        };
        assert!(matches!(
            value.validate_depth(1),
            Err(GenValueError::TooDeep { max_depth: 1 })
        ));
    }

    #[test]
    fn generation_record_requires_a_public_identity_and_bounded_values() {
        let record = GenerationRecord {
            id: "generated.river-blade.1".to_owned(),
            request: GeneratorRequest {
                generator: "demo:forge-item".to_owned(),
                args: GenValue::Text {
                    value: "river".to_owned(),
                },
                locks: BTreeMap::new(),
            },
            entropy: 7,
            proposal: GenValue::Item {
                item: ItemProposal {
                    template: "demo:river-blade".to_owned(),
                    name: "River Blade".to_owned(),
                    tags: Vec::new(),
                },
            },
        };
        assert!(record.validate(4).is_ok());

        let mut missing_id = record.clone();
        missing_id.id.clear();
        assert_eq!(
            missing_id.validate(4),
            Err(GenerationRecordError::MissingId)
        );
    }
}
