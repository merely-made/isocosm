use super::{Campaign, CampaignSaved};
use cosmograph::{Execution, history::Saved};
use serde::{Deserialize, Deserializer, Serialize, de::Error};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeCursor {
    pub genesis: String,
    pub branch: String,
    pub entries: u64,
    pub tick: u64,
    pub state_hash: u64,
}

impl NativeCursor {
    fn of(saved: &Saved) -> Self {
        Self {
            genesis: saved.genesis_digest.clone(),
            branch: saved.branch.clone(),
            entries: saved.entries.len() as u64,
            tick: saved.tick,
            state_hash: saved.state_hash,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct NativeWorld(Vec<u8>);

impl<'de> Deserialize<'de> for NativeWorld {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bytes = Vec::<u8>::deserialize(deserializer)?;
        let world = Self(bytes);
        world.load(Execution::Grouped).map_err(D::Error::custom)?;
        Ok(world)
    }
}

impl NativeWorld {
    pub fn from_session(
        session: &cosmograph::Session, content: super::Content,
        origin: Option<super::GenerationOrigin>,
    ) -> Result<Self, String> {
        content.validate().map_err(|e| e.to_string())?;
        if let Some(value) = &origin { value.validate().map_err(|e| e.to_string())?; }
        serde_json::to_vec(&CampaignSaved { native: session.save(), content, origin })
            .map(Self).map_err(|e| e.to_string())
    }

    fn saved(&self) -> Result<CampaignSaved, String> {
        serde_json::from_slice(&self.0).map_err(|e| e.to_string())
    }

    pub fn load(&self, mode: Execution) -> Result<Campaign, String> {
        Campaign::load(self.saved()?, mode).map_err(|e| e.to_string())
    }

    pub fn cursor(&self) -> Result<NativeCursor, String> {
        Ok(NativeCursor::of(&self.saved()?.native))
    }

    pub fn name(&self) -> Result<String, String> {
        Ok(self.saved()?.content.name)
    }
}
