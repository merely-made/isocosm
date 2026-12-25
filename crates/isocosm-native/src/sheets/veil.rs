use crate::ruleset::{self, Action, Deed, character_name, sight::{self, Sight, UNSEEN}};
use cosmograph::Session;
use isocosm_core::table_sheet::{FightTurn, FightView};

pub(crate) const OUT_OF_SIGHT: &str = "not in sight";

pub(crate) fn fight(view: FightView, shows: impl Fn(u64) -> bool) -> FightView {
    let alias = |index: usize| u64::MAX - index as u64;
    let turn = view.turn.map(|body| {
        view.order.iter().position(|t| t.body == body).filter(|_| !shows(body)).map_or(body, alias)
    });
    let order = view.order.into_iter().enumerate().map(|(index, t)| {
        if shows(t.body) {
            t
        } else {
            FightTurn { body: alias(index), name: UNSEEN.into(), ..FightTurn::default() }
        }
    }).collect();
    FightView { round: view.round, turn, order }
}

fn played(session: &Session, body: u64) -> bool {
    session.sim.state().relations.iter().any(|r| r.kind == cosmograph::directing::PLAYS && r.object == body)
}

fn check_by(action: &Action) -> Option<u64> {
    match action {
        Action::Check { actor, .. } | Action::Dnd(Deed::Check { actor, .. }) => Some(*actor),
        _ => None,
    }
}

fn concerns(action: &Action, mine: &[u64]) -> bool {
    let has = |id: &u64| mine.contains(id);
    match action {
        Action::Roll { .. } => true,
        Action::Attack { actor, target }
        | Action::RuleAttack { actor, target }
        | Action::Strike { actor, target, .. } => has(actor) || has(target),
        Action::Damage { target, .. } | Action::Heal { target, .. } => has(target),
        Action::Cast { actor, .. }
        | Action::Equip { actor, .. }
        | Action::Dismiss { actor, .. }
        | Action::Create(actor)
        | Action::Make { actor, .. }
        | Action::Begin { actor, .. }
        | Action::BattleMedicine { actor, .. }
        | Action::Complete(actor)
        | Action::Choose { actor, .. }
        | Action::Undo(actor)
        | Action::Finish(actor)
        | Action::Discard(actor) => has(actor),
        Action::Dnd(deed) => has(&deed.actor()),
        Action::Ars(deed) => deed.actor.as_ref().is_none_or(has),
        _ => false,
    }
}

pub(crate) fn told(entry: &ruleset::Log, mine: &[u64], sight: &Sight, session: &Session, gm: bool)
    -> Option<ruleset::Log> {
    if gm {
        return Some(entry.clone());
    }
    let shown = match check_by(&entry.action) {
        Some(actor) => mine.contains(&actor) || played(session, actor) || sight.sees(actor),
        None => concerns(&entry.action, mine),
    };
    if !shown {
        return None;
    }
    let mut entry = entry.clone();
    let mut bodies = sight::others(&entry.action, &[]);
    bodies.extend(actor_of(&entry.action));
    for body in bodies {
        if sight.sees(body) || check_by(&entry.action) == Some(body) && played(session, body) {
            continue;
        }
        let name = character_name(session, body);
        entry.note = entry.note.replace(&name, UNSEEN);
        for roll in &mut entry.rolls {
            roll.by = roll.by.replace(&name, UNSEEN);
        }
    }
    Some(entry)
}

fn actor_of(action: &Action) -> Option<u64> {
    match action {
        Action::Attack { actor, .. }
        | Action::RuleAttack { actor, .. }
        | Action::Strike { actor, .. }
        | Action::Check { actor, .. } => Some(*actor),
        Action::Dnd(deed) => Some(deed.actor()),
        Action::Ars(deed) => deed.actor,
        _ => None,
    }
}
