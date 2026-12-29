use super::GameBindings;
use cosmograph_host::world::Recorded;
use cosmograph::{Command, Session, asserted::{Assertion, HistoryLine}, schema::{Id, Key, Tick}};
use cosmograph_overlay::{EventHandle, Intent, OrdinaryAccess, Seat,
    key_for_handle, key_handle, vtt::{TimeIntent, VttIntent, VttIntentEnvelope}};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

mod validation;
pub use validation::{ready, validate_bindings};
mod transition;

#[cfg(feature = "endpoint")]
pub(super) fn needs_downtime_clock(envelope: &VttIntentEnvelope) -> bool {
    matches!(&envelope.intent, Intent::Game(VttIntent::Time(
        TimeIntent::Downtime { .. } | TimeIntent::Advance { .. }
    )))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roster {
    pub players: BTreeSet<Id>, pub preimage: String,
    #[serde(default, skip_serializing_if="zero")]
    pub revision: u64,
}

fn zero(value: &u64) -> bool { *value == 0 }

impl Roster {
    pub fn validate(&self, session: &Session) -> Result<(), String> {
        if self.preimage.is_empty() || self.players.iter().any(|id|
            !session.sim.state().population.get(*id).is_some_and(cosmograph::directing::is_participant)) {
            return Err("downtime roster lacks its authenticated preimage or participants".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration { pub proposer: Id, pub tick: Tick, pub ticks: Tick, pub roster: Roster }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Witness { pub entry: Key, pub event_key: Key, pub event: EventHandle, pub tick: Tick }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consent { pub participant: Id, pub roster: Roster, pub witness: Witness }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Completion {
    pub from: Tick, pub to: Tick, pub roster: Roster, pub witness: Witness,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    pub allowances: Vec<Allowance>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Allowance {
    Yes { participant:Id, witness:Witness },
    Released { participant:Id, witness:Witness },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hold { pub participant:Id, pub released:bool, pub roster:Roster, pub witness:Witness }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    pub declaration: Declaration,
    pub witness: Witness,
    pub consents: Vec<Consent>,
    pub completed: Option<Completion>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Record {
    Proposed(Declaration),
    Consented { participant: Id, proposal: Key, event: EventHandle, roster: Roster },
    Held { participant:Id, released:bool, roster:Roster },
    Completed { participant:Id, proposal:Key, event:EventHandle, from:Tick, to:Tick,
        roster:Roster, allowances:Vec<Allowance> },
}

impl Witness {
    fn validate(&self, session: &Session, record: &Record) -> Result<(), String> {
        let entry = session.entries.iter().find(|entry| entry.id == self.entry)
            .ok_or("time witness entry is absent")?;
        let Command::Assert(Assertion::History(line)) = &entry.command else {
            return Err("time witness is not an accepted history record".into());
        };
        let event = session.sim.state().events.get(&self.event_key).ok_or("time event is absent")?;
        if line.event_key() != self.event_key || key_handle(&self.event_key) != self.event.0
            || key_for_handle(session.sim.state().events.keys().map(String::as_str), self.event.0)
                != Some(self.event_key.as_str())
            || event.authored.as_ref() != Some(line) || entry.tick != self.tick || event.tick != self.tick
            || entry.outcome != self.event_key
            || line.kind != "vtt:time" || line.place.is_some() || !line.participants.is_empty()
            || !line.tags.is_empty() || i64::try_from(self.tick).ok() != Some(line.time)
            || line.text != serde_json::to_string(record).map_err(|error| error.to_string())?
            || serde_json::from_str::<Record>(&line.text).map_err(|error| error.to_string())? != *record {
            return Err("time entry, actual event and typed record differ".into());
        }
        Ok(())
    }
}

fn append(session: &mut Recorded<'_>, record: &Record) -> Result<Witness, String> {
    let tick = session.sim.state().tick;
    let line = HistoryLine { key:format!("vtt:time:{}:{tick}", session.entries.len()),
        time:i64::try_from(tick).map_err(|_| "tick exceeds authored history timestamp representation")?,
        kind:"vtt:time".into(), text:serde_json::to_string(record).map_err(|error| error.to_string())?,
        participants:Vec::new(), place:None, tags:BTreeSet::new() };
    let event_key = line.event_key();
    if session.sim.state().events.contains_key(&event_key) {
        return Err("time append key already names an earlier event".into());
    }
    session.command(Command::Assert(Assertion::History(line)))?;
    let witness = Witness { entry:session.entries.last().ok_or("time entry is absent")?.id.clone(),
        event:EventHandle(key_handle(&event_key)), event_key, tick };
    witness.validate(session, record)?;
    Ok(witness)
}

pub fn submit_time(session: &mut Session, game: Vec<u8>, access: OrdinaryAccess, roster: &Roster,
    envelope: &VttIntentEnvelope) -> Result<(String, Vec<u8>), String> {
    let mut candidate = session.clone();
    let result = record_time(&mut Recorded::new(&mut candidate), game, access, roster, envelope)?;
    *session = candidate;
    Ok(result)
}

pub(super) fn record_time(session: &mut Recorded<'_>, game: Vec<u8>, access: OrdinaryAccess,
    roster: &Roster, envelope: &VttIntentEnvelope) -> Result<(String, Vec<u8>), String> {
    super::movement::current_access(session, access)?;
    if envelope.participant != access.participant || envelope.tick.0 != session.sim.state().tick {
        return Err("time input names another participant or tick".into());
    }
    roster.validate(session)?;
    let Intent::Game(VttIntent::Time(intent)) = &envelope.intent else {
        return Err("time requires its typed table time input".into());
    };
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    if roster.revision != bindings.roster_revision() || roster.preimage != cosmograph::digest(&roster.players) {
        return Err("time roster differs from its accepted revision or player-ID preimage".into());
    }
    let accepted = match intent {
        TimeIntent::Downtime { ticks } => {
            if access.seat != Seat::Dm {
                return Err("a GM window declares downtime; a player's window gives consent".into());
            }
            let declaration = Declaration { proposer:access.participant.0, tick:envelope.tick.0,
                ticks:*ticks, roster:roster.clone() };
            let witness = append(session, &Record::Proposed(declaration.clone()))?;
            let key = witness.event_key.clone();
            let handle = witness.event.0;
            bindings.record_downtime(key.clone(), Proposal { declaration, witness, consents:Vec::new(), completed:None });
            format!("downtime proposed: {key} ({handle})")
        },
        TimeIntent::Consent { downtime } => {
            if access.seat != Seat::Player || !roster.players.contains(&access.participant.0) {
                return Err("only that authenticated player may give its yes".into());
            }
            let key = key_for_handle(session.sim.state().events.keys().map(String::as_str), downtime.0)
                .ok_or("downtime handle has no unique actual event")?.to_owned();
            let mut proposal = bindings.downtime().get(&key).ok_or("event is not a recorded downtime proposal")?.clone();
            if proposal.completed.is_some() { return Err("downtime already completed".into()); }
            proposal.require_current(envelope.tick.0, roster)?;
            let record = Record::Consented { participant:access.participant.0, proposal:key.clone(),
                event:*downtime, roster:roster.clone() };
            proposal.consents.push(Consent { participant:access.participant.0, roster:roster.clone(),
                witness:append(session, &record)? });
            bindings.record_downtime(key, proposal);
            "individual consent recorded".into()
        },
        TimeIntent::ReleaseHold | TimeIntent::TakeHold => {
            if access.seat != Seat::Player || !roster.players.contains(&access.participant.0) {
                return Err("only a bound player may change their own time hold".into());
            }
            let released = matches!(intent, TimeIntent::ReleaseHold);
            let record = Record::Held { participant:access.participant.0, released, roster:roster.clone() };
            bindings.record_hold(Hold { participant:access.participant.0, released, roster:roster.clone(),
                witness:append(session, &record)? });
            (if released { "your hold is released for current and future proposals" }
                else { "your hold is taken back; accepted yeses remain" }).into()
        },
        TimeIntent::Advance { downtime } => {
            if access.seat != Seat::Dm {
                return Err("only a GM window may choose a ready downtime".into());
            }
            let key = key_for_handle(session.sim.state().events.keys().map(String::as_str), downtime.0)
                .ok_or("downtime handle has no unique actual event")?.to_owned();
            let mut proposal = bindings.downtime().get(&key).ok_or("event is not a recorded downtime proposal")?.clone();
            let from = session.sim.state().tick;
            proposal.require_current(from, roster)?;
            let allowances = ready(session, &proposal, roster, bindings.time_holds())?
                .ok_or("each bound player must give their own yes or release their hold")?;
            let to = from.checked_add(proposal.declaration.ticks).ok_or("clock overflow")?;
            let record = Record::Completed { participant:access.participant.0, proposal:key.clone(),
                event:*downtime, from, to, roster:roster.clone(), allowances:allowances.clone() };
            let witness = append(session, &record)?;
            session.advance_hunks(proposal.declaration.ticks)?;
            proposal.completed = Some(Completion { from, to, roster:roster.clone(), witness, allowances });
            bindings.record_downtime(key, proposal);
            format!("downtime advanced from {from} to {to}")
        },
        TimeIntent::SimOff | TimeIntent::SimOn => {
            if access.seat != Seat::Dm || session.sim.daily_running().is_none() {
                return Err("only the GM of a living campaign can stop or resume it".into());
            }
            session.command(Command::DailyRunning(matches!(intent, TimeIntent::SimOn)))?
        }
    };
    bindings.validate(session)?;
    let game = bindings.encode()?;
    Ok((accepted, game))
}

pub struct Change { pub participant: Id, pub seat: Seat, pub roster: Roster }
