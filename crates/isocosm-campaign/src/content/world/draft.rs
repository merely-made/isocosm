use std::collections::{BTreeMap, BTreeSet};

use super::*;

use crate::{MapPoint, MapProposalError};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldEvent {
    Assert(Assertion),
    Storylet(StoryletProposal),
    FactionSheet {
        faction: String,
        sheet: BTreeMap<String, i64>,
    },
    FactionControlSet {
        faction: String,
        player: Option<String>,
    },
    PartyMoved {
        party: String,
        node: String,
    },
    PartyPaceSet {
        party: String,
        pace: i64,
    },
    NodeRevealed {
        party: String,
        node: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorldError {
    MissingId,
    ConflictingId(String),
    UnknownRouteEndpoint(String),
    MissingStartingMap(String),
    DuplicateMap(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftMap {
    pub scale: MapScale,
    pub map: LocalMapProposal,
    #[serde(default)]
    pub inhabitants: Vec<MapInhabitant>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapInhabitant {
    pub id: u32,
    pub name: String,
    pub sprite: String,
    pub at: MapPoint,
    pub system: String,
    pub stats: BTreeMap<String, i64>,
    #[serde(default)]
    pub owner: Option<String>,
}

impl DraftMap {
    pub fn validate(&self) -> Result<(), MapProposalError> {
        self.map.validate()?;
        self.validate_inhabitants()
    }

    fn validate_inhabitants(&self) -> Result<(), MapProposalError> {
        let mut ids = BTreeSet::new();
        let mut positions = BTreeSet::new();
        for inhabitant in &self.inhabitants {
            if inhabitant.id == 0 {
                return Err(MapProposalError::InvalidInhabitantId);
            }
            if !ids.insert(inhabitant.id) {
                return Err(MapProposalError::DuplicateInhabitantId(inhabitant.id));
            }
            if inhabitant.name.trim().is_empty() {
                return Err(MapProposalError::MissingInhabitantField("name"));
            }
            if inhabitant.sprite.trim().is_empty() {
                return Err(MapProposalError::MissingInhabitantField("sprite"));
            }
            if inhabitant.system.trim().is_empty() {
                return Err(MapProposalError::MissingInhabitantField("system"));
            }
            if inhabitant.at.col >= self.map.width || inhabitant.at.row >= self.map.height {
                return Err(MapProposalError::OutOfBounds(inhabitant.at));
            }
            if !positions.insert((inhabitant.at.col, inhabitant.at.row)) {
                return Err(MapProposalError::DuplicateInhabitantPosition(inhabitant.at));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignDraft {
    pub id: String,
    pub name: String,
    pub world: CampaignWorld,
    #[serde(default)]
    pub maps: Vec<DraftMap>,
    #[serde(default)]
    pub secrets: Vec<SecretFact>,
    #[serde(default)]
    pub rewards: Vec<ItemProposal>,
    pub starting_map: String,
    pub final_storylet: String,
}

impl CampaignDraft {
    pub fn validate(&self) -> Result<(), WorldError> {
        if self.id.trim().is_empty() {
            return Err(WorldError::MissingId);
        }
        if !self.maps.iter().any(|map| map.map.id == self.starting_map) {
            return Err(WorldError::MissingStartingMap(self.starting_map.clone()));
        }
        if !self.world.storylets.contains_key(&self.final_storylet) {
            return Err(WorldError::ConflictingId(self.final_storylet.clone()));
        }
        let mut rebuilt = CampaignWorld::default();
        for event in self.public_world_events() {
            rebuilt.apply(&event)?;
        }
        let mut map_ids = BTreeSet::new();
        for map in &self.maps {
            if !map_ids.insert(map.map.id.as_str()) {
                return Err(WorldError::DuplicateMap(map.map.id.clone()));
            }
            map.validate()
                .map_err(|_| WorldError::ConflictingId(map.map.id.clone()))?;
        }
        Ok(())
    }

    pub fn public_world_events(&self) -> Vec<WorldEvent> {
        let assertions = self.world.assertions().iter().cloned();
        assertions
            .map(WorldEvent::Assert)
            .chain(
                self.world
                    .storylets
                    .values()
                    .cloned()
                    .map(WorldEvent::Storylet),
            )
            .collect()
    }
}
