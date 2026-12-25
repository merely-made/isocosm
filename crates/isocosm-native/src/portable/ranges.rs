use super::{Bond, ItemsFile, MOST_ITEMS, SheetFile};
use isocosm_core::table_story::TEXT_LIMIT;
use isocosm_core::{FieldValue, Rng};
use isocosm_system::{ars, pf2e};
use std::ops::RangeInclusive;

const DAMAGED: &str = "that character file is damaged";
const OUT_OF_RANGE: &str = "a number in that file is out of range";
const DND: &str = "5e-srd";
const MOST_FIELDS: usize = 4096;
const MOST_CHOICES: usize = 512;
const MOST_DEPTH: usize = 4;
const MOST_STACK: u32 = 9_999;
const MOST_MODIFIERS: usize = 32;
const OTHER: RangeInclusive<i64> = -1000..=1000;

fn dnd(key: &str) -> RangeInclusive<i64> {
    match key {
        "level" => 1..=20,
        "str" | "dex" | "con" | "int" | "wis" | "cha" => 1..=30,
        "ac" => 1..=40,
        "hp_current" => 0..=2000,
        "hp_max" => 1..=2000,
        "speed" => 0..=40,
        "prof" => 0..=10,
        "con_save_bonus" => -20..=20,
        "attack_bonus" => -20..=30,
        "sight" => 0..=1000,
        "will" => -20..=40,
        slot if slot.starts_with("slot:") => 0..=20,
        _ => OTHER,
    }
}

fn pathfinder(key: &str) -> RangeInclusive<i64> {
    match key {
        "level" => 1..=20,
        "hp_current" => 0..=2000,
        "coins_cp" => 0..=100_000_000,
        "wounded" => 0..=20,
        "dying" => 0..=10,
        "unconscious" | "dead" | "off_guard" => 0..=1,
        _ => OTHER,
    }
}

fn magica(key: &str) -> RangeInclusive<i64> {
    match key.strip_prefix("ars:").unwrap_or(key) {
        "made" => 0..=i64::MAX,
        "age" => 0..=5000,
        "weapon_initiative" => -10..=20,
        "burden" => 0..=20,
        "size" => -30..=30,
        xp if xp.starts_with("xp:") => 0..=100_000,
        level if level.starts_with("level:") => 0..=200,
        _ => OTHER,
    }
}

fn range(edition: &str, key: &str) -> RangeInclusive<i64> {
    match edition {
        DND => dnd(key),
        pf2e::SYSTEM => pathfinder(key),
        ars::SYSTEM => magica(key),
        _ => OTHER,
    }
}

fn nested(value: &FieldValue, depth: usize) -> Result<(), String> {
    if depth > MOST_DEPTH {
        return Err(DAMAGED.into());
    }
    match value {
        FieldValue::Int(n) if !OTHER.contains(n) => Err(OUT_OF_RANGE.into()),
        FieldValue::Float(n) if !(n.abs() <= 1000.0) => Err(OUT_OF_RANGE.into()),
        FieldValue::Text(text) if text.chars().count() > TEXT_LIMIT => Err(DAMAGED.into()),
        FieldValue::List(items) if items.len() > MOST_FIELDS => Err(DAMAGED.into()),
        FieldValue::List(items) => items.iter().try_for_each(|item| nested(item, depth + 1)),
        FieldValue::Map(map) if map.len() > MOST_FIELDS => Err(DAMAGED.into()),
        FieldValue::Map(map) => map.values().try_for_each(|item| nested(item, depth + 1)),
        _ => Ok(()),
    }
}

pub(super) fn sheet(file: &SheetFile) -> Result<(), String> {
    let long = file.sheet.fields.keys().any(|key| key.len() > 256);
    if file.sheet.system != file.edition || file.sheet.fields.len() > MOST_FIELDS || long {
        return Err(DAMAGED.into());
    }
    for (key, value) in &file.sheet.fields {
        match value {
            FieldValue::Int(n) if !range(&file.edition, key).contains(n) => return Err(OUT_OF_RANGE.into()),
            FieldValue::Int(_) => {},
            other => nested(other, 0)?,
        }
    }
    if let Some(draft) = &file.creation
        && (draft.choices.len() > MOST_CHOICES
            || draft.choices.iter().any(|c| c.slot.len() > 256 || c.value.len() > 256))
    {
        return Err(DAMAGED.into());
    }
    Ok(())
}

fn dice(text: &str) -> bool {
    let tidy: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let modest = tidy.split(['+', '-']).filter(|term| !term.contains(['d', 'D']) && !term.is_empty())
        .all(|term| term.parse::<u32>().is_ok_and(|n| n <= 1000));
    tidy.len() <= 32 && modest && isocosm_core::roll(&tidy, &mut Rng::new(1)).is_some()
}

pub(super) fn items(file: &ItemsFile) -> Result<(), String> {
    let held = &file.inventory;
    if held.items.len() > MOST_ITEMS {
        return Err("that file holds too many things".into());
    }
    for item in held.items.values() {
        let stats = item.modifiers.iter().flat_map(|modifier| modifier.stats.values());
        if !(0..=MOST_STACK).contains(&item.quantity)
            || item.modifiers.len() > MOST_MODIFIERS
            || stats.into_iter().any(|n| !(-100..=100).contains(n))
        {
            return Err(OUT_OF_RANGE.into());
        }
        if item.name.chars().count() > TEXT_LIMIT || item.template.len() > 256 || item.tags.len() > 64 {
            return Err("that file holds too many things".into());
        }
    }
    match file.weapon_damage.values().all(|text| dice(text)) {
        true => Ok(()),
        false => Err("the dice on a weapon in that file cannot be rolled".into()),
    }
}

pub(super) fn bonds(held: &[Bond]) -> Result<(), String> {
    match held.iter().all(|bond| (-1_000_000..=1_000_000).contains(&bond.value)) {
        true => Ok(()),
        false => Err(OUT_OF_RANGE.into()),
    }
}
