use super::*;
use isocosm_system::{Spell, srd_spells};

const PLAIN: &str = "spell:";

fn spell(key: &str) -> Option<Spell> {
    srd_spells().into_iter().find(|spell| spell.key == key)
}

pub(crate) fn level_words(level: u8) -> String {
    if level == 0 { "cantrip".into() } else { format!("level {level}") }
}

pub(crate) fn known(sheet: &SheetData) -> Vec<Spell> {
    if !sheet.fields.keys().any(|key| key.starts_with(PLAIN)) {
        return Vec::new();
    }
    srd_spells().into_iter().filter(|spell| sheet.fields.contains_key(&format!("{PLAIN}{}", spell.key))).collect()
}

pub(super) fn learn(sheet: &mut SheetData, key: &str, ability: &str) -> Result<String, String> {
    let spell = spell(key).ok_or("that spell is not in the spell list")?;
    if !ABILITIES.iter().any(|(id, _)| *id == ability) {
        return Err("choose a casting ability".into());
    }
    sheet.fields.insert(format!("{PLAIN}{key}"), FieldValue::Text(ability.into()));
    Ok(spell.name)
}

pub(crate) fn numbers(sheet: &SheetData, key: &str) -> Option<(i64, i64)> {
    let ability = sheet.text(&format!("{PLAIN}{key}"))?;
    let base = modifier(sheet.int(ability).unwrap_or(10)).saturating_add(sheet.int("prof").unwrap_or(2));
    Some((base, base.saturating_add(8)))
}

pub(super) fn cast(state: &mut State, map: &mut MapDocument, session: &Session, access: OrdinaryAccess,
    actor: u64, key: &str, slot: u8) -> Result<(String, Vec<RollRecord>), String> {
    let id = frame::authorize(session, access, actor)?;
    let name = super::super::character_name(session, actor);
    let sheet = map.sheet(id).ok_or("no character sheet")?;
    if down(sheet) {
        return Err(format!("{name} cannot act"));
    }
    require_able(map, id, &name)?;
    let spell = known(sheet).into_iter().find(|spell| spell.key == key)
        .ok_or_else(|| format!("{name} does not know that spell"))?;
    let (attack, dc) = numbers(sheet, key).ok_or("the spell has no casting ability")?;
    let rank = match (spell.level, slot) {
        (0, _) => None,
        (level, 0) => Some((level..=*SLOTS.end()).find(|rank| sheet.int(&format!("slot:{rank}")).unwrap_or(0) > 0)
            .ok_or_else(|| format!("{name} has no spell slot of level {level} or higher left"))?),
        (level, rank) if rank >= level && SLOTS.contains(&rank) => Some(rank),
        (level, _) => return Err(format!("{} needs a slot of level {level} or higher", spell.name)),
    };
    let left = match rank {
        Some(rank) => {
            let left = sheet.int(&format!("slot:{rank}")).unwrap_or(0);
            if left <= 0 {
                return Err(format!("{name} has no level {rank} spell slot left"));
            }
            Some(left)
        },
        None => None,
    };
    let time = spell.casting_time.as_str();
    if time.starts_with("1 bonus action") {
        spend_bonus(state, access, id, &name)?;
    } else if time.starts_with("1 reaction") {
        spend_reaction(state, access, id, &name)?;
    } else if time.starts_with("1 action") {
        spend_action(state, access, id, &name)?;
    } else if combatant(state, id).is_some() && access.seat != Seat::Dm {
        return Err(format!("{} takes {time} to cast", spell.name));
    }
    if let (Some(rank), Some(left)) = (rank, left) {
        map.sheets.get_mut(&id).ok_or("no character sheet")?.set_int(format!("slot:{rank}"), left - 1);
    }
    let used = rank.map_or_else(String::new, |rank| format!(" with a level {rank} slot"));
    Ok((
        format!(
            "{name} casts {}{used} (spell attack {attack:+}, save DC {dc}); the table decides what happens. {}",
            spell.name, spell.desc
        ),
        Vec::new(),
    ))
}
