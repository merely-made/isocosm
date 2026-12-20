mod fixture;
mod marshal;
mod proposal;
mod request;
mod runner;

pub use fixture::Fixture;
pub use proposal::{Allocation, Expression, Proposal, lower};
pub use request::{Ambient, Definition, PartView, Request, TractView, Trigger};
pub use runner::Runner;

use cosmograph::schema::PartId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    pub fuel: i32,
    pub max_output_bytes: usize,
    pub max_depth: usize,
    pub max_entries: usize,
    pub max_heap_bytes: usize,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            fuel: 8_192,
            max_output_bytes: 4_096,
            max_depth: 8,
            max_entries: 64,
            max_heap_bytes: 16 * 1024 * 1024,
        }
    }
}

pub const DRAWS: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Entropy {
    pub seed: u64,
    pub draws: Vec<u64>,
}

impl Entropy {
    pub fn from_seed(seed: u64) -> Self {
        let mut rng = cosmograph::rng::Rng::from_seed(seed);
        Self {
            seed,
            draws: (0..DRAWS).map(|_| rng.next_u64()).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    NoEntrypoint,
    Fuel { limit: i32 },
    Heap { limit: usize },
    Output { bytes: usize, limit: usize },
    Depth { limit: usize },
    Collection { entries: usize, limit: usize },
    Malformed { why: String },
    Script { why: String },
    UnknownProcess { id: String },
    UnknownPart { part: PartId },
    TooMuchTissue {
        part: PartId,
        asked: u32,
        living: u32,
    },
    Validator(String),
}

impl Refused {
    pub fn words(&self) -> String {
        match self {
            Refused::NoEntrypoint => "the script declares no express(request, entropy)".to_owned(),
            Refused::Fuel { limit } => format!("the script did not finish within {limit} fuel"),
            Refused::Heap { limit } => {
                format!("the script used more than {limit} bytes of memory")
            },
            Refused::Output { bytes, limit } => {
                format!("the proposal is {bytes} bytes and the host reads {limit}")
            },
            Refused::Depth { limit } => format!("the proposal nests deeper than {limit}"),
            Refused::Collection { entries, limit } => {
                format!("the proposal lists {entries} entries and the host reads {limit}")
            },
            Refused::Malformed { why } => format!("the proposal is not the declared shape: {why}"),
            Refused::Script { why } => format!("the script failed: {why}"),
            Refused::UnknownProcess { id } => {
                format!("this world's ruleset does not hold {id}")
            },
            Refused::UnknownPart { part } => format!("this body has no part {}", part.0),
            Refused::TooMuchTissue {
                part,
                asked,
                living,
            } => format!(
                "part {} has {living} living cells and the proposal asks for {asked}",
                part.0
            ),
            Refused::Validator(why) => format!("the validator refused it: {why}"),
        }
    }
}
