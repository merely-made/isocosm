//! Healing (case 1050): Battle Medicine as one encounter action; Treat
//! Wounds (10 minutes) and rest (8 hours) begun at the table and completed
//! once the table's consented native downtime has passed.

use super::*;
use isocosm_system::pf2e::play::{Activity, Immunity, medicine_dice};

const TOOLKIT: &str = "healers-toolkit";
/// The trained DC Player Core sets for Treat Wounds and Battle Medicine.
const MEDICINE_DC: i64 = 15;

fn toolkit(state: &State, id: TokenId) -> Result<(), String> {
    let wanted = format!("{ITEM}{TOOLKIT}");
    state.inventories.get(&id).is_some_and(|inv| inv.items.values().any(|i| i.template == wanted))
        .then_some(()).ok_or_else(|| "needs a healer's toolkit".into())
}

fn same_site(session: &Session, healer: u64, patient: u64) -> Result<(), String> {
    if healer == patient { return Ok(()); }
    let resident = |id| session.sim.state().population.get(id)
        .filter(|body| body.alive).and_then(|body| body.resident_site());
    let site = resident(healer);
    if site.is_none() || site != resident(patient) {
        return Err("the healer and patient must be at the same native site".into());
    }
    Ok(())
}

fn immune(state: &State, kind: &str, healer: TokenId, target: TokenId, now: ElapsedClock) -> Result<(), String> {
    match state.immunities.iter().find(|i| i.kind == kind && i.healer == healer.0 && i.target == target.0 && now.remaining_microseconds(i.until, i.until_microseconds) > 0) {
        Some(i) => Err(format!("character {} cannot benefit from this {kind} for another {} seconds", target.0, now.remaining_microseconds(i.until, i.until_microseconds).div_ceil(1_000_000))),
        None => Ok(()),
    }
}

/// Restore Hit Points: a dying creature stops dying (wounded rises), and
/// one with Hit Points again wakes.
fn restore(map: &mut MapDocument, r: &records::Records, build: &Build, id: TokenId, amount: i64) -> Result<String, String> {
    let max = pf2e::derive::derive(r, build).hp_max;
    let sheet = map.sheets.get_mut(&id).ok_or("no sheet")?;
    if sheet.int("dead").unwrap_or(0) > 0 {
        return Err("the dead are not healed by Medicine".into());
    }
    let hp = (sheet.int("hp_current").unwrap_or(0) + amount).min(max);
    sheet.set_int("hp_current", hp);
    let mut note = format!("{amount} HP restored, {hp} / {max}");
    if hp > 0 {
        if sheet.int("dying").unwrap_or(0) > 0 {
            sheet.set_int("dying", 0);
            sheet.set_int("wounded", sheet.int("wounded").unwrap_or(0) + 1);
            note.push_str("; no longer dying, wounded rises");
        }
        sheet.set_int("unconscious", 0);
    }
    Ok(note)
}

/// A Medicine check at DC 15 and its healing or harm.
fn medicine(state: &mut State, map: &mut MapDocument, session: &mut Session, healer: TokenId, target: TokenId,
    rolls: &mut Vec<RollRecord>) -> Result<(String, Degree), String> {
    let hb = build(state, healer)?;
    if !hb.trained("medicine") {
        return Err("needs training in Medicine".into());
    }
    let modifier = rules::skill(&hb, &gear(state, healer), "medicine");
    let (die, face) = d20(state)?;
    let result = rules::degree(die + modifier, MEDICINE_DC, face);
    rolls.push(RollRecord { by: format!("{} Medicine", healer.0), expr: format!("1d20{modifier:+} vs DC {MEDICINE_DC}"),
        dice: vec![face], total: (die + modifier) as i32 });
    let (dice, heals) = medicine_dice(result);
    if dice == "0" {
        return Ok((format!("{}: no effect", result.name()), result));
    }
    let (amount, faces) = isocosm_core::roll(dice, &mut state.rng).ok_or("healing dice")?;
    rolls.push(RollRecord { by: format!("{} {}", healer.0, if heals { "healing" } else { "harm" }),
        expr: dice.into(), dice: faces, total: amount });
    let note = if heals {
        restore(map, records::builtin(), &build(state, target)?, target, i64::from(amount))?
    } else {
        hurt(state, map, session, target, i64::from(amount), false)?
    };
    Ok((format!("{}: {note}", result.name()), result))
}

pub(super) fn battle_medicine(state: &mut State, map: &mut MapDocument, session: &mut Session,
    sections: &BTreeMap<String, Vec<u8>>, access: OrdinaryAccess, actor: u64, target: u64,
    rolls: &mut Vec<RollRecord>) -> Result<String, String> {
    let a = frame::authorize(session, access, actor)?;
    let t = token(target)?;
    if down(map, a) {
        return Err("this character cannot act".into());
    }
    if !build(state, a)?.feats.iter().any(|f| f == "battle-medicine") {
        return Err("needs the Battle Medicine feat".into());
    }
    toolkit(state, a)?;
    let now = elapsed_clock(session, Some(state))?;
    same_site(session, actor, target)?;
    immune(state, "Battle Medicine", a, t, now)?;
    let adjacent = match state.cells_per_square {
        Some(scale) if a != t => {
            let feet = combat::feet(frame::point(session, sections, actor)?, frame::point(session, sections, target)?, scale);
            if feet > 5 {
                return Err(format!("{feet} feet away; Battle Medicine needs an adjacent creature"));
            }
            format!("adjacent, {feet} feet")
        },
        Some(_) => "on yourself".into(),
        None if a == t => "on yourself".into(),
        None => {
            gm(access)?;
            "GM ruled the creature adjacent".into()
        },
    };
    if state.encounter.as_ref().is_some_and(|e| e.turn(a.0).is_some()) {
        spend(state, a, 1)?;
    }
    let (note, _) = medicine(state, map, session, a, t, rolls)?;
    let (until, until_microseconds) = now.after_seconds(86_400)?;
    state.immunities.push(Immunity { kind: "Battle Medicine".into(), healer: a.0, target: t.0,
        until, until_microseconds });
    Ok(format!("Character {actor} uses Battle Medicine on {target} ({adjacent}): {note}"))
}

pub(super) fn begin(state: &mut State, map: &MapDocument, session: &Session, access: OrdinaryAccess,
    actor: u64, target: u64, kind: &str) -> Result<String, String> {
    let a = frame::authorize(session, access, actor)?;
    let t = token(target)?;
    if participating(state, a) || participating(state, t) {
        return Err("Treat Wounds and rest require characters outside initiative".into());
    }
    if state.activities.iter().any(|x| x.actor == a.0) {
        return Err("this character is already busy".into());
    }
    let now = elapsed_clock(session, Some(state))?;
    let seconds = match kind {
        "treat-wounds" => {
            if !build(state, a)?.trained("medicine") {
                return Err("needs training in Medicine".into());
            }
            same_site(session, actor, target)?;
            toolkit(state, a)?;
            immune(state, "Treat Wounds", a, t, now)?;
            600
        },
        "rest" if a == t && !down(map, a) => 8 * 3600,
        "rest" => return Err("a character rests for themselves".into()),
        _ => return Err("unknown activity".into()),
    };
    let (until, until_microseconds) = now.after_seconds(seconds)?;
    state.activities.push(Activity { kind: kind.into(), actor: a.0, target: t.0, until, until_microseconds });
    Ok(format!("Character {actor} begins {} for {target}; takes {seconds} seconds",
        if kind == "rest" { "8 hours' rest" } else { "Treat Wounds (10 minutes)" }))
}

pub(super) fn complete(state: &mut State, map: &mut MapDocument, session: &mut Session, access: OrdinaryAccess,
    actor: u64, rolls: &mut Vec<RollRecord>) -> Result<String, String> {
    let a = frame::authorize(session, access, actor)?;
    let now = elapsed_clock(session, Some(state))?;
    let index = state.activities.iter().position(|x| x.actor == a.0).ok_or("no activity is under way")?;
    let activity = state.activities[index].clone();
    if participating(state, a) || participating(state, TokenId(activity.target)) {
        return Err("the activity completes outside initiative".into());
    }
    let remaining = now.remaining_microseconds(activity.until, activity.until_microseconds);
    if remaining > 0 {
        return Err(format!("{} seconds remain in this activity", remaining.div_ceil(1_000_000)));
    }
    state.activities.remove(index);
    let t = TokenId(activity.target);
    if activity.kind == "rest" {
        let b = build(state, t)?;
        let per = b.modifier("con").max(1) * rules::LEVEL;
        let amount = if b.feats.iter().any(|f| f == "fast-recovery") { per * 2 } else { per };
        let note = restore(map, records::builtin(), &b, t, amount)?;
        return Ok(format!("Character {actor} rests 8 hours: {note}"));
    }
    same_site(session, actor, u64::from(t.0))?;
    let (note, result) = medicine(state, map, session, a, t, rolls)?;
    if result >= Degree::Success {
        map.sheets.get_mut(&t).ok_or("no sheet")?.set_int("wounded", 0);
    }
    let (until, until_microseconds) = now.after_seconds(3600)?;
    state.immunities.push(Immunity { kind: "Treat Wounds".into(), healer: a.0, target: t.0,
        until, until_microseconds });
    Ok(format!("Character {actor} Treats {}'s Wounds: {note}{}", t.0,
        if result >= Degree::Success { "; wounded removed" } else { "" }))
}
