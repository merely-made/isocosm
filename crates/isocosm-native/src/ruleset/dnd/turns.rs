use super::*;
use super::casting::cast;
use pf2e::play::Turn;

const MOST_ACTIONS: u8 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lean {
    #[default]
    Normal,
    Advantage,
    Disadvantage,
}

impl Lean {
    pub(crate) fn combine(self, advantage: bool, disadvantage: bool) -> Self {
        match (advantage || self == Self::Advantage, disadvantage || self == Self::Disadvantage) {
            (true, false) => Self::Advantage,
            (false, true) => Self::Disadvantage,
            _ => Self::Normal,
        }
    }

    pub(crate) fn d20(self, rng: &mut Rng) -> (u16, Vec<u16>) {
        let first = rng.die(20) as u16;
        if self == Self::Normal {
            return (first, vec![first]);
        }
        let second = rng.die(20) as u16;
        let kept = if self == Self::Advantage { first.max(second) } else { first.min(second) };
        (kept, vec![first, second])
    }

    pub(crate) fn expression(self, bonus: i64) -> String {
        match self {
            Self::Normal => format!("1d20{bonus:+}"),
            Self::Advantage => format!("2d20 keep higher{bonus:+}"),
            Self::Disadvantage => format!("2d20 keep lower{bonus:+}"),
        }
    }

    pub(crate) fn words(self, dice: &[u16]) -> String {
        let shown = dice.iter().map(u16::to_string).collect::<Vec<_>>().join(" and ");
        match self {
            Self::Normal => String::new(),
            Self::Advantage => format!(" (advantage: {shown})"),
            Self::Disadvantage => format!(" (disadvantage: {shown})"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TurnUse {
    pub bonus_spent: bool,
    pub dashes: u8,
    pub dodging: bool,
    pub disengaged: bool,
    pub death_save: bool,
    pub helper: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    Strike { actor: u64, target: u64, with: String, lean: Lean },
    Check { actor: u64, skill: String, lean: Lean },
    Save { actor: u64, ability: String, lean: Lean },
    DeathSave(u64),
    Dash(u64),
    Dodge(u64),
    Disengage(u64),
    Help { actor: u64, ally: u64 },
    Bonus(u64),
    StandUp(u64),
    ExtraAction(u64),
    Condition { actor: u64, condition: String, on: bool },
    Cast { actor: u64, spell: String, slot: u8 },
}

impl Deed {
    pub(crate) fn actor(&self) -> u64 {
        match self {
            Self::Strike { actor, .. }
            | Self::Check { actor, .. }
            | Self::Save { actor, .. }
            | Self::Help { actor, .. }
            | Self::Condition { actor, .. }
            | Self::Cast { actor, .. }
            | Self::DeathSave(actor)
            | Self::Dash(actor)
            | Self::Dodge(actor)
            | Self::Disengage(actor)
            | Self::Bonus(actor)
            | Self::StandUp(actor)
            | Self::ExtraAction(actor) => *actor,
        }
    }
}

pub(crate) fn combatant(state: &State, id: TokenId) -> Option<&Turn> {
    state.encounter.as_ref().and_then(|encounter| encounter.turn(id.0))
}

pub(crate) fn current(state: &State, id: TokenId) -> bool {
    state.encounter.as_ref().and_then(|encounter| encounter.current()).is_some_and(|turn| turn.token == id.0)
}

pub(super) fn turn_mut(state: &mut State, id: TokenId) -> Option<&mut Turn> {
    state.encounter.as_mut().and_then(|encounter| encounter.order.iter_mut().find(|turn| turn.token == id.0))
}

pub(crate) fn begin_turn(state: &mut State, id: TokenId) {
    for turn in state.turns.values_mut() {
        if turn.helper == Some(id.0) {
            turn.helper = None;
        }
    }
    let helper = state.turns.get(&id).and_then(|turn| turn.helper);
    state.turns.insert(id, TurnUse { helper, ..Default::default() });
}

fn own_turn(state: &State, access: OrdinaryAccess, id: TokenId, name: &str) -> Result<(), String> {
    if access.seat != Seat::Dm && !current(state, id) {
        return Err(format!("it is not {name}'s turn"));
    }
    Ok(())
}

pub(crate) fn spend_action(state: &mut State, access: OrdinaryAccess, id: TokenId, name: &str)
    -> Result<(), String> {
    if combatant(state, id).is_none() {
        return Ok(());
    }
    own_turn(state, access, id, name)?;
    let turn = turn_mut(state, id).ok_or("not in the fight")?;
    if turn.actions == 0 && access.seat != Seat::Dm {
        return Err(format!("{name} has already used their action this turn"));
    }
    turn.actions = turn.actions.saturating_sub(1);
    Ok(())
}

pub(crate) fn spend_attack(state: &mut State, access: OrdinaryAccess, id: TokenId, name: &str, attacks: u8)
    -> Result<(), String> {
    if let Some(turn) = turn_mut(state, id)
        && attacks > 1
        && turn.attacks > 0
    {
        turn.attacks -= 1;
        return Ok(());
    }
    let fresh = combatant(state, id).is_some_and(|turn| turn.actions > 0);
    spend_action(state, access, id, name)?;
    if fresh && let Some(turn) = turn_mut(state, id) {
        turn.attacks = attacks.saturating_sub(1);
    }
    Ok(())
}

pub(crate) fn spend_bonus(state: &mut State, access: OrdinaryAccess, id: TokenId, name: &str)
    -> Result<(), String> {
    if combatant(state, id).is_none() {
        return Ok(());
    }
    own_turn(state, access, id, name)?;
    let turn = state.turns.entry(id).or_default();
    if turn.bonus_spent && access.seat != Seat::Dm {
        return Err(format!("{name} has already used their bonus action this turn"));
    }
    turn.bonus_spent = true;
    Ok(())
}

pub(crate) fn spend_reaction(state: &mut State, access: OrdinaryAccess, id: TokenId, name: &str)
    -> Result<(), String> {
    let Some(turn) = turn_mut(state, id) else { return Ok(()) };
    if !turn.reaction && access.seat != Seat::Dm {
        return Err(format!("{name} has already used their reaction"));
    }
    turn.reaction = false;
    Ok(())
}

pub(crate) fn pace(state: &State, map: &MapDocument, id: TokenId) -> u64 {
    let Some(sheet) = map.sheet(id) else { return 0 };
    if immobile(map, id).is_some() {
        return 0;
    }
    let dashes = state.turns.get(&id).map_or(0, |turn| turn.dashes);
    u64::try_from(speed_feet(sheet)).unwrap_or(0).saturating_mul(1 + u64::from(dashes))
}

pub(crate) fn movement_left(state: &State, map: &MapDocument, id: TokenId) -> u64 {
    pace(state, map, id).saturating_sub(combatant(state, id).map_or(0, |turn| turn.moved))
}

pub(crate) fn words(state: &State, map: &MapDocument, id: TokenId) -> String {
    let mut out = Vec::new();
    let sheet = map.sheet(id);
    if let Some(turn) = combatant(state, id) {
        let used = state.turns.get(&id).cloned().unwrap_or_default();
        out.push(match turn.actions {
            0 if turn.attacks > 0 => format!("{} attacks left", turn.attacks),
            0 => "action used".to_owned(),
            1 => "action ready".to_owned(),
            more => format!("{more} actions ready"),
        });
        if turn.actions > 0 && turn.attacks > 0 {
            out.push(format!("{} attacks left", turn.attacks));
        }
        out.push(if used.bonus_spent { "bonus action used" } else { "bonus action ready" }.to_owned());
        out.push(if turn.reaction { "reaction ready" } else { "reaction used" }.to_owned());
        out.push(format!("{} ft of movement", movement_left(state, map, id)));
        for (on, word) in [(used.dodging, "dodging"), (used.disengaged, "disengaged"), (used.helper.is_some(), "helped")] {
            if on {
                out.push(word.to_owned());
            }
        }
    }
    if let Some(sheet) = sheet.filter(|sheet| character(sheet) && down(sheet)) {
        out.push(health_words(sheet));
    }
    out.extend(labels(map, id).into_iter().map(str::to_lowercase));
    out.join(", ")
}

pub(crate) fn health_words(sheet: &SheetData) -> String {
    if dead(sheet) {
        "dead".into()
    } else if stable(sheet) {
        "stable at 0 Hit Points".into()
    } else {
        let (passed, failed) = death_saves(sheet);
        format!("death saves: {passed} passed, {failed} failed")
    }
}

pub(crate) fn multiattack(monster: &Monster) -> u8 {
    let Some(action) = monster.actions.iter().find(|action| action.name == "Multiattack") else { return 1 };
    let text = action.desc.to_lowercase();
    if text.matches("makes ").count() + text.matches("make ").count() != 1 {
        return 1;
    }
    let Some(rest) = text.split_once("makes ").or_else(|| text.split_once("make ")).map(|(_, rest)| rest) else {
        return 1;
    };
    let Some((number, rest)) = rest.split_once(' ') else { return 1 };
    let count = ["two", "three", "four", "five", "six", "seven"].iter().position(|word| *word == number);
    let Some((between, after)) = rest.split_once("attacks") else { return 1 };
    let plain = between.split_whitespace().count() <= 1
        && (after.is_empty() || [".", ":", ",", " with"].iter().any(|end| after.starts_with(end)));
    match count {
        Some(index) if plain => index as u8 + 2,
        _ => 1,
    }
}

type Outcome = (String, Vec<RollRecord>);

fn acting(state: &State, map: &MapDocument, session: &Session, access: OrdinaryAccess, actor: u64)
    -> Result<(TokenId, String), String> {
    let id = frame::authorize(session, access, actor)?;
    let name = super::super::character_name(session, actor);
    if map.sheet(id).is_none_or(down) {
        return Err(format!("{name} cannot act"));
    }
    require_able(map, id, &name)?;
    if combatant(state, id).is_none() {
        return Err(format!("{name} is not in a fight"));
    }
    Ok((id, name))
}

pub(crate) fn check(state: &mut State, map: &MapDocument, session: &Session, access: OrdinaryAccess,
    actor: u64, skill: &str, lean: Lean) -> Result<Outcome, String> {
    let id = frame::authorize(session, access, actor)?;
    let sheet = map.sheet(id).ok_or("no character sheet")?;
    let name = super::super::character_name(session, actor);
    if down(sheet) {
        return Err(format!("{name} cannot act"));
    }
    let (label, bonus) = check_bonus(sheet, skill).ok_or("there is no such check")?;
    let helped = state.turns.get_mut(&id).and_then(|turn| turn.helper.take()).is_some();
    let lean = lean.combine(helped, check_disadvantage(map, id));
    let (die, dice) = lean.d20(&mut state.rng);
    let total = i64::from(die) + bonus;
    let words = lean.words(&dice);
    let roll = RollRecord {
        by: format!("{name} {label}"),
        expr: lean.expression(bonus),
        dice,
        total: i32::try_from(total).map_err(|_| "check overflow")?,
    };
    Ok((format!("{name} rolls a {label} check: {total}{words}"), vec![roll]))
}

fn save(state: &mut State, map: &MapDocument, session: &Session, access: OrdinaryAccess,
    actor: u64, ability: &str, lean: Lean) -> Result<Outcome, String> {
    let id = frame::authorize(session, access, actor)?;
    let sheet = map.sheet(id).ok_or("no character sheet")?;
    let name = super::super::character_name(session, actor);
    if dead(sheet) {
        return Err(format!("{name} is dead"));
    }
    let (label, bonus) = save_bonus(sheet, ability).ok_or("there is no such saving throw")?;
    if matches!(ability, "str" | "dex")
        && let Some(condition) = helpless(map, id)
    {
        return Ok((format!("{name} fails the {label} saving throw while {condition}"), Vec::new()));
    }
    let dexterity = ability == "dex";
    let lean = lean.combine(dexterity && dodging(state, map, id), dexterity && has(map, id, "restrained"));
    let (die, dice) = lean.d20(&mut state.rng);
    let total = i64::from(die) + bonus;
    let words = lean.words(&dice);
    let roll = RollRecord {
        by: format!("{name} {label} save"),
        expr: lean.expression(bonus),
        dice,
        total: i32::try_from(total).map_err(|_| "saving throw overflow")?,
    };
    Ok((format!("{name} rolls a {label} saving throw: {total}{words}"), vec![roll]))
}

pub(crate) fn death_save(state: &mut State, map: &mut MapDocument, name: &str, id: TokenId)
    -> Result<Outcome, String> {
    let die = state.rng.die(20) as u16;
    if combatant(state, id).is_some() {
        state.turns.entry(id).or_default().death_save = true;
    }
    let sheet = map.sheets.get_mut(&id).ok_or("no character sheet")?;
    let result = match die {
        20 => {
            sheet.set_int("hp_current", 1);
            settle(map, id);
            if current(state, id)
                && let Some(turn) = turn_mut(state, id)
            {
                turn.actions = 1;
                turn.reaction = true;
            }
            "a natural 20, and is back up with 1 Hit Point".to_owned()
        },
        1 => {
            if failed(sheet, 2) { "a natural 1, and dies".to_owned() }
            else { format!("a natural 1: two failures, {}", health_words(sheet)) }
        },
        10.. => {
            if succeeded(sheet) { format!("{die}, and is stable") }
            else { format!("{die}: a success, {}", health_words(sheet)) }
        },
        _ => {
            if failed(sheet, 1) { format!("{die}, and dies") }
            else { format!("{die}: a failure, {}", health_words(sheet)) }
        },
    };
    let roll = RollRecord {
        by: format!("{name} death save"),
        expr: "1d20".into(),
        dice: vec![die],
        total: i32::from(die),
    };
    Ok((format!("{name} rolls a death saving throw: {result}"), vec![roll]))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn deed(state: &mut State, map: &mut MapDocument, session: &mut Session,
    sections: &BTreeMap<String, Vec<u8>>, access: OrdinaryAccess, deed: &Deed, payload: &[u8])
    -> Result<Outcome, String> {
    let actor = deed.actor();
    let done = |note: String| -> Result<Outcome, String> { Ok((note, Vec::new())) };
    match deed {
        Deed::Strike { target, with, lean, .. } => {
            let ruled = state.cells_per_square.is_none();
            strike(state, map, session, sections, access, actor, *target, with, ruled, *lean, payload)
        },
        Deed::Check { skill, lean, .. } => check(state, map, session, access, actor, skill, *lean),
        Deed::Save { ability, lean, .. } => save(state, map, session, access, actor, ability, *lean),
        Deed::DeathSave(_) => {
            let id = frame::authorize(session, access, actor)?;
            let name = super::super::character_name(session, actor);
            if !map.sheet(id).is_some_and(dying) {
                return Err(format!("{name} has no death saving throw to make"));
            }
            if combatant(state, id).is_some() && access.seat != Seat::Dm {
                own_turn(state, access, id, &name)?;
                if state.turns.get(&id).is_some_and(|turn| turn.death_save) {
                    return Err(format!("{name} has already rolled a death saving throw this turn"));
                }
            }
            death_save(state, map, &name, id)
        },
        Deed::Dash(_) => {
            let (id, name) = acting(state, map, session, access, actor)?;
            spend_action(state, access, id, &name)?;
            let turn = state.turns.entry(id).or_default();
            turn.dashes = turn.dashes.saturating_add(1);
            done(format!("{name} dashes and has {} ft of movement left", movement_left(state, map, id)))
        },
        Deed::Dodge(_) => {
            let (id, name) = acting(state, map, session, access, actor)?;
            spend_action(state, access, id, &name)?;
            state.turns.entry(id).or_default().dodging = true;
            done(format!("{name} dodges; attacks against them have disadvantage until their next turn"))
        },
        Deed::Disengage(_) => {
            let (id, name) = acting(state, map, session, access, actor)?;
            spend_action(state, access, id, &name)?;
            state.turns.entry(id).or_default().disengaged = true;
            done(format!("{name} disengages; moving provokes no opportunity attacks this turn"))
        },
        Deed::Help { ally, .. } => {
            let (id, name) = acting(state, map, session, access, actor)?;
            let other = super::super::token(*ally)?;
            if other == id || combatant(state, other).is_none() {
                return Err("choose someone else in the fight to help".into());
            }
            spend_action(state, access, id, &name)?;
            state.turns.entry(other).or_default().helper = Some(id.0);
            done(format!(
                "{name} helps {}, who has advantage on their next attack or check",
                super::super::character_name(session, *ally)
            ))
        },
        Deed::Bonus(_) => {
            let (id, name) = acting(state, map, session, access, actor)?;
            spend_bonus(state, access, id, &name)?;
            done(format!("{name} uses a bonus action"))
        },
        Deed::StandUp(_) => {
            let (id, name) = acting(state, map, session, access, actor)?;
            own_turn(state, access, id, &name)?;
            if !has(map, id, "prone") {
                return Err(format!("{name} is not prone"));
            }
            let cost = u64::try_from(map.sheet(id).map_or(0, speed_feet)).unwrap_or(0) / 2;
            let left = movement_left(state, map, id);
            if access.seat != Seat::Dm && (left < cost || pace(state, map, id) == 0) {
                return Err(format!("standing takes {cost} feet of movement and {name} has {left} left"));
            }
            map.set_condition(id, "prone", 0);
            if let Some(turn) = turn_mut(state, id) {
                turn.moved = turn.moved.saturating_add(cost);
            }
            done(format!("{name} stands up"))
        },
        Deed::ExtraAction(_) => {
            frame::dm(access)?;
            let id = super::super::token(actor)?;
            let name = super::super::character_name(session, actor);
            let turn = turn_mut(state, id).ok_or_else(|| format!("{name} is not in a fight"))?;
            if turn.actions >= MOST_ACTIONS {
                return Err(format!("{name} already has {MOST_ACTIONS} actions"));
            }
            turn.actions += 1;
            done(format!("The GM gives {name} another action"))
        },
        Deed::Condition { condition, on, .. } => {
            let id = frame::edit(session, access, actor)?;
            if map.sheet(id).is_none() {
                return Err("make a character sheet first".into());
            }
            let (key, label) = CONDITIONS.iter().find(|(key, _)| key == condition)
                .ok_or("there is no such condition")?;
            map.set_condition(id, key, i64::from(*on));
            let name = super::super::character_name(session, actor);
            let word = label.to_lowercase();
            done(if *on { format!("{name} is {word}") } else { format!("{name} is no longer {word}") })
        },
        Deed::Cast { spell, slot, .. } => cast(state, map, session, access, actor, spell, *slot),
    }
}
