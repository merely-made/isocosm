use super::{
    CharacterControl, GameBindings, ParticipantInput, at_the_table, map_people::{key_of, open_to_players},
    placement::take_character,
};
use cosmograph::{
    Command, Session,
    schema::{Id, Key, Tick},
};
use cosmograph_overlay::{
    OrdinaryAccess, Seat,
    vtt::{Assertion, Fact},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const PREFIX: &str = "handoff:";
const KIND: &str = "history";
const LEFT: &str = "that player has left this table";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Step {
    Lend { body: Id, by: Id, on: bool },
    Ask { body: Id, by: Id, to: Option<Id> },
    Answer { body: Id, by: Id, yes: bool },
    Copy { body: Id, copy: Id, by: Id, at: Tick, effects: u64 },
    Settle { copy: Id, by: Id, kept: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask {
    pub by: Id,
    pub to: Option<Id>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Copied {
    pub of: Id,
    pub effects: u64,
    pub settled: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Handoffs {
    lent: BTreeSet<(Id, Id)>,
    asks: BTreeMap<Id, Ask>,
    copies: BTreeMap<Id, Copied>,
    steps: u64,
}

pub fn holders(session: &Session, body: Id) -> impl Iterator<Item = Id> + '_ {
    let relations = session.sim.state().relations.iter();
    relations
        .filter(move |r| r.kind == cosmograph::directing::PLAYS && r.object == body)
        .map(|r| r.subject)
}

impl Handoffs {
    pub fn read(session: &Session) -> Result<Self, String> {
        let mut held = Self::default();
        for note in &session.sim.state().notes {
            if note.core.kind != KIND || !note.core.object.starts_with(PREFIX) {
                continue;
            }
            let step = serde_json::from_str(&note.djot)
                .map_err(|_| "a saved handoff cannot be read".to_owned())?;
            held.steps += 1;
            held.apply(step);
        }
        Ok(held)
    }

    fn apply(&mut self, step: Step) {
        match step {
            Step::Lend { body, by, on: true } => {
                self.lent.insert((body, by));
            },
            Step::Lend { body, by, on: false } => {
                self.lent.remove(&(body, by));
            },
            Step::Ask { body, by, to } => {
                self.asks.insert(body, Ask { by, to });
            },
            Step::Answer { body, .. } => {
                self.asks.remove(&body);
            },
            Step::Copy { body, copy, effects, .. } => {
                self.copies.insert(copy, Copied { of: body, effects, settled: false });
            },
            Step::Settle { copy, .. } => {
                if let Some(held) = self.copies.get_mut(&copy) {
                    held.settled = true;
                }
            },
        }
    }

    fn write(&mut self, session: &mut Session, step: Step) -> Result<(), String> {
        let fact = Assertion::Fact(Fact {
            key: format!("{PREFIX}{}", self.steps + 1),
            kind: KIND.into(),
            about: None,
            text: serde_json::to_string(&step).map_err(|e| e.to_string())?,
            tags: Vec::new(),
        });
        super::submit_contract_assertions(session, &[fact]).map_err(|e| e.to_string())?;
        self.steps += 1;
        self.apply(step);
        Ok(())
    }

    pub fn lent_by(&self, body: Id, player: Id) -> bool {
        self.lent.contains(&(body, player))
    }

    pub fn ask(&self, session: &Session, body: Id) -> Option<Ask> {
        let ask = self.asks.get(&body).copied()?;
        holders(session, body).any(|player| Some(player) != ask.to).then_some(ask)
    }

    pub fn copy(&self, copy: Id) -> Option<Copied> {
        self.copies.get(&copy).copied()
    }

    pub fn retired(&self, body: Id) -> bool {
        self.copy(body).is_some_and(|copy| copy.settled)
    }

    pub fn copy_of(&self, body: Id) -> Option<(Id, Copied)> {
        let mut open = self.copies.iter().filter(|(_, held)| held.of == body && !held.settled);
        open.next().map(|(copy, held)| (*copy, *held))
    }

    pub fn copied(&mut self, session: &mut Session, body: Id, copy: Id, by: Id, effects: u64)
        -> Result<(), String> {
        let at = session.sim.state().tick;
        self.write(session, Step::Copy { body, copy, by, at, effects })
    }

    pub fn settled(&mut self, session: &mut Session, copy: Id, by: Id, kept: bool) -> Result<(), String> {
        self.write(session, Step::Settle { copy, by, kept })
    }
}

pub fn waits(session: &Session, body: Id) -> bool {
    Handoffs::read(session).is_ok_and(|held| held.copy_of(body).is_some())
}

pub fn gm_may_play(session: &Session, me: Id, body: Id) -> bool {
    let others: Vec<Id> = holders(session, body).filter(|player| *player != me).collect();
    others.is_empty()
        || Handoffs::read(session)
            .is_ok_and(|held| others.iter().all(|player| held.lent_by(body, *player)))
}

pub(crate) fn put_down(
    session: &mut Session,
    bindings: &mut GameBindings,
    player: Id,
    body: Id,
) -> Result<(), String> {
    session.command(Command::Leave { participant: player, critter: body })?;
    bindings.forget_control(body);
    let mut held = Handoffs::read(session)?;
    if held.lent_by(body, player) {
        held.write(session, Step::Lend { body, by: player, on: false })?;
    }
    if held.asks.contains_key(&body) && holders(session, body).next().is_none() {
        held.write(session, Step::Answer { body, by: player, yes: false })?;
    }
    Ok(())
}

pub fn put_all_down(session: &mut Session, game: Vec<u8>, player: Id) -> Result<Vec<u8>, String> {
    let mut bindings = GameBindings::decode(&game)?;
    for body in session.sim.played(player) {
        put_down(session, &mut bindings, player, body)?;
    }
    let mut held = Handoffs::read(session)?;
    let asked = held.asks.iter().filter(|(_, ask)| ask.to == Some(player));
    for body in asked.map(|(body, _)| *body).collect::<Vec<_>>() {
        held.write(session, Step::Answer { body, by: player, yes: false })?;
    }
    bindings.encode()
}

fn hand_to(
    session: &mut Session,
    bindings: &mut GameBindings,
    key: &Key,
    body: Id,
    player: Id,
) -> Result<(), String> {
    if session.sim.plays_body(player, body) {
        return Ok(());
    }
    let recipe = bindings.characters()[key].clone();
    let control = CharacterControl {
        character: key.clone(),
        participant: ParticipantInput::Existing(player),
    };
    let binding = take_character(session, &control, &recipe)?;
    bindings.record_control(binding);
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssignCharacter {
    pub body: Id,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<Id>,
}

pub fn assign_character(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    input: &AssignCharacter,
) -> Result<(String, Vec<u8>), String> {
    super::movement::current_access(session, access)?;
    super::seats::require_held(&game, access)?;
    let (me, body) = (access.participant.0, input.body);
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    let key = key_of(&bindings, body)?;
    let mut handoffs = Handoffs::read(session)?;
    if handoffs.retired(body) {
        return Err("that copy has been put away".into());
    }
    if let Some(player) = input.player
        && !session.sim.state().population.get(player).is_some_and(cosmograph::directing::is_participant)
    {
        return Err("that is not a player at this table".into());
    }
    if input.player.is_some_and(|player| !at_the_table(&bindings, me, player)) {
        return Err(LEFT.into());
    }
    let held: Vec<Id> = holders(session, body).collect();
    let allowed = match (access.seat, input.player) {
        (Seat::Dm, _) => true,
        (Seat::Player, Some(player)) => {
            player == me && held.is_empty() && open_to_players(session, body)
        },
        (Seat::Player, None) => held == [me],
        (Seat::CreativeObserver, _) => false,
    };
    if !allowed {
        return Err("only a GM may hand that character to someone".into());
    }
    let leaving: Vec<Id> = held.into_iter().filter(|player| Some(*player) != input.player).collect();
    let mut candidate = session.clone();
    let asks = |player: &Id| *player != me && at_the_table(&bindings, me, *player);
    if handoffs.copy(body).is_none() && leaving.iter().any(asks) {
        handoffs.write(&mut candidate, Step::Ask { body, by: me, to: input.player })?;
        *session = candidate;
        return Ok((format!("{key} asked for"), game));
    }
    for player in leaving {
        put_down(&mut candidate, &mut bindings, player, body)?;
    }
    if let Some(player) = input.player {
        hand_to(&mut candidate, &mut bindings, &key, body, player)?;
    }
    bindings.validate(&candidate)?;
    let game = bindings.encode()?;
    *session = candidate;
    Ok((format!("{key} reassigned"), game))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerAsk {
    pub body: Id,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Id>,
    pub yes: bool,
}

pub fn answer_ask(
    session: &mut Session,
    game: Vec<u8>,
    access: OrdinaryAccess,
    input: &AnswerAsk,
) -> Result<(String, Vec<u8>), String> {
    super::movement::current_access(session, access)?;
    super::seats::require_held(&game, access)?;
    let (me, body) = (access.participant.0, input.body);
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    let key = key_of(&bindings, body)?;
    let mut handoffs = Handoffs::read(session)?;
    let ask = handoffs.ask(session, body).ok_or("nobody is asking for that character now")?;
    if ask.to != input.to {
        return Err("that request has changed; look at it again".into());
    }
    let mine = session.sim.plays_body(me, body);
    if !mine && (input.yes || access.seat != Seat::Dm) {
        return Err("only the player of that character may answer".into());
    }
    if input.yes && ask.to.is_some_and(|player| !at_the_table(&bindings, ask.by, player)) {
        return Err(LEFT.into());
    }
    let mut candidate = session.clone();
    if input.yes {
        put_down(&mut candidate, &mut bindings, me, body)?;
        handoffs = Handoffs::read(&candidate)?;
        if handoffs.ask(&candidate, body).is_none() {
            if let Some(player) = ask.to {
                hand_to(&mut candidate, &mut bindings, &key, body, player)?;
            }
            handoffs = Handoffs::read(&candidate)?;
            handoffs.write(&mut candidate, Step::Answer { body, by: me, yes: true })?;
        }
    } else {
        handoffs.write(&mut candidate, Step::Answer { body, by: me, yes: false })?;
    }
    bindings.validate(&candidate)?;
    let game = bindings.encode()?;
    *session = candidate;
    Ok((format!("{key}: {}", if input.yes { "yes" } else { "no" }), game))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LendCharacter {
    pub body: Id,
    pub lend: bool,
}

pub fn lend_character(
    session: &mut Session,
    game: &[u8],
    access: OrdinaryAccess,
    input: &LendCharacter,
) -> Result<String, String> {
    super::movement::current_access(session, access)?;
    super::seats::require_held(game, access)?;
    let (me, body) = (access.participant.0, input.body);
    let key = key_of(&GameBindings::decode(game)?, body)?;
    if !session.sim.plays_body(me, body) {
        return Err("only the player of that character may let a GM play them".into());
    }
    let mut handoffs = Handoffs::read(session)?;
    if handoffs.lent_by(body, me) != input.lend {
        handoffs.write(session, Step::Lend { body, by: me, on: input.lend })?;
    }
    Ok(format!("{key} {}", if input.lend { "lent" } else { "taken back" }))
}
