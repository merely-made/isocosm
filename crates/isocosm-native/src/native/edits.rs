// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The table's hand on the volume (destructible volumes brief §12): a
//! seat's brushes, lifts and welds, arrangements, prefabs, removals, pours,
//! ignitions and undos, each checked against the edit rights of the
//! participant's grant and issued as a native command by its seat, so the
//! log says whose hand it was. A commit carries what its preview saw, and
//! the sim refuses it as stale when that changed.

use super::GameBindings;
use super::edit_rights::Hand;
use cosmograph::{
    Command, Session,
    hunks::{TableNeeds, WorldEffect},
    schema::{EditBy, HEAT, Id, Key, Meaning},
};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isometer_space::table::{Seen, TableAct};
use isometer_space::{Edit, Op, Shape};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const KIND: &str = "vtt:edit";

/// One table edit on a site, with what its preview saw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditInput {
    pub kind: String,
    pub version: u32,
    pub site: Id,
    pub edit: TableEdit,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<Seen>,
}

/// What the table's hand does (brief §12.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TableEdit {
    Act(TableAct),
    /// Undoes the logged table act or undo `entry`.
    Undo {
        entry: Key,
    },
    /// Pours `units` of a fluid at a cell (the cell grain's pour).
    Pour {
        material: Key,
        at: [i64; 3],
        units: u64,
    },
    /// Heats a shape to ignition for one tick.
    Ignite {
        shape: Shape,
    },
}

impl EditInput {
    pub fn new(site: Id, edit: TableEdit, seen: Option<Seen>) -> Self {
        Self {
            kind: KIND.into(),
            version: 1,
            site,
            edit,
            seen,
        }
    }
}

/// What `edit` on `site` needs a grant to cover.
///
/// # Errors
///
/// The act names what the site does not hold, or the undo names no table
/// entry.
pub fn needs(session: &Session, site: Id, edit: &TableEdit) -> Result<TableNeeds, String> {
    let sim = &session.sim;
    Ok(match edit {
        TableEdit::Act(act) => sim.table_needs(site, act)?,
        TableEdit::Undo { entry } => sim.undo_needs(&session.table_receipt(entry)?),
        TableEdit::Pour { material, at, .. } => TableNeeds {
            site,
            fill: true,
            materials: BTreeSet::from([material.clone()]),
            cells: BTreeSet::from([*at]),
            ..TableNeeds::default()
        },
        TableEdit::Ignite { shape } => {
            let brush = TableAct::Brush {
                edit: Edit {
                    op: Op::Carve,
                    shape: shape.clone(),
                },
                content: None,
                to: Default::default(),
            };
            sim.table_needs(site, &brush)?
        },
    })
}

/// The command a covered edit issues, by seat `participant`.
fn command(session: &Session, input: &EditInput, participant: Id) -> Result<Command, String> {
    let (site, by) = (input.site, EditBy::Seat(participant));
    Ok(match &input.edit {
        TableEdit::Act(act) => Command::Table {
            site,
            act: act.clone(),
            by,
            seen: input.seen.clone(),
        },
        TableEdit::Undo { entry } => Command::Undo {
            entry: entry.clone(),
            by,
        },
        TableEdit::Pour {
            material,
            at,
            units,
        } => Command::Effect {
            site,
            effect: WorldEffect::Pour {
                material: material.clone(),
                at: *at,
                units: *units,
            },
            by,
        },
        TableEdit::Ignite { shape } => {
            let world = &session.sim.genesis().world;
            let channel = world
                .fields
                .channels
                .iter()
                .find(
                    |c| matches!(&c.meaning, Meaning::Condition { condition } if condition == HEAT),
                )
                .ok_or("this world declares no heat to ignite")?;
            Command::Effect {
                site,
                effect: WorldEffect::Emit {
                    channel: channel.key.clone(),
                    shape: shape.clone(),
                    rate: cosmograph::cells::IGNITES,
                    expires: Some(session.sim.state().tick + 1),
                },
                by,
            }
        },
    })
}

/// Admits a seat's table edit: refused unless a right on its grant covers
/// it (the GM grant covers all; a player's grant its granted rights, and
/// out of `initiative` the world's player hand over what it owns), then
/// issued by the seat, and the hunks it set moving settled. The game
/// bindings are unchanged; the outcome is the sim's (a table act's
/// receipt).
///
/// # Errors
///
/// A creative observer, another kind or version, no covering right, or the
/// sim's refusal (stale among them); the session is unchanged then.
pub fn submit_edit(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    input: &EditInput,
    initiative: bool,
) -> Result<(String, Vec<u8>), String> {
    super::movement::current_access(session, access)?;
    super::seats::require_held(&game, access)?;
    if input.kind != KIND || input.version != 1 {
        return Err("edit input has another kind or version".into());
    }
    let bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    let participant = access.participant.0;
    let needs = needs(session, input.site, &input.edit)?;
    let hand = Hand::of(
        session,
        &bindings,
        participant,
        access.seat == Seat::Dm,
        initiative,
    );
    hand.covers(session, &bindings, participant, &needs)?;
    let command = command(session, input, participant)?;
    let mut candidate = session.clone();
    let outcome = candidate.command(command)?;
    super::hunks::settle(&mut candidate)?;
    *session = candidate;
    Ok((outcome, game))
}
