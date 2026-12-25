use super::{State, elapsed::SECONDS_PER_ROUND, elapsed_clock};
use crate::native::{GameBindings, Passage};
use cosmograph::Session;
use isocosm_core::{MapDocument, TokenId};
use isocosm_system::pf2e::play::{Encounter, Turn};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

type Sections = BTreeMap<String, Vec<u8>>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Effect {
    ClosePassage(Passage),
    OffGuard { target: u32, on: bool },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    pub cause: String,
    pub round: u32,
    pub after: u32,
    pub effect: Effect,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<Deadline>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deadline {
    pub tick: u64,
    pub microseconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Disposition {
    Pending,
    OnClock { deadline: Deadline, order: usize },
    Applied,
    Cancelled,
    Jammed,
    Reopened,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub trigger: Trigger,
    pub disposition: Disposition,
}

fn bindings(sections: &Sections) -> Result<GameBindings, String> {
    GameBindings::decode(sections.get(crate::MODE).map_or(&[], Vec::as_slice))
}

impl Trigger {
    fn place(&self, encounter: &Encounter) -> Result<usize, String> {
        let index = encounter
            .order
            .iter()
            .position(|t| t.token == self.after)
            .ok_or("the event needs a place after a character in this encounter")?;
        if (self.round, index) < (encounter.round, encounter.current) {
            return Err("that place in initiative has passed".into());
        }
        Ok(index)
    }

    fn valid(&self) -> bool {
        self.round > 0
            && !self.cause.trim().is_empty()
            && self.cause.trim() == self.cause
            && !self.cause.chars().any(char::is_control)
            && match &self.effect {
                Effect::ClosePassage(p) => p.valid(),
                Effect::OffGuard { .. } => true,
            }
    }
}

pub(super) fn check(state: &State, sections: &Sections) -> Result<(), String> {
    if let Some(encounter) = &state.encounter {
        let mut seen = BTreeSet::new();
        if encounter.round == 0
            || encounter.current().is_none()
            || encounter.order.iter().any(|t| {
                !seen.insert(t.token)
                    || !state.sheets.contains_key(&TokenId(t.token))
                    || t.actions > 3
            })
        {
            return Err("invalid initiative order or cursor".into());
        }
        if !encounter.order.is_sorted_by(|a, b| a.initiative >= b.initiative) {
            return Err("incorrect initiative order".into());
        }
    }
    let mut seen = BTreeSet::new();
    let scheduled = state.log.iter().filter_map(|log| match &log.action {
        super::Action::ScheduleEvent(trigger) => Some(trigger),
        _ => None,
    });
    if !scheduled.eq(state.events.iter().map(|event| &event.trigger)) {
        return Err("the saved events disagree with the scheduled causes".into());
    }
    let mut closed = BTreeMap::new();
    for event in &state.events {
        let trigger = &event.trigger;
        if !trigger.valid() || !seen.insert(&trigger.cause) {
            return Err("duplicate or invalid encounter event".into());
        }
        if event.disposition == Disposition::Pending {
            trigger.place(
                state
                    .encounter
                    .as_ref()
                    .ok_or("pending event needs an encounter")?,
            )?;
        }
        match (&trigger.effect, event.disposition) {
            (Effect::ClosePassage(p), Disposition::Applied) => {
                closed.insert(trigger.cause.clone(), p.clone());
            },
            (Effect::OffGuard { .. }, Disposition::Reopened | Disposition::Jammed) => {
                return Err("a condition is not a passage".into());
            },
            _ => {},
        }
    }
    if bindings(sections)?.closed_passages() != &closed {
        return Err("closed passages differ from resolved events".into());
    }
    Ok(())
}

pub(super) fn compare(a: &Turn, b: &Turn) -> std::cmp::Ordering {
    b.initiative.cmp(&a.initiative).then(a.token.cmp(&b.token))
}

pub(super) fn join(encounter: &mut Encounter, mut newcomers: Vec<Turn>) -> Result<(), String> {
    let current = encounter.current().ok_or("no active turn")?.clone();
    newcomers.sort_by(compare);
    for turn in &mut newcomers {
        if encounter.turn(turn.token).is_some() {
            return Err("this character is already in initiative".into());
        }
        if turn.initiative > current.initiative {
            turn.actions = 0;
            turn.reaction = false;
        }
    }
    encounter.order.extend(newcomers);
    encounter.order.sort_by_key(|turn| std::cmp::Reverse(turn.initiative));
    encounter.current = encounter
        .order
        .iter()
        .position(|t| t.token == current.token)
        .ok_or("lost current turn")?;
    Ok(())
}

fn deadline(session: &Session, state: &State, trigger: &Trigger) -> Result<Deadline, String> {
    let encounter = state.encounter.as_ref().ok_or("no encounter is running")?;
    let clock = elapsed_clock(session, Some(state))?;
    let rounds = u64::from(
        trigger
            .round
            .checked_sub(encounter.round)
            .ok_or("past round")?,
    );
    let (tick, microseconds) = clock.after_seconds((rounds + 1) * SECONDS_PER_ROUND)?;
    Ok(Deadline { tick, microseconds })
}

pub(super) fn schedule(
    state: &mut State,
    session: &Session,
    sections: &Sections,
    trigger: &Trigger,
) -> Result<String, String> {
    if !trigger.valid()
        || state
            .events
            .iter()
            .any(|e| e.trigger.cause == trigger.cause)
    {
        return Err("give the event a unique, nonempty cause".into());
    }
    let encounter = state.encounter.as_ref().ok_or("no encounter is running")?;
    trigger.place(encounter)?;
    if let Some(due) = trigger.deadline {
        let clock = elapsed_clock(session, Some(state))?;
        let (tick, microseconds) =
            clock.after_seconds(u64::from(trigger.round - encounter.round) * SECONDS_PER_ROUND)?;
        if due.microseconds >= clock.tick_microseconds
            || due <= (Deadline { tick, microseconds })
            || due > deadline(session, state, trigger)?
        {
            return Err("the world deadline must fall in the chosen round".into());
        }
    }
    match &trigger.effect {
        Effect::ClosePassage(p) if !bindings(sections)?.passage_fits(session, p) => {
            return Err("the passage needs clear cells inside a native placement window".into());
        },
        Effect::OffGuard { target, .. } if !state.sheets.contains_key(&TokenId(*target)) => {
            return Err("the condition needs a character sheet".into());
        },
        _ => {},
    }
    state.events.push(Event {
        trigger: trigger.clone(),
        disposition: Disposition::Pending,
    });
    Ok("GM set an initiative event".into())
}

pub(super) fn cancel(state: &mut State, cause: &str) -> Result<String, String> {
    let event = state
        .events
        .iter_mut()
        .find(|e| {
            e.trigger.cause == cause
                && matches!(
                    e.disposition,
                    Disposition::Pending | Disposition::OnClock { .. }
                )
        })
        .ok_or("event is not pending")?;
    event.disposition = Disposition::Cancelled;
    Ok("GM cancelled an event".into())
}

pub(super) fn reopen(
    state: &mut State,
    sections: &mut Sections,
    cause: &str,
) -> Result<String, String> {
    let mut game = bindings(sections)?;
    let event = state
        .events
        .iter_mut()
        .find(|e| e.trigger.cause == cause && e.disposition == Disposition::Applied)
        .ok_or("passage is not closed")?;
    if !game.reopen_passage(cause) {
        return Err("passage is not closed".into());
    }
    sections.insert(crate::MODE.into(), game.encode()?);
    event.disposition = Disposition::Reopened;
    Ok("GM reopened a passage".into())
}

pub(super) fn set_off_guard(
    map: &mut MapDocument,
    target: TokenId,
    on: bool,
) -> Result<(), String> {
    let sheet = map.sheets.get_mut(&target).ok_or("target has no sheet")?;
    sheet.set_int("off_guard", i64::from(on));
    Ok(())
}

fn resolve(
    event: &mut Event,
    map: &mut MapDocument,
    session: &Session,
    sections: &mut Sections,
) -> Result<(), String> {
    event.disposition = match &event.trigger.effect {
        Effect::ClosePassage(p) => {
            let mut game = bindings(sections)?;
            if game.close_passage(session, &event.trigger.cause, p) {
                sections.insert(crate::MODE.into(), game.encode()?);
                Disposition::Applied
            } else {
                Disposition::Jammed
            }
        },
        Effect::OffGuard { target, on } => {
            if map.sheets.contains_key(&TokenId(*target))
                && session
                    .sim
                    .state()
                    .population
                    .get(u64::from(*target))
                    .is_some_and(|b| b.alive)
            {
                set_off_guard(map, TokenId(*target), *on)?;
                Disposition::Applied
            } else {
                Disposition::Cancelled
            }
        },
    };
    Ok(())
}

pub(super) fn end_turn(
    actor: u32,
    state: &mut State,
    map: &mut MapDocument,
    session: &mut Session,
    sections: &mut Sections,
) -> Result<(), String> {
    let encounter = state.encounter.as_mut().ok_or("no encounter is running")?;
    if encounter.current().map(|t| t.token) != Some(actor) {
        return Err("it is not this character's turn".into());
    }
    for event in &mut state.events {
        if event.disposition == Disposition::Pending
            && event.trigger.round == encounter.round
            && event.trigger.after == actor
        {
            resolve(event, map, session, sections)?;
        }
    }
    encounter.current += 1;
    if encounter.current >= encounter.order.len() {
        encounter.current = 0;
        encounter.round = encounter
            .round
            .checked_add(1)
            .ok_or("encounter round overflow")?;
        super::elapsed::advance_round(session, state, map)?;
    }
    Ok(())
}

pub(super) fn leave(state: &mut State, session: &Session) -> Result<(), String> {
    let encounter = state.encounter.as_ref().ok_or("no encounter is running")?;
    for i in 0..state.events.len() {
        let event = &state.events[i];
        if event.disposition == Disposition::Pending {
            let order = event.trigger.place(encounter)?;
            let deadline = match event.trigger.deadline {
                Some(due) => due,
                None => deadline(session, state, &event.trigger)?,
            };
            state.events[i].disposition = Disposition::OnClock { deadline, order };
        }
    }
    state.encounter = None;
    Ok(())
}

pub(super) fn settle(
    state: &mut State,
    map: &mut MapDocument,
    session: &Session,
    sections: &mut Sections,
) -> Result<(), String> {
    let clock = elapsed_clock(session, Some(state))?;
    let mut due = Vec::new();
    for (index, event) in state.events.iter().enumerate() {
        if let Disposition::OnClock { deadline, order } = event.disposition {
            if deadline.microseconds >= clock.tick_microseconds {
                return Err("invalid event deadline".into());
            }
            if clock.remaining_microseconds(deadline.tick, deadline.microseconds) == 0 {
                due.push((deadline, order, index));
            }
        }
    }
    due.sort_unstable();
    for (_, _, index) in due {
        resolve(&mut state.events[index], map, session, sections)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joining_does_not_refresh_an_active_turn_or_retroactively_grant_a_turn() {
        let turn = |token, initiative| Turn {
            token,
            initiative,
            actions: 3,
            attacks: 0,
            reaction: true,
            shield_raised: false,
            moved: 0,
        };
        let mut active = turn(3, 12);
        active.actions = 1;
        active.attacks = 2;
        active.reaction = false;
        let mut encounter = Encounter {
            round: 5,
            current: 1,
            order: vec![turn(1, 20), active.clone(), turn(6, 10)],
        };
        join(&mut encounter, vec![turn(2, 13), turn(5, 11), turn(4, 12)]).unwrap();
        assert_eq!(encounter.current(), Some(&active));
        assert_eq!(encounter.round, 5);
        assert_eq!(encounter.current, 2);
        assert_eq!(
            encounter.order.iter().map(|t| t.token).collect::<Vec<_>>(),
            [1, 2, 3, 4, 5, 6]
        );
        assert_eq!(encounter.turn(2).unwrap().actions, 0);
        assert!(!encounter.turn(2).unwrap().reaction);
        assert_eq!(encounter.turn(4).unwrap().actions, 3);
        assert!(encounter.turn(4).unwrap().reaction);
        let before = encounter.clone();
        assert!(join(&mut encounter, vec![turn(7, 20), turn(3, 5)]).is_err());
        assert_eq!(encounter, before);
    }
}
