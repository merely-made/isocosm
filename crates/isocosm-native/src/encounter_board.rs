use super::{Act, Built, Cx, sheets_pf2e};
use crate::ruleset::fight;
use crate::native::{GameBindings, PositionBinding, eye};
use crate::ruleset::{self, Action, State, pathfinder::play};
use chirograph::{AdvertisedAction, IntentEffect};
use cosmograph::Session;
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_core::encounter_board::{BADGE, BoardCell, BoardToken, EncounterBoard, VALUE};
use isocosm_core::table_sheet::FIGHT_VALUE;
use isocosm_system::{ars, lattice::Edition};
use std::collections::BTreeMap;

#[path = "encounter_board/offers.rs"]
mod offers;

struct Board {
    pathfinder: bool,
    site: u64,
    spacing: u32,
    cells: BTreeMap<[i64; 3], Option<String>>,
    tokens: Vec<BoardToken>,
    actions: Vec<AdvertisedAction>,
    acts: Vec<Act>,
}

impl Board {
    fn offer(&mut self, id: &str, label: &str, why: &str, act: Action) {
        self.actions
            .push(action(id, label, why, NULL, IntentEffect::DomainTruth));
        self.acts.push(Act::Ruleset(act));
    }

    fn stride(&mut self, actor: u64, at: [i64; 3], ruled: bool) {
        let [x, y, z] = at;
        let id = format!("vtt.board-move-{actor}-{x}-{y}-{z}");
        self.cells.insert(at, Some(id.clone()));
        let (verb, why) = match (self.pathfinder, ruled) {
            (true, true) => ("Stride", "Spend an action on a GM-ruled move."),
            (true, false) => ("Stride", "Spend an action to move within Speed."),
            (false, true) => ("Move", "Move as the GM rules."),
            (false, false) => ("Move", "Move with the movement you have left."),
        };
        self.offer(
            &id,
            &format!("{verb} to ({x}, {y}, {z})"),
            why,
            if ruled {
                Action::RuleStride { actor, to: at }
            } else {
                Action::Stride { actor, to: at }
            },
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn push(mut self, built: &mut Built, state: &State, access: OrdinaryAccess, session: &Session,
        sections: &BTreeMap<String, Vec<u8>>, game: &GameBindings, edition: Option<Edition>) -> Result<(), String> {
        let pathfinder = self.pathfinder;
        let mut values = Vec::new();
        let edition_key = ruleset::edition(sections)?;
        let map = state.current_map(session)?;
        if let Some(turn) = state.encounter.as_ref().and_then(|e| e.current())
            && self.tokens.iter().any(|t| t.body == u64::from(turn.token))
        {
            if pathfinder {
                values.push(value("Actions remaining", turn.actions));
            } else if map.sheet(isocosm_core::TokenId(turn.token)).is_some() {
                let left = fight::left(&edition_key, state, &map, u64::from(turn.token));
                values.push(value("Movement left", format!("{left} ft")));
            }
        }
        if let Some(view) = fight::view(&edition_key, state, &map, session,
            |body| self.tokens.iter().any(|token| token.body == body))
        {
            values.push(value(FIGHT_VALUE, serde_json::to_string(&view).map_err(|e| e.to_string())?));
        }
        if let Some(result) = last_strike(state, &self.tokens, access) {
            values.push(value("Last Strike", result));
        }
        let board = EncounterBoard {
            site: self.site,
            cells_per_square: self.spacing,
            tokens: self.tokens,
            cells: self
                .cells
                .into_iter()
                .map(|(at, stride)| BoardCell { at, stride })
                .collect(),
        };
        values.push(value(
            VALUE,
            serde_json::to_string(&board).map_err(|e| e.to_string())?,
        ));
        let layer = super::board_hunks::layer(&board, session, sections, game, access);
        if let Some(layer) = &layer {
            values.push(value(isocosm_core::encounter_board::HUNK_VALUE,
                serde_json::to_string(layer).map_err(|e| e.to_string())?));
        }
        if edition == Some(Edition::Srd5e) {
            super::edition_controls::casts(&board, layer.as_ref(), state, session, access,
                &mut self.actions, &mut self.acts, &mut values)?;
        }
        built.push(
            Item {
                id: format!("encounter-board:{}", self.site),
                card: card("Encounter board", values, &[BADGE]),
                actions: self.actions,
            },
            self.acts,
        );
        Ok(())
    }
}

fn last_strike(state: &State, tokens: &[BoardToken], access: OrdinaryAccess) -> Option<String> {
    use isocosm_system::pf2e::play::Degree::{CriticalFailure, CriticalSuccess, Failure, Success};

    state.encounter.as_ref()?;
    let mut entries = state.log.iter().rev().take_while(|entry| {
        !matches!(entry.action, Action::StartEncounter | Action::StartEncounterAt { .. } | Action::EndEncounter)
    });
    entries.find_map(|entry| {
        let (actor, target) = match entry.action {
            Action::Attack { actor, target }
            | Action::RuleAttack { actor, target }
            | Action::Strike { actor, target, .. }
            | Action::Dnd(crate::ruleset::Deed::Strike { actor, target, .. }) => (actor, target),
            _ => return None,
        };
        if access.seat != Seat::Dm && !access.subject.is_some_and(|eye| eye.0 == actor || eye.0 == target) {
            return None;
        }
        let attacker = tokens.iter().find(|t| t.body == actor)?;
        let defender = tokens.iter().find(|t| t.body == target)?;
        let (_, name) = entry.note.split(';').next()?.rsplit_once(": ")?;
        let degree = [CriticalFailure, Failure, Success, CriticalSuccess]
            .into_iter().map(|degree| degree.name()).chain(["miss", "hit", "critical hit"])
            .find(|degree| *degree == name)?;
        let roll = entry.rolls.first()?;
        let mut result = format!("{} → {} · {} (roll {})", attacker.name, defender.name, degree, roll.total);
        if let Some(damage) = entry.rolls.get(1) {
            result.push_str(&format!(" · {} damage rolled", damage.total));
        }
        Some(result)
    })
}

pub(super) fn append(
    built: &mut Built,
    cx: &Cx,
    session: &Session,
    sections: &BTreeMap<String, Vec<u8>>,
    game: &GameBindings,
) -> Result<(), String> {
    let edition_name = ruleset::edition(sections)?;
    let edition = Edition::from_pack(&edition_name);
    let state = State::read(sections)?.unwrap_or_else(|| State::new(session.sim.genesis().seed));
    if edition.is_none() && (edition_name != ars::SYSTEM || state.encounter.is_none()) {
        return Ok(());
    }
    let pathfinder = edition == Some(Edition::Pf2e);
    let access = cx.cut.access;
    let player = access.seat == Seat::Player;
    let active = state.encounter.as_ref().and_then(|e| e.current());
    let acting = active.map(|turn| u64::from(turn.token))
        .filter(|body| player && session.sim.plays_body(access.participant.0, *body));
    let observer = acting.or(access.subject.map(|body| body.0));
    let here = observer
        .and_then(|id| session.sim.state().population.get(id))
        .and_then(|body| body.resident_site());
    let mut sites = BTreeMap::<u64, Vec<&PositionBinding>>::new();
    for position in game.positions().values() {
        let site = position.placement.site;
        if cx.cut.visible.sites.contains(&site)
            && cx.cut.visible.shows(position.entity)
            && (!player || here == Some(site))
        {
            sites.entry(site).or_default().push(position);
        }
    }
    let mut residents = BTreeMap::<u64, Vec<BoardToken>>::new();
    if !pathfinder && access.seat == Seat::Dm {
        for id in state.sheets.keys().map(|id| u64::from(id.0)) {
            let Some(p) = session.sim.state().spatial_poses.get(&id) else {continue};
            let Some(body) = session.sim.state().population.get(id) else {continue};
            if body.resident_site() != Some(p.site) || body.arrived != p.arrived
                || body.patch.is_none() || !cx.cut.visible.sites.contains(&p.site)
                || !cx.cut.visible.shows(id) {continue}
            sites.entry(p.site).or_default();
            residents.entry(p.site).or_default().push(BoardToken {
                body: id, at: p.pose.at, active: false,
                name: session.sim.name_of(id).map_or_else(||format!("Character {id}"),str::to_owned),
            });
        }
    }
    let encounter_sites = if pathfinder && access.seat == Seat::Dm {
        super::encounter_roster::available(&state, session)?
    } else {
        BTreeMap::new()
    };
    let marked = game.positions().values().any(|p| p.spatial.is_some());
    for (site, positions) in sites {
        let eye = if player && marked {
            let Some(observer) = observer else { continue };
            match eye::current(session, game, observer, site) {
                Ok(eye) => Some(eye),
                Err(_) => continue,
            }
        } else {
            None
        };
        let mut board = Board {
            pathfinder,
            site,
            spacing: if pathfinder { state.cells_per_square.unwrap_or(1) }
                else { ruleset::world::lattice(&state,session,site,edition.unwrap_or(Edition::Srd5e)).cells_per_square },
            cells: BTreeMap::new(),
            tokens: Vec::new(),
            actions: Vec::new(),
            acts: Vec::new(),
        };
        for p in &positions {
            let Ok(at) = p.current(session) else { continue };
            if Some(p.entity) != observer
                && eye
                    .as_ref()
                    .is_some_and(|eye| !eye.sees(at, Some(p.placement.patch)).unwrap_or(false))
            {
                continue;
            }
            board.tokens.push(BoardToken {
                body: p.entity,
                name: session.sim.name_of(p.entity).map(str::trim)
                    .filter(|name| !name.is_empty()).unwrap_or(&p.placement.character).to_owned(),
                at,
                active: active.is_some_and(|t| u64::from(t.token) == p.entity),
            });
            board.cells.insert(at, None);
        }
        for token in residents.remove(&site).unwrap_or_default() {
            if !board.tokens.iter().any(|t| t.body == token.body) {
                board.cells.insert(token.at, None);
                board.tokens.push(token);
            }
        }
        if board.tokens.is_empty() {
            continue;
        }
        if encounter_sites.contains_key(&site) {
            let (advertised, edit) = super::encounter_roster::review_action(site, state.encounter.is_some());
            board.actions.push(advertised);
            board.acts.push(edit);
        }
        let active_id = board.tokens.iter().find(|t| t.active).map(|t| t.body);
        let origin = if player {
            observer
        } else {
            active_id.or_else(|| board.tokens.first().map(|t| t.body))
        };
        if let Some(p) = positions.iter().find(|p| Some(p.entity) == origin)
            && let Some(ground) = play::ground(session, p)
        {
            if !player || eye.is_some() {
                let [x, _, z] = p.placement.at;
                let window = if pathfinder { 5 } else { 6 };
                for dx in -window..=window {
                    for dz in -window..=window {
                        let Some(x) = x.checked_add(dx * i64::from(board.spacing)) else {
                            continue;
                        };
                        let Some(z) = z.checked_add(dz * i64::from(board.spacing)) else {
                            continue;
                        };
                        if let Some(at) = ground.landing(x, z)
                            && eye
                                .as_ref()
                                .is_none_or(|eye| eye.sees(at, None).unwrap_or(false))
                        {
                            board.cells.entry(at).or_default();
                        }
                    }
                }
            }
        }
        if active.is_some()
            && let Some(actor) = active_id
            && state.pending.is_none()
            && let control = ruleset::controls(session, access, actor)
            && (control || access.seat == Seat::Dm)
        {
            board.offer("vtt.end-turn", "End turn", "Pass to the next in initiative order.", Action::EndTurn(actor));
            let token = ruleset::token(actor)?;
            let map = state.current_map(session)?;
            let gm = access.seat == Seat::Dm;
            let ruled = state.cells_per_square.is_none();
            let sighted = !player || eye.is_some();
            if let Some(p) = positions.iter().find(|p| control && p.entity == actor) {
                let turn = offers::TurnAt { state: &state, session, sections, access, game, eye: eye.as_ref(),
                    map: &map, p, actor, token, gm, ruled, sighted };
                if pathfinder {
                    if active.is_some_and(|turn| turn.actions > 0) {
                        offers::pathfinder(&mut board, &turn);
                    }
                } else {
                    offers::others(&mut board, &turn, &edition_name);
                }
            }
        }
        board.push(built, &state, access, session, sections, game, edition)?;
    }
    if pathfinder && access.seat == Seat::Dm {
        super::encounter_roster::append(built, cx, session, &encounter_sites, state.encounter.is_some());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmograph_overlay::{EntityHandle, ParticipantHandle};
    use isocosm_core::RollRecord;
    use isocosm_system::pf2e::play::Encounter;

    #[test]
    fn last_strike_uses_only_this_encounter_and_disclosed_participants() {
        let mut state = State::new(3);
        state.encounter = Some(Encounter { round: 1, current: 0, order: vec![] });
        let tokens = [(18, "Arden"), (19, "Brisa")].map(|(body, name)| BoardToken {
            body, name: name.into(), at: [0; 3], active: body == 18,
        });
        let mut access = OrdinaryAccess {
            participant: ParticipantHandle(17), seat: Seat::Player, subject: Some(EntityHandle(18)),
        };
        let roll = |total| RollRecord { by: String::new(), expr: String::new(), dice: vec![], total };
        let strike = ruleset::Log {
            by: 17, tick: 5, action: Action::RuleAttack { actor: 18, target: 19 },
            note: "Character 18 Strikes 19 with Shortbow: success; private GM details".into(),
            rolls: vec![roll(23), roll(7)],
        };
        state.log.push(strike.clone());
        assert_eq!(last_strike(&state, &tokens, access).as_deref(), Some("Arden → Brisa · success (roll 23) · 7 damage rolled"));
        assert_eq!(last_strike(&state, &tokens[..1], access), None);
        access.subject = Some(EntityHandle(20));
        assert_eq!(last_strike(&state, &tokens, access), None);
        access.seat = Seat::Dm;
        assert!(last_strike(&state, &tokens, access).is_some());
        state.log.push(ruleset::Log { action: Action::StartEncounter, ..strike });
        assert_eq!(last_strike(&state, &tokens, access), None);
    }
}
