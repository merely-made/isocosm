use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use cosmograph::asserted::{
    Asserted, Assertion, Character, Faction, HistoryLine, Law, Place, Refused, Route,
};
use crate::{Overmap, OvermapEdge, OvermapNode};

use crate::{ItemProposal, LocalMapProposal, MapScale, SecretFact, WorldFact};

mod draft;
mod ops;
mod types;

#[cfg(test)]
mod tests;

pub use draft::*;
pub use types::*;
