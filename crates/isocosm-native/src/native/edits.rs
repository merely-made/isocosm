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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TableEdit {
    Act(TableAct),
    Undo {
        entry: Key,
    },
    Pour {
        material: Key,
        at: [i64; 3],
        units: u64,
    },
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

pub fn needs(session: &Session, site: Id, edit: &TableEdit) -> Result<TableNeeds, String> {
    let sim = &session.sim;
    Ok(match edit {
        TableEdit::Act(act) => sim.table_needs(site, act)?,
        TableEdit::Undo { entry } => sim.undo_needs(&session.table_receipt(entry)?),
        TableEdit::Pour { material, at, .. } => {
            super::map_people::in_region(session, *at)?;
            TableNeeds {
                site,
                fill: true,
                materials: BTreeSet::from([material.clone()]),
                cells: BTreeSet::from([*at]),
                ..TableNeeds::default()
            }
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
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    let standing = bindings.current_positions(session);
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
    let kept = super::map_people::keep_standing(&mut candidate, &mut bindings, standing);
    let game = if kept { bindings.encode()? } else { game };
    *session = candidate;
    Ok((outcome, game))
}
