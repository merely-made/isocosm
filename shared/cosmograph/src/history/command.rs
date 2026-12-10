// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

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
    /// The dev source places matter at a site (rulings 271, 344 and 358).
    PlaceMatter {
        site: Id,
        account: Key,
        amount: u64,
    },
    /// An edit to a site's volume (rulings 412, 696 and 739): by a member,
    /// through its ledger, by a seat or an effect, or by the dev source;
    /// a carve names where its matter goes (destructible volumes brief §7.2).
    Edit {
        site: Id,
        edit: isometer_space::Edit,
        #[serde(default, skip_serializing_if = "crate::schema::EditBy::is_dev")]
        by: crate::schema::EditBy,
        #[serde(default, skip_serializing_if = "crate::history::command::carver")]
        to: isometer_space::hunks::MatterTo,
    },
    /// An effect conjures a fill or a stamp from the source account it
    /// names, cast by a member standing in the site; with `lasts` it expires
    /// that many ticks on (destructible volumes brief §11.4).
    Conjure {
        site: Id,
        edit: isometer_space::Edit,
        effect: Id,
        caster: Id,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lasts: Option<Tick>,
    },
    /// A world effect an edition procedure emitted, admitted through the
    /// edit path (destructible volumes brief §11.2).
    Effect {
        site: Id,
        effect: crate::hunks::WorldEffect,
        #[serde(default, skip_serializing_if = "crate::schema::EditBy::is_dev")]
        by: crate::schema::EditBy,
    },
    /// Sections struck on a site's grid, read by the edition (brief §11.3).
    Strike {
        site: Id,
        grid: crate::hunks::SectionGrid,
        hits: Vec<crate::hunks::SectionHit>,
        #[serde(default, skip_serializing_if = "crate::schema::EditBy::is_dev")]
        by: crate::schema::EditBy,
    },
    /// A host hands back a step's moved hunks of a site, quantized, for
    /// admission (destructible volumes brief §9).
    AdmitHunks { site: Id, moved: Vec<crate::hunks::Moved> },
    /// A site leaves view: its moving hunks take the integer settle.
    SettleHunks { site: Id },
    /// A game places a member in a patch or room of its site, or takes it
    /// out (rulings 422 and 740).
    Patch {
        entity: Id,
        patch: Option<isometer_space::places::PlaceId>,
    },
    /// A participant joins, a placeless entity (ruling 688).
    Join,
    /// A participant takes up a critter, its bond seeded by the world's
    /// setting (178): a deliberative one to direct, a sophont to drive
    /// (671, 779).
    Take {
        participant: Id,
        critter: Id,
    },
    /// A participant nudges its critter to attend or act (686, 690).
    Nudge {
        participant: Id,
        critter: Id,
        aim: crate::directing::Aim,
        toward: crate::directing::Toward,
        /// The act it names, a process key (784).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        act: Option<Key>,
    },
    /// The dev source forces a birth to `parent` (ruling 782).
    ForceBirth { parent: Id },
    /// A dev kills `entity` (ruling 782).
    Kill { entity: Id },
    /// Places a part's cells exactly, as an authored script proposed for a
    /// committed review offer (ruling 787).
    Express {
        entity: Id,
        part: PartId,
        tracts: Vec<(Key, Vec<crate::mosaic::CellId>)>,
    },
    /// Authored content asserted into the world (ruling 757).
    Assert(crate::asserted::Assertion),
    /// A lineage commits a variant of its development (ruling 752).
    Revise {
        lineage: Key,
        development: crate::rules::Development,
    },
    /// A lineage commits a policy (case 1051; mesocosm-overlay M3.5).
    Policy {
        lineage: Key,
        policy: crate::directing::policy::LineagePolicy,
    },
    /// A founder leaves its line for a new one, named (legacy speciation).
    Speciate {
        founder: Id,
        name: Key,
    },
    /// A wound to a body, a part named or drawn by its cells (704 to 719):
    /// how a game hands back a blow it resolved (669).
    Wound {
        entity: Id,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        part: Option<PartId>,
        cells: u32,
    },
    /// An outsider arrives (235, 238).
    Arrive(crate::arrival::Arrival),
    /// A body's geometry admitted (674).
    Embody {
        entity: Id,
        body: isometer_core::BodyDocument,
    },
    /// `by` names `of` (36, 168, 200).
    Name { by: Id, of: Id, name: String },
    /// A record of knowing (771).
    Know(crate::knowing::Knowing),
    /// A deed, an ask or a step in an agreement's life (60, 63, 67).
    Social(crate::social::Social),
    /// One window contribution, admitted and replayed natively (815).
    Window(crate::attention::Change),
    /// Develop an unbodied arrival from its native recipe, conserving stocks.
    Develop { entity: Id, seed: u64 },
    /// Explicit authored geometry or an existing native site (89, 769).
    AttachSite { place: crate::asserted::Place, attachment: crate::site_authoring::Attachment },
    /// Native territory/surface identity and host/place strain selection.
    Spread(crate::spread::Command),
    /// Exact game geometry inputs, consumed only by the native chosen actions.
    AdvanceGeometry { ticks: Tick, resolutions: Vec<crate::operations::Resolution> },
    Project(crate::projects::Change),
    /// Exact step and destination inputs consumed at native act/arrival boundaries.
    AdvanceSpatial {
        ticks: Tick,
        terrain: Vec<crate::spatial::TerrainResolution>,
        steps: Vec<crate::spatial::Resolution>,
        arrivals: Vec<crate::spatial::ArrivalResolution>,
    },
    /// Explicit biological newborn geometry; legacy spatial grammar stays exact.
    AdvanceBirthSpatial {
        ticks: Tick,
        terrain: Vec<crate::spatial::TerrainResolution>,
        steps: Vec<crate::spatial::Resolution>,
        arrivals: Vec<crate::spatial::ArrivalResolution>,
        births: Vec<crate::spatial::BirthResolution>,
        /// A round's foreground handbacks for the minute (case 1080);
        /// absent before rounds, which serialize and hash as before.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        handbacks: Vec<crate::spatial::Handback>,
    },
    /// A controlled process with exact quantities selected from owned lots.
    ActOwned {
        participant: Id,
        actor: Id,
        target: Option<Id>,
        process: Key,
        cause: Option<Key>,
        selections: Vec<crate::projects::DebitSelection>,
    },
    /// Exact owned debits for a supported direct native operation.
    Owned {
        command: Box<Command>,
        selections: Vec<crate::projects::DebitSelection>,
    },
    /// Authored geometry for an exact dev biological birth, preserving its command.
    BirthSpatial {
        command: Box<Command>,
        births: Vec<crate::spatial::BirthResolution>,
    },
    Party(crate::party::Change),
    /// Explicit genuine-act consequential goals; arcs remain derived.
    Goal(crate::goals::Change),
    Institution(crate::institutions::Change),
    ActGraft {
        participant: Id, actor: Id, target: Id, process: Key, cause: Option<Key>,
        carry: crate::graft::Carry, selections: Vec<crate::projects::DebitSelection>,
    },
    Custody(crate::custody::Change),
    /// An explicit authored grouping; learning its identity is a separate act876.
    Location { location: Location },
    /// A participant takes up a critter beside those it plays (1065).
    /// Appended so older saves replay alike; `Take` still switches.
    TakeAlso {
        participant: Id,
        critter: Id,
    },
    /// A participant puts down one body it plays, keeping its bond (1065).
    Leave {
        participant: Id,
        critter: Id,
    },
    /// A participant comes to know lineages by an entity of each, and the
    /// lineages' new regard for them (cases 1210, 1214).
    Regard {
        participant: Id,
        knows: Vec<Id>,
        regard: Vec<(Key, i64)>,
    },
    /// A participant holds a surface or world-class lineage, a handle for
    /// one that has no critter body (cases 1216, 1217, 1221).
    Hold { participant: Id, lineage: Key },
    /// A participant lets go of a lineage it holds (`Release` names a
    /// released entity already, so this is not called that).
    Unhold { participant: Id, lineage: Key },
    /// A holder's stance on a surface: gene switches the population carries
    /// out, as `Spread(Switch)` makes them (cases 1223, 1226).
    Steer { participant: Id, lineage: Key, on: std::collections::BTreeSet<Key>, off: std::collections::BTreeSet<Key> },
    /// A holder of a world-class lineage shifts the world's temperature by
    /// `shift` degrees, within the climate's bound (cases 1216, 1217).
    Turn { participant: Id, lineage: Key, shift: i32 },
    /// A table hand's act on a site's volume (destructible volumes brief
    /// §12.3), admitted against what its preview saw. Its outcome is the
    /// act's receipt, whose inverse `Undo` writes.
    Table {
        site: Id,
        act: isometer_space::table::TableAct,
        by: crate::schema::EditBy,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        seen: Option<isometer_space::table::Seen>,
    },
    /// Undoes the act logged as entry `entry`, a `Table` or an `Undo`, by
    /// appending its inverse: the log is never rewritten. Its outcome is
    /// the undo's own receipt.
    Undo { entry: Key, by: crate::schema::EditBy },
    /// A lineage commits a form genome (creature lineages brief §5.3;
    /// hunks D8): the only way one changes.
    Form {
        lineage: Key,
        genome: crate::lineage::form::FormGenome,
    },
}

/// Whether a carve's matter goes to the carver, which saves leave unsaid.
pub(crate) fn carver(to: &isometer_space::hunks::MatterTo) -> bool {
    *to == isometer_space::hunks::MatterTo::Carver
}
