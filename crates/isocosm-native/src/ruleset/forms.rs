use super::{Action, Stats, dnd};
use dnd::{Deed, Lean};
use isocosm_system::{pf2e::records, srd_bestiary, srd_items, srd_spells};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

pub(crate) const MAKE: &str = "vtt.sheet-create";
pub(crate) const CREATURE: &str = "vtt.sheet-creature";
pub(crate) const EDIT: &str = "vtt.sheet-edit";
pub(crate) const ITEM: &str = "vtt.sheet-item";
pub(crate) const TEACH: &str = "vtt.sheet-teach";
pub(crate) const HURT: &str = "vtt.hurt";
pub(crate) const HEAL: &str = "vtt.heal";
pub(crate) const ROLL: &str = "vtt.roll-dice";
pub(crate) const ATTACK: &str = "vtt.attack-";
pub(crate) const GEAR: &str = "vtt.ars-gear";
pub(crate) const CONDITION: &str = "vtt.sheet-condition";
pub(crate) const LEAN: &str = "vtt.lean-roll";
pub(crate) const HELP: &str = "vtt.turn-help";
pub(crate) const CAST: &str = "vtt.spell-cast";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Chosen {
    creature: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Gift {
    item: String,
    #[serde(default = "one")]
    count: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lesson {
    spell: String,
    #[serde(default = "intelligence")]
    ability: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Amount {
    amount: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Dice {
    dice: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct At {
    target: String,
    #[serde(default)]
    roll: Lean,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Afflicted {
    condition: String,
    #[serde(default = "yes")]
    on: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tried {
    check: String,
    #[serde(default)]
    roll: Lean,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Aided {
    ally: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Casting {
    spell: String,
    #[serde(default)]
    slot: u8,
}

fn yes() -> bool {
    true
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CombatGear {
    #[serde(default)]
    weapon_initiative: i64,
    #[serde(default)]
    burden: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Entry {
    Flag(bool),
    Number(i64),
}

fn one() -> u32 {
    1
}

fn intelligence() -> String {
    "int".into()
}

#[derive(Clone, Debug)]
pub(crate) enum Form {
    Make(u64),
    Creature(u64),
    Edit(u64),
    Item(u64),
    Teach(u64),
    Hurt(u64),
    Heal(u64),
    Roll,
    Attack { actor: u64, with: Option<String>, ruled: bool },
    Gear(u64),
    Condition(u64),
    Lean(u64),
    Help(u64),
    Cast(u64),
}

fn typed<T: Serialize + DeserializeOwned>(json: &[u8]) -> Result<Vec<u8>, String> {
    crate::vtt_payload::typed::<T>(json)
}

pub(crate) fn payload(intent: &str, json: &[u8]) -> Option<Result<Vec<u8>, String>> {
    Some(match intent {
        MAKE => typed::<Stats>(json),
        CREATURE => typed::<Chosen>(json),
        EDIT => typed::<BTreeMap<String, Entry>>(json),
        ITEM => typed::<Gift>(json),
        TEACH => typed::<Lesson>(json),
        HURT | HEAL => typed::<Amount>(json),
        ROLL => typed::<Dice>(json),
        GEAR => typed::<CombatGear>(json),
        CONDITION => typed::<Afflicted>(json),
        LEAN => typed::<Tried>(json),
        HELP => typed::<Aided>(json),
        CAST => typed::<Casting>(json),
        other if other.starts_with(ATTACK) => typed::<At>(json),
        _ => return None,
    })
}

impl Form {
    pub(crate) fn resolve(self, payload: &[u8]) -> Result<Action, String> {
        fn read<T: DeserializeOwned>(payload: &[u8]) -> Result<T, String> {
            chirograph::wire::decode(payload).map_err(|_| "fill in the form first".into())
        }
        Ok(match self {
            Self::Make(actor) if payload.is_empty() => Action::Create(actor),
            Self::Make(actor) => Action::Make { actor, stats: read(payload)? },
            Self::Creature(actor) => Action::Creature { actor, creature: read::<Chosen>(payload)?.creature },
            Self::Edit(actor) => {
                let mut numbers = BTreeMap::new();
                let mut flags = BTreeMap::new();
                for (key, entry) in read::<BTreeMap<String, Entry>>(payload)? {
                    match entry {
                        Entry::Flag(flag) => {
                            flags.insert(key, flag);
                        },
                        Entry::Number(number) => {
                            numbers.insert(key, number);
                        },
                    }
                }
                Action::EditSheet { actor, numbers, flags }
            },
            Self::Item(actor) => {
                let Gift { item, count } = read(payload)?;
                Action::GiveItem { actor, item, count }
            },
            Self::Teach(actor) => {
                let Lesson { spell, ability } = read(payload)?;
                Action::Teach { actor, spell, ability }
            },
            Self::Hurt(target) => Action::Damage { target, amount: read::<Amount>(payload)?.amount },
            Self::Heal(target) => Action::Heal { target, amount: read::<Amount>(payload)?.amount },
            Self::Roll => Action::Roll { dice: read::<Dice>(payload)?.dice },
            Self::Attack { actor, with, ruled } => {
                let At { target, roll } = read(payload)?;
                let target = target.parse().map_err(|_| "choose whom to attack")?;
                match with {
                    Some(with) if roll != Lean::Normal =>
                        Action::Dnd(Deed::Strike { actor, target, with, lean: roll }),
                    Some(with) => Action::Strike { actor, target, with },
                    None if ruled => Action::RuleAttack { actor, target },
                    None => Action::Attack { actor, target },
                }
            },
            Self::Gear(actor) => {
                let CombatGear { weapon_initiative, burden } = read(payload)?;
                Action::CombatGear { actor, weapon_initiative, burden }
            },
            Self::Condition(actor) => {
                let Afflicted { condition, on } = read(payload)?;
                Action::Dnd(Deed::Condition { actor, condition, on })
            },
            Self::Lean(actor) => {
                let Tried { check, roll } = read(payload)?;
                Action::Dnd(match check.strip_prefix("save-") {
                    Some(ability) => Deed::Save { actor, ability: ability.into(), lean: roll },
                    None => Deed::Check { actor, skill: check, lean: roll },
                })
            },
            Self::Help(actor) => {
                let ally = read::<Aided>(payload)?.ally.parse().map_err(|_| "choose whom to help")?;
                Action::Dnd(Deed::Help { actor, ally })
            },
            Self::Cast(actor) => {
                let Casting { spell, slot } = read(payload)?;
                Action::Dnd(Deed::Cast { actor, spell, slot })
            },
        })
    }
}

fn object(properties: Vec<(String, Value)>, required: &[&str]) -> String {
    let order: Vec<&str> = properties.iter().map(|(key, _)| key.as_str()).collect();
    let order = json!(order);
    let properties: Map<String, Value> = properties.into_iter().collect();
    json!({"type": "object", "x-order": order, "required": required, "properties": properties}).to_string()
}

fn number(title: &str, least: i64, most: i64, default: i64) -> Value {
    json!({"type": "integer", "title": title, "minimum": least, "maximum": most, "default": default})
}

fn choice(title: &str, options: impl IntoIterator<Item = (String, String)>) -> Value {
    let (ids, labels): (Vec<String>, Vec<String>) = options.into_iter().unzip();
    json!({"type": "string", "title": title, "enum": ids, "x-labels": labels})
}

fn flag(title: &str, default: bool) -> Value {
    json!({"type": "boolean", "title": title, "default": default})
}

fn abilities() -> impl Iterator<Item = (String, &'static str)> {
    dnd::ABILITIES.iter().map(|(key, label)| ((*key).to_owned(), *label))
}

pub(crate) fn make_schema() -> String {
    let start = Stats::default();
    let mut properties = vec![("level".to_owned(), number("Level", 1, 20, start.level))];
    properties.extend(abilities().map(|(key, label)| (key, number(label, 1, 30, 10))));
    properties.extend([
        ("armor_class".to_owned(), number("Armor class", 1, 40, start.armor_class)),
        ("hit_points".to_owned(), number("Hit points", 1, 2000, start.hit_points)),
        ("speed".to_owned(), number("Speed in feet", 0, 200, start.speed)),
        ("proficiency".to_owned(), number("Proficiency bonus", 0, 10, start.proficiency)),
    ]);
    properties.extend(abilities().map(|(key, label)| {
        (format!("save_{key}"), flag(&format!("Proficient in {label} saves"), false))
    }));
    object(properties, &[])
}

pub(crate) fn edit_schema(sheet: &isocosm_core::SheetData) -> String {
    let now = |key: &str, other: i64| sheet.int(key).unwrap_or(other);
    let has = |key: &str| sheet.fields.get(key) == Some(&isocosm_core::FieldValue::Bool(true));
    let mut properties = vec![("level".to_owned(), number("Level", 1, 20, now("level", 1)))];
    properties.extend(abilities().map(|(key, label)| {
        let score = now(&key, 10);
        (key, number(label, 1, 30, score))
    }));
    properties.extend([
        ("armor_class".to_owned(), number("Armor class", 1, 40, now("ac", 10))),
        ("hit_points".to_owned(), number("Hit points now", 0, 2000, now("hp_current", 0))),
        ("most_hit_points".to_owned(), number("Most hit points", 1, 2000, now("hp_max", 1))),
        ("speed".to_owned(), number("Speed in feet", 0, 200, dnd::speed_feet(sheet))),
        ("proficiency".to_owned(), number("Proficiency bonus", 0, 10, now("prof", 2))),
        ("constitution_save".to_owned(), number("Extra Constitution save bonus", -20, 20, now("con_save_bonus", 0))),
    ]);
    properties.extend(abilities().map(|(key, label)| {
        (format!("save_{key}"), flag(&format!("Proficient in {label} saves"), has(&dnd::save_field(&key))))
    }));
    properties.extend(dnd::SLOTS.map(|rank| {
        let title = format!("Level {rank} spell slots");
        (format!("slot_{rank}"), number(&title, 0, 20, now(&format!("slot:{rank}"), 0)))
    }));
    properties.extend(dnd::SKILLS.iter().map(|(key, label, _)| {
        let title = format!("Proficient in {label}");
        (format!("skill_{key}"), flag(&title, has(&dnd::skill_field(key))))
    }));
    properties.push(("inorganic".into(), flag("Made of stone, metal or crystal", super::spells::inorganic(sheet))));
    properties.push(("focus".into(), flag("Has a spell component or focus", has("material_or_focus"))));
    object(properties, &[])
}

pub(crate) fn creature_schema() -> String {
    let creatures = srd_bestiary().into_iter().map(|monster| {
        let label = format!("{} (challenge {})", monster.name, monster.cr_label());
        (monster.key, label)
    });
    object(vec![("creature".into(), choice("Creature", creatures))], &["creature"])
}

fn item_schema_over(items: impl IntoIterator<Item = (String, String)>) -> String {
    object(
        vec![("item".into(), choice("Item", items)), ("count".into(), number("How many", 1, 999, 1))],
        &["item"],
    )
}

pub(crate) fn dnd_item_schema() -> String {
    item_schema_over(srd_items().into_iter().map(|item| (item.key, item.name)))
}

pub(crate) fn pathfinder_item_schema() -> String {
    item_schema_over(records::builtin().items.iter().map(|(id, item)| (id.clone(), item.name.clone())))
}

pub(crate) fn teach_schema() -> String {
    let resolved = ["magic-weapon", "fire-bolt", "shatter"];
    let mut spells: Vec<(String, String)> = [("magic-weapon", "Magic Weapon"), ("fire-bolt", "Fire Bolt"), ("shatter", "Shatter")]
        .map(|(id, name)| (id.to_owned(), name.to_owned()))
        .into();
    spells.extend(srd_spells().into_iter().filter(|spell| !resolved.contains(&spell.key.as_str())).map(|spell| {
        let label = format!("{} ({})", spell.name, dnd::level_words(spell.level));
        (spell.key, label)
    }));
    object(
        vec![
            ("spell".into(), choice("Spell", spells)),
            ("ability".into(), choice("Casting ability", abilities().skip(3).map(|(id, name)| (id, name.to_owned())))),
        ],
        &["spell"],
    )
}

fn roll_choice() -> Value {
    let mut field = choice("Roll", [("normal", "Normal"), ("advantage", "Advantage"), ("disadvantage", "Disadvantage")]
        .map(|(id, name)| (id.to_owned(), name.to_owned())));
    field["default"] = json!("normal");
    field
}

pub(crate) fn attack_schema(targets: impl IntoIterator<Item = (u64, String)>) -> String {
    let options = targets.into_iter().map(|(id, name)| (id.to_string(), name));
    object(vec![("target".into(), choice("Target", options)), ("roll".into(), roll_choice())], &["target"])
}

pub(crate) fn lean_schema() -> String {
    let mut checks: Vec<(String, String)> = dnd::ABILITIES.iter()
        .map(|(key, label)| ((*key).to_owned(), format!("{label} check")))
        .collect();
    checks.extend(dnd::SKILLS.iter().map(|(key, label, _)| ((*key).to_owned(), (*label).to_owned())));
    checks.extend(dnd::ABILITIES.iter().map(|(key, label)| (format!("save-{key}"), format!("{label} saving throw"))));
    object(vec![("check".into(), choice("Check or save", checks)), ("roll".into(), roll_choice())], &["check"])
}

pub(crate) fn condition_schema() -> String {
    let conditions = dnd::CONDITIONS.iter().map(|(key, label)| ((*key).to_owned(), (*label).to_owned()));
    object(
        vec![("condition".into(), choice("Condition", conditions)), ("on".into(), flag("Has it", true))],
        &["condition"],
    )
}

pub(crate) fn help_schema(allies: impl IntoIterator<Item = (u64, String)>) -> String {
    let options = allies.into_iter().map(|(id, name)| (id.to_string(), name));
    object(vec![("ally".into(), choice("Whom to help", options))], &["ally"])
}

pub(crate) fn cast_schema(spells: impl IntoIterator<Item = (String, String)>) -> String {
    object(
        vec![
            ("spell".into(), choice("Spell", spells)),
            ("slot".into(), number("Spell slot level, or 0 for the lowest left", 0, 9, 0)),
        ],
        &["spell"],
    )
}

pub(crate) fn amount_schema() -> String {
    object(vec![("amount".into(), number("Hit points", 1, 2000, 1))], &["amount"])
}

pub(crate) fn dice_schema() -> String {
    object(vec![("dice".into(), json!({"type": "string", "title": "Dice, such as 2d6+3"}))], &["dice"])
}

pub(crate) fn target_schema(targets: impl IntoIterator<Item = (u64, String)>) -> String {
    let options = targets.into_iter().map(|(id, name)| (id.to_string(), name));
    object(vec![("target".into(), choice("Target", options))], &["target"])
}

pub(crate) fn gear_schema(weapon_initiative: i64, burden: i64) -> String {
    object(
        vec![
            ("weapon_initiative".into(), number("Weapon initiative", -10, 20, weapon_initiative)),
            ("burden".into(), number("Armour burden", 0, 20, burden)),
        ],
        &[],
    )
}
