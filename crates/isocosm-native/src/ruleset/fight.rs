use super::{Action, State, character_name, controls, dnd, frame, initiative, pathfinder};
use cosmograph::Session;
use cosmograph_overlay::{EntityHandle, Intent, OrdinaryAccess, PlaceHandle, Seat, Tick, WorldPoint,
    vtt::{Cell, TableAct, TableActKind, TableBatch, VttIntent, VttIntentEnvelope}};
use isocosm_core::{MapDocument, RollRecord, SheetData, TokenId, table_sheet::{FightTurn, FightView}};
use isocosm_system::{ars, pf2e, pf2e::play::{Encounter, Turn}};
use std::collections::BTreeMap;

pub(crate) const ARS_PACE_FEET: i64 = 30;
pub(crate) const ARS_WEAPON_INITIATIVE: &str = "ars:weapon_initiative";
pub(crate) const ARS_BURDEN: &str = "ars:burden";
const DICE_LENGTH: usize = 40;

type Sections = BTreeMap<String, Vec<u8>>;
type Outcome = (String, Vec<RollRecord>);

pub(crate) fn down(edition: &str, sheet: &SheetData) -> bool {
    if edition == pf2e::SYSTEM {
        ["unconscious", "dying", "dead"].iter().any(|key| sheet.int(key).unwrap_or(0) > 0)
    } else if edition == ars::SYSTEM {
        sheet.int("ars:dead").unwrap_or(0) > 0
    } else {
        dnd::down(sheet)
    }
}

pub(crate) fn speed_feet(edition: &str, sheet: &SheetData) -> i64 {
    if edition == ars::SYSTEM { ARS_PACE_FEET } else { dnd::speed_feet(sheet) }
}

pub(crate) fn moved(state: &State, actor: u64) -> u64 {
    state.encounter.as_ref().and_then(|e| e.turn(actor as u32)).map_or(0, |turn| turn.moved)
}

pub(crate) fn left(edition: &str, state: &State, map: &MapDocument, actor: u64) -> u64 {
    let Ok(id) = super::token(actor) else { return 0 };
    if edition != ars::SYSTEM && edition != pf2e::SYSTEM {
        return dnd::movement_left(state, map, id);
    }
    let pace = map.sheet(id).map_or(0, |sheet| speed_feet(edition, sheet));
    u64::try_from(pace).unwrap_or(0).saturating_sub(moved(state, actor))
}

pub(crate) fn view(edition: &str, state: &State, map: &MapDocument, session: &Session,
    shows: impl Fn(u64) -> bool) -> Option<FightView> {
    let encounter = state.encounter.as_ref()?;
    let order = encounter.order.iter().filter(|turn| shows(u64::from(turn.token))).map(|turn| {
        let body = u64::from(turn.token);
        let sheet = map.sheet(TokenId(turn.token));
        let left = if edition == pf2e::SYSTEM {
            format!("{} actions, reaction {}", turn.actions, if turn.reaction { "ready" } else { "spent" })
        } else if edition == ars::SYSTEM {
            format!("{} ft of movement", left(edition, state, map, body))
        } else {
            dnd::words(state, map, TokenId(turn.token))
        };
        FightTurn {
            body,
            name: character_name(session, body),
            score: turn.initiative,
            left,
            down: sheet.is_some_and(|sheet| down(edition, sheet))
                || session.sim.state().population.get(body).is_none_or(|b| !b.alive),
        }
    }).collect();
    let turn = encounter.current().map(|turn| u64::from(turn.token)).filter(|body| shows(*body));
    Some(FightView { round: encounter.round, turn, order })
}

fn stress_die(state: &mut State) -> (i64, Vec<u16>, bool) {
    let mut dice = Vec::new();
    let mut factor = 1i64;
    let mut botch = false;
    loop {
        let face = state.rng.die(10) as u16;
        dice.push(face);
        match face {
            1 if factor < 1 << 8 => factor *= 2,
            10 if factor == 1 => {
                let check = state.rng.die(10) as u16;
                dice.push(check);
                botch = check == 10;
                return (0, dice, botch);
            },
            face => return (i64::from(face % 10) * factor, dice, botch),
        }
    }
}

fn initiative_roll(edition: &str, state: &mut State, map: &MapDocument, id: TokenId, name: &str)
    -> Result<(i64, RollRecord), String> {
    let sheet = map.sheet(id).ok_or_else(|| format!("{name} needs a finished character sheet"))?;
    let (total, expr, dice) = if edition == ars::SYSTEM {
        let quickness = sheet.int(&ars::field("qik")).unwrap_or(0);
        let weapon = sheet.int(ARS_WEAPON_INITIATIVE).unwrap_or(0);
        let burden = sheet.int(ARS_BURDEN).unwrap_or(0);
        let bonus = quickness + weapon - burden;
        let (die, dice, botch) = stress_die(state);
        let total = if botch { 0 } else { die + bonus };
        (total, format!("stress die{bonus:+} (Quickness {quickness:+}, weapon {weapon:+}, burden {burden})"), dice)
    } else {
        let bonus = dnd::modifier(sheet.int("dex").unwrap_or(10));
        let face = state.rng.die(20) as u16;
        (i64::from(face) + bonus, format!("1d20{bonus:+}"), vec![face])
    };
    let roll = RollRecord {
        by: format!("{name} initiative"),
        expr,
        dice,
        total: i32::try_from(total).map_err(|_| "initiative overflow")?,
    };
    Ok((total, roll))
}

fn fresh(edition: &str, map: &MapDocument, turn: &Turn) -> Turn {
    let id = TokenId(turn.token);
    let able = !map.sheet(id).is_some_and(|sheet| down(edition, sheet))
        && (edition == ars::SYSTEM || dnd::incapacitated(map, id).is_none());
    Turn { actions: u8::from(able), reaction: able, attacks: 0, shield_raised: false, moved: 0, ..turn.clone() }
}

fn begin_turn(edition: &str, state: &mut State, map: &MapDocument, session: &Session) -> Result<String, String> {
    let encounter = state.encounter.as_mut().ok_or("no fight is running")?;
    let current = encounter.current;
    let turn = encounter.order.get_mut(current).ok_or("nobody is in the fight")?;
    *turn = fresh(edition, map, turn);
    let (round, token) = (encounter.round, turn.token);
    if edition != ars::SYSTEM {
        dnd::begin_turn(state, TokenId(token));
    }
    Ok(format!("round {round}, {}'s turn", character_name(session, u64::from(token))))
}

#[allow(clippy::too_many_arguments)]
fn start(edition: &str, state: &mut State, map: &MapDocument, session: &Session, site: u64,
    bodies: &[u64], joining: bool) -> Result<Outcome, String> {
    if joining && state.encounter.is_none() {
        return Err("there is no fight to join".into());
    }
    if !joining && state.encounter.is_some() {
        return Err("a fight is already running".into());
    }
    if bodies.is_empty() {
        return Err("choose at least one character".into());
    }
    let sites = pathfinder::play::encounter_sites(map, session);
    let here = sites.get(&site).ok_or("nobody with a character sheet is standing there")?;
    let unique: std::collections::BTreeSet<u64> = bodies.iter().copied().collect();
    let mut order = Vec::new();
    let mut rolls = Vec::new();
    for body in unique {
        let name = character_name(session, body);
        if !here.contains(&body) {
            return Err(format!("{name} is not standing there with a character sheet"));
        }
        let id = super::token(body)?;
        let (initiative, roll) = initiative_roll(edition, state, map, id, &name)?;
        rolls.push(roll);
        order.push(Turn {
            token: id.0,
            initiative,
            actions: 1,
            reaction: true,
            attacks: 0,
            shield_raised: false,
            moved: 0,
        });
    }
    let note = if let Some(encounter) = state.encounter.as_mut() {
        initiative::join(encounter, order)?;
        "Newcomers joined the fight".to_owned()
    } else {
        order.sort_by(initiative::compare);
        state.encounter = Some(Encounter { round: 1, current: 0, order });
        format!("A fight begins: {}", begin_turn(edition, state, map, session)?)
    };
    Ok((note, rolls))
}

pub(crate) fn holds(state: Option<&State>, body: u64) -> bool {
    let encounter = state.and_then(|state| state.encounter.as_ref());
    u32::try_from(body).is_ok_and(|token| encounter.is_some_and(|e| e.turn(token).is_some()))
}

fn gm(access: OrdinaryAccess) -> Result<(), String> {
    frame::dm(access).map_err(|_| "this needs a GM".into())
}

pub(crate) fn move_body(session: &mut Session, sections: &mut Sections, access: OrdinaryAccess, actor: u64,
    site: u64, to: [i64; 3]) -> Result<String, String> {
    let game = sections.get(crate::MODE).cloned().unwrap_or_default();
    let held_by_another = access.seat == Seat::Dm
        && crate::native::seat_controls(session, access, actor).is_err();
    let (moved, next) = if held_by_another {
        let input = crate::native::MoveCharacter { body: actor, at: Some(to), ..Default::default() };
        crate::native::move_character(session, game, access, &input)?
    } else {
        let at = to.map(|v| i32::try_from(v).unwrap_or(i32::MAX));
        let envelope = VttIntentEnvelope {
            tick: Tick(session.sim.state().tick),
            participant: access.participant,
            intent: Intent::Game(VttIntent::Table(TableBatch { acts: vec![TableAct {
                actor: EntityHandle(actor),
                kind: TableActKind::Move { to: Cell { site: PlaceHandle(site), at: WorldPoint(at) } },
            }] })),
        };
        crate::native::submit_table(session, game, access, &envelope)?
    };
    sections.insert(crate::MODE.into(), next);
    Ok(moved)
}

#[allow(clippy::too_many_arguments)]
fn stride(edition: &str, state: &mut State, map: &MapDocument, session: &mut Session, sections: &mut Sections,
    access: OrdinaryAccess, actor: u64, to: [i64; 3], ruled: bool) -> Result<Outcome, String> {
    let id = frame::authorize(session, access, actor)?;
    let name = character_name(session, actor);
    if state.encounter.as_ref().and_then(|e| e.current()).map(|turn| turn.token) != Some(id.0) {
        return Err(format!("it is not {name}'s turn"));
    }
    let sheet = map.sheet(id).ok_or("no character sheet")?;
    if down(edition, sheet) {
        return Err(format!("{name} cannot move"));
    }
    let fantasy = edition != ars::SYSTEM;
    if fantasy
        && access.seat != Seat::Dm
        && let Some(condition) = dnd::immobile(map, id)
    {
        return Err(format!("{name} cannot move while {condition}"));
    }
    let crawling = fantasy && dnd::has(map, id, "prone");
    let from = pathfinder::play::position(sections, actor)?;
    let start = from.current(session)?;
    let used = moved(state, actor);
    let needed = match state.cells_per_square {
        Some(scale) if !ruled => dnd::feet(start, to, scale),
        None if ruled => {
            gm(access)?;
            0
        },
        _ => return Err("that move is not offered on this table".into()),
    };
    let cost = if crawling { needed.saturating_mul(2) } else { needed };
    let remaining = left(edition, state, map, actor);
    if cost > remaining && !(fantasy && access.seat == Seat::Dm) {
        return Err(format!("that is {cost} feet and {name} has {remaining} left"));
    }
    let game = crate::native::GameBindings::decode(sections.get(crate::MODE).map_or(&[], Vec::as_slice))?;
    if game.blocked(from.placement.site, start, to) {
        return Err("a closed passage blocks that move".into());
    }
    move_body(session, sections, access, actor, from.placement.site, to)?;
    if let Some(encounter) = state.encounter.as_mut() {
        let current = encounter.current;
        encounter.order[current].moved = used.saturating_add(cost);
    }
    let verb = if crawling { "crawls" } else { "moves" };
    Ok((format!("{name} {verb} {needed} feet"), Vec::new()))
}

fn end_turn(edition: &str, state: &mut State, map: &mut MapDocument, session: &mut Session,
    sections: &mut Sections, access: OrdinaryAccess, actor: u64) -> Result<Outcome, String> {
    if access.seat != Seat::Dm && !controls(session, access, actor) {
        return Err("only its player or a GM may end this turn".into());
    }
    let name = character_name(session, actor);
    let id = super::token(actor)?;
    let mut rolls = Vec::new();
    let mut saved = String::new();
    if edition != ars::SYSTEM
        && dnd::current(state, id)
        && map.sheet(id).is_some_and(dnd::dying)
        && !state.turns.get(&id).is_some_and(|turn| turn.death_save)
    {
        let (note, rolled) = dnd::death_save(state, map, &name, id)?;
        saved = format!("{note}; ");
        rolls = rolled;
    }
    initiative::end_turn(id.0, state, map, session, sections)?;
    Ok((format!("{saved}{name} ends the turn; {}", begin_turn(edition, state, map, session)?), rolls))
}

fn roll_dice(state: &mut State, session: &Session, access: OrdinaryAccess, dice: &str) -> Result<Outcome, String> {
    let dice = dice.trim();
    if dice.len() > DICE_LENGTH {
        return Err("that is too long to roll".into());
    }
    let (total, faces) = isocosm_core::roll(dice, &mut state.rng)
        .ok_or("write dice like 2d6+3")?;
    let who = session.sim.played(access.participant.0).into_iter().next().map_or_else(
        || if access.seat == Seat::Dm { "The GM".to_owned() } else { "A player".to_owned() },
        |body| character_name(session, body),
    );
    let shown = faces.iter().map(u16::to_string).collect::<Vec<_>>().join(", ");
    let detail = if shown.is_empty() { String::new() } else { format!(" ({shown})") };
    Ok((
        format!("{who} rolls {dice}: {total}{detail}"),
        vec![RollRecord { by: who, expr: dice.into(), dice: faces, total }],
    ))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn apply(edition: &str, state: &mut State, map: &mut MapDocument, session: &mut Session,
    sections: &mut Sections, access: OrdinaryAccess, action: &Action, payload: &[u8])
    -> Result<Option<Outcome>, String> {
    if let Action::Roll { dice } = action {
        return roll_dice(state, session, access, dice).map(Some);
    }
    if edition == pf2e::SYSTEM {
        return Ok(None);
    }
    let outcome = match action {
        Action::StartEncounterAt { site, bodies } | Action::JoinEncounterAt { site, bodies } => {
            gm(access)?;
            let joining = matches!(action, Action::JoinEncounterAt { .. });
            start(edition, state, map, session, *site, bodies, joining)?
        },
        Action::EndEncounter => {
            gm(access)?;
            initiative::leave(state, session)?;
            state.turns.clear();
            ("The fight ends".to_owned(), Vec::new())
        },
        Action::EndTurn(actor) => end_turn(edition, state, map, session, sections, access, *actor)?,
        Action::Stride { actor, to } =>
            stride(edition, state, map, session, sections, access, *actor, *to, false)?,
        Action::RuleStride { actor, to } =>
            stride(edition, state, map, session, sections, access, *actor, *to, true)?,
        Action::Check { actor, skill } if edition != ars::SYSTEM =>
            dnd::check(state, map, session, access, *actor, skill, dnd::Lean::Normal)?,
        Action::Dnd(deed) if edition != ars::SYSTEM =>
            dnd::deed(state, map, session, sections, access, deed, payload)?,
        Action::CombatGear { actor, weapon_initiative, burden } if edition == ars::SYSTEM => {
            let id = frame::authorize(session, access, *actor)?;
            if !(-10..=20).contains(weapon_initiative) || !(0..=20).contains(burden) {
                return Err("one of those numbers is out of range".into());
            }
            let sheet = map.sheets.get_mut(&id).ok_or("finish the character first")?;
            sheet.set_int(ARS_WEAPON_INITIATIVE, *weapon_initiative);
            sheet.set_int(ARS_BURDEN, *burden);
            (format!("{} is ready to fight", character_name(session, *actor)), Vec::new())
        },
        _ => return Ok(None),
    };
    Ok(Some(outcome))
}
