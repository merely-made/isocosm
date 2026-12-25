use super::{Board, sheets_pf2e};
use crate::native::{GameBindings, PositionBinding, eye};
use crate::ruleset::{self, Action, State, dnd, fight, pathfinder::play};
use cosmograph::Session;
use cosmograph_overlay::OrdinaryAccess;
use isocosm_core::{MapDocument, TokenId};
use isocosm_system::{ars, pf2e::{combat, records}};
use std::collections::BTreeMap;

pub(super) struct TurnAt<'a> {
    pub state: &'a State,
    pub session: &'a Session,
    pub sections: &'a BTreeMap<String, Vec<u8>>,
    pub access: OrdinaryAccess,
    pub game: &'a GameBindings,
    pub eye: Option<&'a eye::Eye>,
    pub map: &'a MapDocument,
    pub p: &'a PositionBinding,
    pub actor: u64,
    pub token: TokenId,
    pub gm: bool,
    pub ruled: bool,
    pub sighted: bool,
}

impl TurnAt<'_> {
    fn stand(&self, board: &mut Board, choices: Vec<[i64; 3]>) {
        let Some(ground) = play::ground(self.session, self.p) else { return };
        let population = &self.session.sim.state().population;
        let others = board.tokens.iter().filter(|token| token.body != self.actor);
        let taken: Vec<[i64; 3]> = others
            .filter(|token| population.get(token.body).is_some_and(|body| body.alive))
            .map(|token| token.at)
            .collect();
        for at in choices {
            if at != self.p.placement.at
                && !taken.contains(&at)
                && !self.game.blocked(board.site, self.p.placement.at, at)
                && ground.landing(at[0], at[2]) == Some(at)
                && ground.fits_eye(self.p, at)
                && at.iter().all(|v| i32::try_from(*v).is_ok())
            {
                board.stride(self.actor, at, self.ruled);
            }
        }
    }

    fn names(&self, board: &Board) -> Vec<(u64, String)> {
        board.tokens.iter().filter(|target| target.body != self.actor)
            .map(|target| (target.body, target.name.clone())).collect()
    }
}

pub(super) fn pathfinder(board: &mut Board, turn: &TurnAt) {
    let TurnAt { state, session, sections, access, eye, map, p, actor, token, gm, ruled, sighted, .. } = *turn;
    let Some(build) = state.drafts.get(&token).and_then(|d| d.finished(records::builtin()).ok()) else { return };
    if play::down(map, token) {
        return;
    }
    let gear = play::gear(state, token);
    let speed = play::speed(&build, &gear) as u64;
    let choices: Vec<_> = if !sighted || ruled {
        sheets_pf2e::strides(state, session, sections, actor, token, gm)
            .into_iter()
            .map(|(_, at, _)| at)
            .filter(|at| eye.is_none() || board.cells.contains_key(at))
            .collect()
    } else {
        board
            .cells
            .keys()
            .copied()
            .filter(|at| combat::feet(p.placement.at, *at, board.spacing) <= speed)
            .collect()
    };
    turn.stand(board, choices);
    let weapon = gear.weapon.cloned().unwrap_or_else(isocosm_system::pf2e::play::fist);
    for (target, name) in turn.names(board) {
        let Some(sheet) = ruleset::token(target).ok().and_then(|t| map.sheet(t)) else { continue };
        if sheet.int("dead").unwrap_or(0) != 0
            || !ruleset::token(target).ok().is_some_and(|target|
                state.encounter.as_ref().is_some_and(|encounter| encounter.turn(target.0).is_some()))
            || (ruled && !gm)
            || play::strike_reach(state, session, sections, access, actor, target, &weapon, ruled, &[]).is_err()
        {
            continue;
        }
        let (prefix, label, act) = if ruled {
            ("vtt.pf2e-rule-strike", "Rule within reach and Strike", Action::RuleAttack { actor, target })
        } else {
            ("vtt.pf2e-strike", "Strike", Action::Attack { actor, target })
        };
        board.offer(&format!("{prefix}-{target}"), &format!("{label} {name}"),
            "Spend an action to attack this character.", act);
    }
}

pub(super) fn others(board: &mut Board, turn: &TurnAt, edition: &str) {
    let TurnAt { state, session, sections, access, map, p, actor, token, gm, ruled, sighted, .. } = *turn;
    let Some(sheet) = map.sheet(token) else { return };
    if fight::down(edition, sheet) {
        return;
    }
    let left = fight::left(edition, state, map, actor);
    if (!ruled && sighted) || (ruled && gm) {
        let choices: Vec<_> = board.cells.keys().copied()
            .filter(|at| ruled || dnd::feet(p.placement.at, *at, board.spacing) <= left)
            .collect();
        turn.stand(board, choices);
    }
    if edition == ars::SYSTEM || (ruled && !gm) {
        return;
    }
    let held = state.inventories.get(&token);
    for (index, offence) in dnd::offences(sheet, held).into_iter().enumerate() {
        for (target, name) in turn.names(board) {
            let standing = ruleset::token(target).ok().and_then(|t| map.sheet(t))
                .is_some_and(dnd::targetable);
            let reachable = standing && (ruled
                || dnd::reaches(state, session, sections, access, actor, target, &offence, &[]).is_ok());
            if reachable {
                board.offer(&format!("vtt.fight-strike-{target}-{index}"),
                    &format!("{} {name}", offence.name), "Roll to hit and damage.",
                    Action::Strike { actor, target, with: offence.with.clone() });
            }
        }
    }
}
