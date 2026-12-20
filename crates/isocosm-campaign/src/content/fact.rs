use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Visibility {
    Public,
    Gm,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealCondition {
    Manual,
    Identify,
    Attune,
    UseInPlace(String),
    SlayTagged(String),
    TrustThreshold(i64),
    SpeakName,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretFact {
    pub id: String,
    pub text: String,
    pub tags: Vec<String>,
    pub reveal: RevealCondition,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldFact {
    pub id: String,
    pub kind: String,
    pub text: String,
    pub tags: Vec<String>,
}

impl SecretFact {
    pub fn to_world_fact(&self) -> WorldFact {
        WorldFact {
            id: self.id.clone(),
            kind: "reveal".to_owned(),
            text: self.text.clone(),
            tags: self.tags.clone(),
        }
    }
}
