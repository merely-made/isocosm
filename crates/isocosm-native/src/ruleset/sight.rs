use super::{Action, Deed, ars, character_name, spells::SpellTarget};
use crate::native::{GameBindings, eye};
use cosmograph::{Session, schema::Id};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use std::{cell::RefCell, collections::BTreeMap};

pub(crate) const UNSEEN: &str = "Someone unseen";

pub(crate) struct Sight<'a> {
    session: &'a Session,
    game: &'a GameBindings,
    access: OrdinaryAccess,
    limited: bool,
    here: Option<Id>,
    eye: Option<eye::Eye>,
    seen: RefCell<BTreeMap<Id, bool>>,
}

impl<'a> Sight<'a> {
    pub(crate) fn new(session: &'a Session, game: &'a GameBindings, access: OrdinaryAccess) -> Self {
        let limited = access.seat != Seat::Dm && game.positions().values().any(|p| p.spatial.is_some());
        let observer = access.subject.map(|body| body.0);
        let here = observer.and_then(|id| session.sim.state().population.get(id)).and_then(|b| b.resident_site());
        let eye = if limited {
            observer.zip(here).and_then(|(id, site)| eye::current(session, game, id, site).ok())
        } else {
            None
        };
        Self { session, game, access, limited, here, eye, seen: RefCell::default() }
    }

    pub(crate) fn sees(&self, body: Id) -> bool {
        if !self.limited || self.session.sim.plays_body(self.access.participant.0, body) {
            return true;
        }
        *self.seen.borrow_mut().entry(body).or_insert_with(|| {
            crate::endpoint::map::glimpses(self.session, self.game, self.access, body).unwrap_or(false)
        })
    }

    pub(crate) fn clear_ground(&self, mover: Id, at: [i64; 3]) -> bool {
        if !self.limited {
            return true;
        }
        let local = self.session.sim.state().population.get(mover).and_then(|b| b.resident_site()) == self.here;
        local && self.eye.as_ref().is_some_and(|eye| eye.sees(at, None).unwrap_or(false))
    }

    pub(crate) fn name(&self, body: Id) -> String {
        if self.sees(body) { character_name(self.session, body) } else { UNSEEN.into() }
    }
}

pub(crate) fn others(action: &Action, payload: &[u8]) -> Vec<Id> {
    match action {
        Action::Attack { target, .. }
        | Action::RuleAttack { target, .. }
        | Action::Strike { target, .. }
        | Action::Damage { target, .. }
        | Action::Heal { target, .. }
        | Action::BattleMedicine { target, .. }
        | Action::Begin { target, .. }
        | Action::Dnd(Deed::Strike { target, .. }) => vec![*target],
        Action::Dnd(Deed::Help { ally, .. }) => vec![*ally],
        Action::CastNative { target: SpellTarget::Creature(target), .. } => vec![*target],
        Action::Ars(deed) if deed.actor.is_some() => {
            let params = ars::Params::read(payload).unwrap_or_default();
            ["target", "teacher"].into_iter().filter_map(|key| params.words(key).parse().ok()).collect()
        },
        _ => Vec::new(),
    }
}

pub(crate) fn require(session: &Session, sections: &BTreeMap<String, Vec<u8>>, access: OrdinaryAccess,
    action: &Action, payload: &[u8]) -> Result<(), String> {
    if access.seat == Seat::Dm {
        return Ok(());
    }
    let targets = others(action, payload);
    if targets.is_empty() {
        return Ok(());
    }
    let game = GameBindings::decode(sections.get(crate::MODE).map_or(&[][..], Vec::as_slice))?;
    let sight = Sight::new(session, &game, access);
    match targets.into_iter().all(|target| sight.sees(target)) {
        true => Ok(()),
        false => Err("you cannot see them".into()),
    }
}
