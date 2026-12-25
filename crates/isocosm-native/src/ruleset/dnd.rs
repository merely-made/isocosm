use super::{Action, State, clock, controls, effects, frame, world};
use isocosm_system::pf2e;
use cosmograph::{Session, schema::EditBy};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_campaign::{EquipmentSlot, Inventory, ItemId, ItemInstance};
use isocosm_core::{FieldValue, MapDocument, Rng, RollRecord, SheetData, TokenId};
use isocosm_system::{Item, Monster, monster_sheet, srd_5e, srd_bestiary, srd_items};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod casting;
mod combat;
mod conditions;
mod sheet;
mod turns;
pub(crate) use casting::{known, level_words, numbers};
pub(crate) use combat::{armor_class, can_attack, feet, offences, reaches, strike};
pub(crate) use conditions::*;
pub(crate) use sheet::{apply, equip};
pub(crate) use turns::*;
pub use turns::{Deed, Lean, TurnUse};

pub(crate) const ABILITIES: [(&str, &str); 6] = [
    ("str", "Strength"),
    ("dex", "Dexterity"),
    ("con", "Constitution"),
    ("int", "Intelligence"),
    ("wis", "Wisdom"),
    ("cha", "Charisma"),
];

pub(crate) const SKILLS: [(&str, &str, &str); 18] = [
    ("acrobatics", "Acrobatics", "dex"),
    ("animal-handling", "Animal Handling", "wis"),
    ("arcana", "Arcana", "int"),
    ("athletics", "Athletics", "str"),
    ("deception", "Deception", "cha"),
    ("history", "History", "int"),
    ("insight", "Insight", "wis"),
    ("intimidation", "Intimidation", "cha"),
    ("investigation", "Investigation", "int"),
    ("medicine", "Medicine", "wis"),
    ("nature", "Nature", "int"),
    ("perception", "Perception", "wis"),
    ("performance", "Performance", "cha"),
    ("persuasion", "Persuasion", "cha"),
    ("religion", "Religion", "int"),
    ("sleight-of-hand", "Sleight of Hand", "dex"),
    ("stealth", "Stealth", "dex"),
    ("survival", "Survival", "wis"),
];

pub(crate) const DEFAULT_SPEED_FEET: i64 = 30;
const FEET_PER_SQUARE: i64 = 5;
pub(crate) const SLOTS: std::ops::RangeInclusive<u8> = 1..=9;
const ITEM: &str = "srd5e:";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Stats {
    pub level: i64,
    pub str: i64,
    pub dex: i64,
    pub con: i64,
    pub int: i64,
    pub wis: i64,
    pub cha: i64,
    pub armor_class: i64,
    pub hit_points: i64,
    pub speed: i64,
    pub proficiency: i64,
    pub save_str: bool,
    pub save_dex: bool,
    pub save_con: bool,
    pub save_int: bool,
    pub save_wis: bool,
    pub save_cha: bool,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            level: 1,
            str: 10,
            dex: 10,
            con: 10,
            int: 10,
            wis: 10,
            cha: 10,
            armor_class: 12,
            hit_points: 10,
            speed: DEFAULT_SPEED_FEET,
            proficiency: 2,
            save_str: false,
            save_dex: false,
            save_con: false,
            save_int: false,
            save_wis: false,
            save_cha: false,
        }
    }
}

pub(crate) fn skill_field(skill: &str) -> String {
    format!("skill:{skill}")
}

pub(crate) fn modifier(score: i64) -> i64 {
    score.div_euclid(2) - 5
}

pub(crate) fn speed_feet(sheet: &SheetData) -> i64 {
    sheet.int("speed").map_or(DEFAULT_SPEED_FEET, |squares| squares * FEET_PER_SQUARE)
}

pub(crate) fn down(sheet: &SheetData) -> bool {
    sheet.int("hp_current").unwrap_or(0) <= 0
}

pub(crate) fn check_bonus(sheet: &SheetData, key: &str) -> Option<(String, i64)> {
    let score = |ability: &str| sheet.int(ability).unwrap_or(10);
    if let Some((_, label)) = ABILITIES.iter().find(|(id, _)| *id == key) {
        return Some(((*label).to_owned(), modifier(score(key))));
    }
    let (_, label, ability) = SKILLS.iter().find(|(id, ..)| *id == key)?;
    let trained = sheet.fields.get(&skill_field(key)) == Some(&FieldValue::Bool(true));
    let bonus = modifier(score(ability)) + if trained { sheet.int("prof").unwrap_or(2) } else { 0 };
    Some(((*label).to_owned(), bonus))
}

pub(crate) fn save_field(ability: &str) -> String {
    format!("save:{ability}")
}

pub(crate) fn save_bonus(sheet: &SheetData, ability: &str) -> Option<(String, i64)> {
    let (_, label) = ABILITIES.iter().find(|(id, _)| *id == ability)?;
    let trained = sheet.fields.get(&save_field(ability)) == Some(&FieldValue::Bool(true));
    let extra = if ability == "con" { sheet.int("con_save_bonus").unwrap_or(0) } else { 0 };
    let bonus = modifier(sheet.int(ability).unwrap_or(10))
        + if trained { sheet.int("prof").unwrap_or(2) } else { 0 }
        + extra;
    Some(((*label).to_owned(), bonus))
}

fn blank_sheet() -> SheetData {
    let mut sheet = srd_5e().default_sheet();
    sheet.set_int("con_save_bonus", 0);
    for rank in SLOTS {
        sheet.set_int(format!("slot:{rank}"), 0);
    }
    for key in ["can_speak", "can_manipulate"] {
        sheet.fields.insert(key.into(), FieldValue::Bool(true));
    }
    sheet
}

fn place(map: &mut MapDocument, token: TokenId, sheet: SheetData) {
    map.set_sheet(token, sheet);
    if !map.tokens.iter().any(|t| t.id == token) {
        map.tokens.push(isocosm_core::Token {
            id: token,
            at: (0, 0),
            facing: Default::default(),
            sprite: String::new(),
            owner: None,
        });
    }
}

fn made(stats: &Stats) -> Result<SheetData, String> {
    let scores = [stats.str, stats.dex, stats.con, stats.int, stats.wis, stats.cha];
    if !(1..=20).contains(&stats.level)
        || scores.iter().any(|score| !(1..=30).contains(score))
        || !(1..=40).contains(&stats.armor_class)
        || !(1..=2000).contains(&stats.hit_points)
        || !(0..=200).contains(&stats.speed)
        || !(0..=10).contains(&stats.proficiency)
    {
        return Err("one of those numbers is out of range".into());
    }
    let mut sheet = blank_sheet();
    for ((key, _), score) in ABILITIES.iter().zip(scores) {
        sheet.set_int(*key, score);
    }
    let saves = [stats.save_str, stats.save_dex, stats.save_con, stats.save_int, stats.save_wis, stats.save_cha];
    for ((key, _), trained) in ABILITIES.iter().zip(saves) {
        if trained {
            sheet.fields.insert(save_field(key), FieldValue::Bool(true));
        }
    }
    for (key, value) in [
        ("level", stats.level),
        ("ac", stats.armor_class),
        ("hp_max", stats.hit_points),
        ("hp_current", stats.hit_points),
        ("speed", stats.speed / FEET_PER_SQUARE),
        ("prof", stats.proficiency),
    ] {
        sheet.set_int(key, value);
    }
    Ok(sheet)
}

pub(crate) fn monster(key: &str) -> Option<Monster> {
    srd_bestiary().into_iter().find(|monster| monster.key == key)
}

pub(crate) fn item(template: &str) -> Option<Item> {
    let key = template.strip_prefix(ITEM)?;
    srd_items().into_iter().find(|item| item.key == key)
}
