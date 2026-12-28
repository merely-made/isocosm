use cosmograph::directing::interim::{Happening, Interim, Turn};
use cosmograph::schema::Id;
use cosmograph::Session;
use serde::{Serialize, Deserialize};
use cosmograph_overlay::Intent;
use cosmograph_overlay::mesocosm::{CheckpointAnswerKind, MesocosmIntent};

use crate::runtime::Envelope;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Birth {
    pub parent: Id,
    pub child: Id,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loss {
    pub critter: Id,
    pub next: Option<Id>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Boundary {
    pub tick: u64,
    pub lineage: String,
    pub turns: Vec<Turn>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Occasion {
    Birth(Birth),
    Loss(Loss),
    Epoch(Boundary),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub tick: u64,
    pub occasion: Occasion,
    pub heirs: Vec<Id>,
}

impl Checkpoint {
    pub fn heir(&self) -> Option<Id> {
        self.heirs.first().copied()
    }

    pub fn answers(&self, envelope: &Envelope) -> bool {
        let Intent::Game(MesocosmIntent::Checkpoint(answer)) = &envelope.intent else {
            return false;
        };
        matches!(
            (answer.kind, &self.occasion),
            (CheckpointAnswerKind::Birth(_), Occasion::Birth(_))
                | (CheckpointAnswerKind::Death(_), Occasion::Loss(_))
                | (CheckpointAnswerKind::EpochReview(_), Occasion::Epoch(_))
        )
    }
}

pub(crate) fn opened(interim: &Interim, happenings: &[Happening]) -> Option<Checkpoint> {
    opened_for(&interim.session, interim.participant, happenings)
}

pub(crate) fn opened_for(session: &Session, participant: Id, happenings: &[Happening]) -> Option<Checkpoint> {
    let tick = session.sim.state().tick;
    let lost = happenings.iter().find_map(|h| match h {
        Happening::Died { critter, next } => Some(Loss {
            critter: *critter,
            next: *next,
        }),
        _ => None,
    });
    if let Some(loss) = lost {
        let heirs = heirs(session, participant, loss.critter, loss.next);
        return Some(Checkpoint {
            tick,
            occasion: Occasion::Loss(loss),
            heirs,
        });
    }
    let born = happenings.iter().find_map(|h| match h {
        Happening::Born { parent, child } => Some(Birth {
            parent: *parent,
            child: *child,
        }),
        _ => None,
    });
    if let Some(birth) = born {
        return Some(Checkpoint {
            tick,
            heirs: vec![birth.child],
            occasion: Occasion::Birth(birth),
        });
    }
    happenings.iter().find_map(|h| match h {
        Happening::Boundary { tick, turns } => Some(Checkpoint {
            tick: *tick,
            occasion: Occasion::Epoch(Boundary {
                tick: *tick,
                lineage: played_lineage(session, participant).unwrap_or_default(),
                turns: turns.clone(),
            }),
            heirs: vec![],
        }),
        _ => None,
    })
}

fn played_lineage(session: &Session, participant: Id) -> Option<String> {
    let critter = session.sim.plays(participant)?;
    let pop = &session.sim.state().population;
    pop.get(critter).map(|e| e.lineage.clone())
}

pub(crate) fn heirs(session: &Session, participant: Id, lost: Id, next: Option<Id>) -> Vec<Id> {
    let mut heirs: Vec<Id> = next.into_iter().collect();
    heirs.extend(cosmograph::directing::readings::heirs::successors(&session.sim, participant, lost).into_iter().filter(|h| Some(*h) != next));
    heirs
}
