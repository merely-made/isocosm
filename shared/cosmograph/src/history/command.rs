use crate::schema::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    Act {
        actor: Id,
        target: Option<Id>,
        process: Key,
        cause: Option<Key>,
    },
    Inspect(Id),
    Release(Id),
    Collect,
    Learn {
        entity: Id,
        event: Key,
    },
    PlaceMatter {
        site: Id,
        account: Key,
        amount: u64,
    },
    Edit {
        site: Id,
        edit: isometer_space::Edit,
        #[serde(default, skip_serializing_if = "crate::schema::EditBy::is_dev")]
        by: crate::schema::EditBy,
        #[serde(default, skip_serializing_if = "crate::history::command::carver")]
        to: isometer_space::hunks::MatterTo,
    },
    Conjure {
        site: Id,
        edit: isometer_space::Edit,
        effect: Id,
        caster: Id,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lasts: Option<Tick>,
    },
    Effect {
        site: Id,
        effect: crate::hunks::WorldEffect,
        #[serde(default, skip_serializing_if = "crate::schema::EditBy::is_dev")]
        by: crate::schema::EditBy,
    },
    Strike {
        site: Id,
        grid: crate::hunks::SectionGrid,
        hits: Vec<crate::hunks::SectionHit>,
        #[serde(default, skip_serializing_if = "crate::schema::EditBy::is_dev")]
        by: crate::schema::EditBy,
    },
    AdmitHunks { site: Id, moved: Vec<crate::hunks::Moved> },
    SettleHunks { site: Id },
    Patch {
        entity: Id,
        patch: Option<isometer_space::places::PlaceId>,
    },
    Join,
    Take {
        participant: Id,
        critter: Id,
    },
    Nudge {
        participant: Id,
        critter: Id,
        aim: crate::directing::Aim,
        toward: crate::directing::Toward,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        act: Option<Key>,
    },
    ForceBirth { parent: Id },
    Kill { entity: Id },
    Express {
        entity: Id,
        part: PartId,
        tracts: Vec<(Key, Vec<crate::mosaic::CellId>)>,
    },
    Assert(crate::asserted::Assertion),
    Revise {
        lineage: Key,
        development: crate::rules::Development,
    },
    Policy {
        lineage: Key,
        policy: crate::directing::policy::LineagePolicy,
    },
    Speciate {
        founder: Id,
        name: Key,
    },
    Wound {
        entity: Id,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        part: Option<PartId>,
        cells: u32,
    },
    Arrive(crate::arrival::Arrival),
    Embody {
        entity: Id,
        body: isometer_core::BodyDocument,
    },
    Name { by: Id, of: Id, name: String },
    Know(crate::knowing::Knowing),
    Social(crate::social::Social),
    Window(crate::attention::Change),
    Develop { entity: Id, seed: u64 },
    AttachSite { place: crate::asserted::Place, attachment: crate::site_authoring::Attachment },
    Spread(crate::spread::Command),
    AdvanceGeometry { ticks: Tick, resolutions: Vec<crate::operations::Resolution> },
    Project(crate::projects::Change),
    AdvanceSpatial {
        ticks: Tick,
        terrain: Vec<crate::spatial::TerrainResolution>,
        steps: Vec<crate::spatial::Resolution>,
        arrivals: Vec<crate::spatial::ArrivalResolution>,
    },
    AdvanceBirthSpatial {
        ticks: Tick,
        terrain: Vec<crate::spatial::TerrainResolution>,
        steps: Vec<crate::spatial::Resolution>,
        arrivals: Vec<crate::spatial::ArrivalResolution>,
        births: Vec<crate::spatial::BirthResolution>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        handbacks: Vec<crate::spatial::Handback>,
    },
    ActOwned {
        participant: Id,
        actor: Id,
        target: Option<Id>,
        process: Key,
        cause: Option<Key>,
        selections: Vec<crate::projects::DebitSelection>,
    },
    Owned {
        command: Box<Command>,
        selections: Vec<crate::projects::DebitSelection>,
    },
    BirthSpatial {
        command: Box<Command>,
        births: Vec<crate::spatial::BirthResolution>,
    },
    Party(crate::party::Change),
    Goal(crate::goals::Change),
    Institution(crate::institutions::Change),
    ActGraft {
        participant: Id, actor: Id, target: Id, process: Key, cause: Option<Key>,
        carry: crate::graft::Carry, selections: Vec<crate::projects::DebitSelection>,
    },
    Custody(crate::custody::Change),
    Location { location: Location },
    TakeAlso {
        participant: Id,
        critter: Id,
    },
    Leave {
        participant: Id,
        critter: Id,
    },
    Regard {
        participant: Id,
        knows: Vec<Id>,
        regard: Vec<(Key, i64)>,
    },
    Hold { participant: Id, lineage: Key },
    Unhold { participant: Id, lineage: Key },
    Steer { participant: Id, lineage: Key, on: std::collections::BTreeSet<Key>, off: std::collections::BTreeSet<Key> },
    Turn { participant: Id, lineage: Key, shift: i32 },
    Table {
        site: Id,
        act: isometer_space::table::TableAct,
        by: crate::schema::EditBy,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seen: Option<isometer_space::table::Seen>,
    },
    Undo { entry: Key, by: crate::schema::EditBy },
    Rhythm(crate::directing::rhythm::Action),
    Form {
        lineage: Key,
        genome: crate::lineage::form::FormGenome,
    },
    Relocate { entity: Id, to: Id },
    /// Founding geometry, like a developer edit. Keep the deterministic
    /// brush recipe, not an editor undo receipt for every cell of each crown.
    PlantTreeV1 { site: Id, tree: crate::quickstart::PlantTreeV1 },
    Movement {
        lineage: Key,
        member: Option<Id>,
        rule: crate::directing::movement::MovementRule,
        record: Option<Key>,
    },
    DailyRunning(bool),
}

pub(crate) fn carver(to: &isometer_space::hunks::MatterTo) -> bool {
    *to == isometer_space::hunks::MatterTo::Carver
}
