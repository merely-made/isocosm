// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Instantaneous 5e spells. Grants live on the edition sheet; spell rolls
//! use the edition stream, and impacts use the native world's section rules.

use super::*;
use cosmograph::{hunks::WorldEffect, schema::EditBy};
use isocosm_system::world_effects::{Emission, Instancing};

mod aim;
use aim::Site;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Spell {
    FireBolt,
    Shatter,
}

impl Spell {
    pub fn name(self) -> &'static str {
        match self {
            Self::FireBolt => "Fire Bolt",
            Self::Shatter => "Shatter",
        }
    }

    pub fn record(self) -> &'static str {
        match self {
            Self::FireBolt => "spells/fire-bolt",
            Self::Shatter => "spells/shatter",
        }
    }
}

/// A cell within an object, a point of origin, or a creature's identity.
/// A hit on a creature can never implicitly select the surface under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellTarget {
    Creature(u64),
    Object([i64; 3]),
    Point([i64; 3]),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub ability: String,
    #[serde(default)]
    pub attack_override: Option<i64>,
    #[serde(default)]
    pub dc_override: Option<i64>,
}

const INORGANIC: &str = "dnd5:inorganic";

pub fn inorganic(sheet: &SheetData) -> bool {
    sheet.fields.get(INORGANIC) == Some(&FieldValue::Bool(true))
}

pub(super) fn set_inorganic(sheet: &mut SheetData, value: bool) {
    if value {
        sheet
            .fields
            .insert(INORGANIC.into(), FieldValue::Bool(true));
    } else {
        sheet.fields.remove(INORGANIC);
    }
}

fn field(spell: Spell) -> String {
    format!("grant:{}", spell.record())
}

pub fn grant(sheet: &SheetData, spell: Spell) -> Option<Grant> {
    let FieldValue::Map(fields) = sheet.fields.get(&field(spell))? else {
        return None;
    };
    Some(Grant {
        ability: fields.get("ability")?.as_text()?.to_owned(),
        attack_override: fields.get("attack_override").and_then(FieldValue::as_int),
        dc_override: fields.get("dc_override").and_then(FieldValue::as_int),
    })
}

/// Live spell attack modifier and save DC. Overrides replace their own
/// value, not the underlying ability or the other derived value.
pub fn stats(sheet: &SheetData, grant: &Grant) -> Result<(i64, i64), String> {
    if !matches!(
        grant.ability.as_str(),
        "str" | "dex" | "con" | "int" | "wis" | "cha"
    ) {
        return Err("choose a 5e ability score".into());
    }
    let score = sheet
        .int(&grant.ability)
        .ok_or("casting ability is absent")?;
    let prof = sheet.int("prof").ok_or("proficiency is absent")?;
    let modifier = score.div_euclid(2) - 5;
    let base = modifier
        .checked_add(prof)
        .ok_or("casting modifier overflow")?;
    let attack = grant.attack_override.unwrap_or(base);
    let dc = match grant.dc_override {
        Some(dc) => dc,
        None => base.checked_add(8).ok_or("spell DC overflow")?,
    };
    for die in [1, 20] {
        i32::try_from(attack.checked_add(die).ok_or("spell attack overflow")?)
            .map_err(|_| "spell attack does not fit the roll log")?;
    }
    Ok((attack, dc))
}

pub(super) fn set_grant(
    sheet: &mut SheetData,
    spell: Spell,
    value: Option<&Grant>,
) -> Result<(), String> {
    let Some(value) = value else {
        sheet.fields.remove(&field(spell));
        return Ok(());
    };
    stats(sheet, value)?;
    let mut fields = BTreeMap::from([(
        "ability".to_owned(),
        FieldValue::Text(value.ability.clone()),
    )]);
    for (key, n) in [
        ("attack_override", value.attack_override),
        ("dc_override", value.dc_override),
    ] {
        if let Some(n) = n {
            fields.insert(key.to_owned(), FieldValue::Int(n));
        }
    }
    sheet.fields.insert(field(spell), FieldValue::Map(fields));
    Ok(())
}

fn d20(
    state: &mut State,
    rolls: &mut Vec<RollRecord>,
    by: String,
    bonus: i64,
    against: String,
    disadvantage: bool,
) -> Result<(u16, i64), String> {
    let mut dice = vec![state.rng.die(20) as u16];
    let mut die = dice[0];
    if disadvantage {
        dice.push(state.rng.die(20) as u16);
        die = die.min(dice[1]);
    }
    let total = bonus
        .checked_add(i64::from(die))
        .ok_or("roll total overflow")?;
    let expr = if disadvantage {
        "2d20 keep lower"
    } else {
        "1d20"
    };
    rolls.push(RollRecord {
        by,
        expr: format!("{expr} {bonus:+} vs {against}"),
        dice,
        total: i32::try_from(total).map_err(|_| "roll total exceeds log range")?,
    });
    Ok((die, total))
}

fn damage(
    state: &mut State,
    rolls: &mut Vec<RollRecord>,
    actor: u64,
    spell: Spell,
    expr: String,
) -> Result<u32, String> {
    let (total, dice) = isocosm_core::roll(&expr, &mut state.rng).ok_or("invalid spell damage")?;
    rolls.push(RollRecord {
        by: format!("{actor} {} damage", spell.name()),
        expr,
        dice,
        total,
    });
    u32::try_from(total).map_err(|_| "invalid damage total".into())
}

pub(super) fn cast(
    state: &mut State,
    map: &mut MapDocument,
    session: &mut Session,
    sections: &BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    (actor, spell, target, rank): (u64, Spell, SpellTarget, u8),
) -> Result<(String, Vec<RollRecord>), String> {
    let id = frame::authorize(session, access, actor)?;
    let sheet = map.sheet(id).ok_or("caster has no 5e sheet")?;
    let grant = grant(sheet, spell).ok_or("spell has not been granted")?;
    let (attack, dc) = stats(sheet, &grant)?;
    if sheet.int("hp_current").unwrap_or(0) <= 0 {
        return Err("caster cannot act".into());
    }
    for key in ["can_speak", "can_manipulate", "material_or_focus"] {
        if key == "material_or_focus" && spell == Spell::FireBolt {
            continue;
        }
        if sheet.fields.get(key) != Some(&FieldValue::Bool(true)) {
            return Err(format!("casting requirement unavailable: {key}"));
        }
    }
    let site = Site::new(session, sections, state, actor)?;
    let mut rolls = Vec::new();
    let mut note = format!("{actor} cast {}", spell.name());
    let mut flammable = false;
    let (to, amount) = match (spell, target, rank) {
        (Spell::FireBolt, SpellTarget::Creature(_) | SpellTarget::Object(_), 0) => {
            let (to, ac, victim) = match target {
                SpellTarget::Creature(target) => {
                    let victim = token(target)?;
                    let ac = map
                        .sheet(victim)
                        .and_then(|s| s.int("ac"))
                        .ok_or("target has no 5e armor class")?;
                    let to = site.creature(session, sections, target)?;
                    site.check(session, to, 120)?;
                    note.push_str(&format!(" at creature {target}"));
                    (to, ac, Some(victim))
                },
                SpellTarget::Object(at) => {
                    let (ac, burns) = site.object(session, at)?;
                    flammable = burns;
                    note.push_str(&format!(" at object {at:?}"));
                    (at, ac, None)
                },
                SpellTarget::Point(_) => unreachable!(),
            };
            let (die, total) = d20(
                state,
                &mut rolls,
                format!("{actor} Fire Bolt attack"),
                attack,
                format!("AC {ac}"),
                false,
            )?;
            if die == 1 || (die != 20 && total < ac) {
                return Ok((format!("{note}: missed"), rolls));
            }
            let level = sheet.int("level").ok_or("caster has no level")?;
            let count = 1 + [5, 11, 17].into_iter().filter(|&n| level >= n).count();
            let dice = if die == 20 { count * 2 } else { count };
            let amount = damage(state, &mut rolls, actor, spell, format!("{dice}d10"))?;
            note.push_str(&format!(
                ": {} for {amount} fire",
                if die == 20 { "critical hit" } else { "hit" }
            ));
            if let Some(victim) = victim {
                note.push_str(&frame::hurt(
                    state, map, session, victim, amount, &mut rolls,
                )?);
                return Ok((note, rolls));
            }
            (to, amount)
        },
        (Spell::Shatter, SpellTarget::Point(to), 2..=9) => {
            let key = format!("slot:{rank}");
            let slots = sheet
                .int(&key)
                .filter(|n| *n > 0)
                .ok_or("no slot of this rank remains")?;
            site.check_section(session, to, 60)?;
            let amount = damage(state, &mut rolls, actor, spell, format!("{}d8", rank + 1))?;
            map.sheets
                .get_mut(&id)
                .ok_or("missing caster")?
                .set_int(key, slots - 1);
            note.push_str(&format!(
                " at {to:?} with a level {rank} slot: {amount} thunder"
            ));
            (to, amount)
        },
        _ => return Err("invalid target or casting rank for this spell".into()),
    };
    let aim = world::aimed(
        &site.lattice,
        site.from,
        &world::UseAim {
            to,
            ..Default::default()
        },
    )?;
    let ctx = Instancing {
        edition: site.edition,
        lattice: site.lattice,
        clock: clock(session),
        materials: &BTreeMap::new(),
        units_per_cell: 1,
    };
    let emission = Emission {
        record: spell.record().into(),
        damage: u64::from(amount),
    };
    let effects = site.records.emit(&emission, &aim, &ctx)?;
    if effects.is_empty() {
        return Err("the spell has no world record".into());
    }
    let by = EditBy::Effect {
        effect: world::use_id(session, state),
        caster: actor,
    };
    let mut out = world::Admitted::default();
    for mut effect in effects {
        // The generic GM aim is a square. A targeted bolt instead selects
        // the single object section under the chosen solid cell.
        let origin = match (&mut effect, spell) {
            (WorldEffect::Strike { shape, .. }, Spell::FireBolt) => {
                *shape = aim::cell(to)?;
                site.from
            },
            (WorldEffect::Emit { shape, .. }, Spell::FireBolt) => {
                if !flammable {
                    continue;
                }
                *shape = aim::cell(to)?;
                site.from
            },
            (WorldEffect::Strike { shape, .. }, Spell::Shatter) => {
                let centre = site.centre(session, shape)?;
                for victim in site.affected(session, sections, map, shape, centre)? {
                    let sheet = map.sheet(victim).ok_or("missing subject sheet")?;
                    let bonus = sheet
                        .int("con_save_bonus")
                        .ok_or("Constitution save is undeclared")?;
                    let (_, save) = d20(
                        state,
                        &mut rolls,
                        format!("{} Shatter Constitution save", victim.0),
                        bonus,
                        format!("DC {dc}"),
                        inorganic(sheet),
                    )?;
                    let taken = if save >= dc { amount / 2 } else { amount };
                    note.push_str(&format!(
                        "; {} {} for {taken}",
                        victim.0,
                        if save >= dc { "saved" } else { "failed" }
                    ));
                    if taken > 0 {
                        note.push_str(&frame::hurt(
                            state, map, session, victim, taken, &mut rolls,
                        )?);
                    }
                }
                centre
            },
            _ => return Err("unexpected world record for this spell".into()),
        };
        world::land(
            session,
            &site.records,
            site.id,
            site.grid,
            site.scale,
            effect,
            origin,
            by,
            &mut out,
        )?;
    }
    // A direct section strike need not emit any additional world effects.
    if out.effects == 0 && out.struck > 0 {
        note.push_str(&format!(
            "; {} sections struck, {} emptied",
            out.struck, out.emptied
        ));
    } else {
        note.push_str(&format!("; {}", out.note()));
    }
    Ok((note, rolls))
}
