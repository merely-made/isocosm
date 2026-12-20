use cosmograph::{Session, Command, schema::{Id, Key, Tick}};
use cosmograph_overlay::{EventHandle, OrdinaryAccess, Seat};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod types;
pub use types::{DebitTerm, DepartureInput, JourneyInput, JourneyEnvelope, Witness,
    Departure, DepartureKind, Declaration, Approval, DepartureResult, Completion, Proposal};
use types::Record;
mod records;
mod admission;
pub use admission::{submit_journey, quote_departures, preview_departure};
mod reading;
pub use reading::{JourneyView, read_journeys};
mod transition;
pub use transition::{Change,validate_transition};

pub(super) fn validate_bindings(session: &Session, proposals: &BTreeMap<Key,Proposal>) -> Result<(),String> {
    records::validate(session,proposals)
}
