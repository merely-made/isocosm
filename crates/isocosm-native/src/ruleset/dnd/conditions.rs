use super::*;

pub(crate) const CONDITIONS: [(&str, &str); 14] = [
    ("blinded", "Blinded"),
    ("charmed", "Charmed"),
    ("deafened", "Deafened"),
    ("frightened", "Frightened"),
    ("grappled", "Grappled"),
    ("incapacitated", "Incapacitated"),
    ("invisible", "Invisible"),
    ("paralyzed", "Paralyzed"),
    ("petrified", "Petrified"),
    ("poisoned", "Poisoned"),
    ("prone", "Prone"),
    ("restrained", "Restrained"),
    ("stunned", "Stunned"),
    ("unconscious", "Unconscious"),
];

const HELPLESS: [&str; 4] = ["paralyzed", "petrified", "stunned", "unconscious"];
const STILL: [&str; 6] = ["grappled", "restrained", "paralyzed", "petrified", "stunned", "unconscious"];
const SUCCESSES: &str = "dnd:death_successes";
const FAILURES: &str = "dnd:death_failures";
const STABLE: &str = "dnd:stable";
const DEAD: &str = "dnd:dead";

pub(crate) fn has(map: &MapDocument, id: TokenId, condition: &str) -> bool {
    map.condition_value(id, condition) > 0
}

fn first(map: &MapDocument, id: TokenId, among: &[&str]) -> Option<&'static str> {
    CONDITIONS.iter().find(|(key, _)| among.contains(key) && has(map, id, key)).map(|(key, _)| *key)
}

pub(crate) fn incapacitated(map: &MapDocument, id: TokenId) -> Option<&'static str> {
    first(map, id, &HELPLESS).or_else(|| first(map, id, &["incapacitated"]))
}

pub(crate) fn immobile(map: &MapDocument, id: TokenId) -> Option<&'static str> {
    first(map, id, &STILL)
}

pub(crate) fn helpless(map: &MapDocument, id: TokenId) -> Option<&'static str> {
    first(map, id, &HELPLESS)
}

pub(crate) fn labels(map: &MapDocument, id: TokenId) -> Vec<&'static str> {
    CONDITIONS.iter().filter(|(key, _)| has(map, id, key)).map(|(_, label)| *label).collect()
}

pub(crate) fn require_able(map: &MapDocument, id: TokenId, name: &str) -> Result<(), String> {
    match incapacitated(map, id) {
        Some(condition) => Err(format!("{name} is {condition} and cannot act")),
        None => Ok(()),
    }
}

pub(crate) fn dodging(state: &State, map: &MapDocument, id: TokenId) -> bool {
    state.turns.get(&id).is_some_and(|turn| turn.dodging)
        && incapacitated(map, id).is_none()
        && immobile(map, id).is_none()
}

pub(crate) fn attack_lean(state: &State, map: &MapDocument, attacker: TokenId, target: TokenId,
    adjacent: bool, long: bool) -> (bool, bool) {
    let mine = |among: &[&str]| first(map, attacker, among).is_some();
    let theirs = |among: &[&str]| first(map, target, among).is_some();
    let advantage = mine(&["invisible"])
        || theirs(&["blinded", "paralyzed", "petrified", "restrained", "stunned", "unconscious"])
        || (theirs(&["prone"]) && adjacent);
    let disadvantage = long
        || mine(&["blinded", "frightened", "poisoned", "prone", "restrained"])
        || theirs(&["invisible"])
        || (theirs(&["prone"]) && !adjacent)
        || dodging(state, map, target);
    (advantage, disadvantage)
}

pub(crate) fn check_disadvantage(map: &MapDocument, id: TokenId) -> bool {
    first(map, id, &["frightened", "poisoned"]).is_some()
}

pub(crate) fn character(sheet: &SheetData) -> bool {
    sheet.system == "5e-srd" && sheet.text("creature").is_none()
}

pub(crate) fn dead(sheet: &SheetData) -> bool {
    sheet.int(DEAD).unwrap_or(0) > 0
}

pub(crate) fn stable(sheet: &SheetData) -> bool {
    sheet.int(STABLE).unwrap_or(0) > 0
}

pub(crate) fn dying(sheet: &SheetData) -> bool {
    character(sheet) && down(sheet) && !dead(sheet) && !stable(sheet)
}

pub(crate) fn targetable(sheet: &SheetData) -> bool {
    !down(sheet) || (character(sheet) && !dead(sheet))
}

pub(crate) fn death_saves(sheet: &SheetData) -> (i64, i64) {
    (sheet.int(SUCCESSES).unwrap_or(0), sheet.int(FAILURES).unwrap_or(0))
}

fn clear_saves(sheet: &mut SheetData) {
    for key in [SUCCESSES, FAILURES, STABLE, DEAD] {
        sheet.fields.remove(key);
    }
}

pub(crate) fn failed(sheet: &mut SheetData, count: i64) -> bool {
    let failures = sheet.int(FAILURES).unwrap_or(0).saturating_add(count).min(3);
    sheet.set_int(FAILURES, failures);
    sheet.fields.remove(STABLE);
    if failures >= 3 {
        sheet.set_int(DEAD, 1);
    }
    failures >= 3
}

pub(crate) fn succeeded(sheet: &mut SheetData) -> bool {
    let successes = sheet.int(SUCCESSES).unwrap_or(0).saturating_add(1);
    if successes >= 3 {
        clear_saves(sheet);
        sheet.set_int(STABLE, 1);
        return true;
    }
    sheet.set_int(SUCCESSES, successes);
    false
}

pub(crate) fn settle(map: &mut MapDocument, id: TokenId) {
    let Some(sheet) = map.sheets.get_mut(&id) else { return };
    if !character(sheet) {
        return;
    }
    if !down(sheet) {
        let was_down = map.condition_value(id, "unconscious") > 0;
        if let Some(sheet) = map.sheets.get_mut(&id) {
            clear_saves(sheet);
        }
        if was_down {
            map.set_condition(id, "unconscious", 0);
        }
    } else {
        map.set_condition(id, "unconscious", 1);
        map.set_condition(id, "prone", 1);
    }
}

pub(crate) fn wounded(map: &mut MapDocument, id: TokenId, before: i64, amount: u32) -> &'static str {
    let Some(sheet) = map.sheets.get_mut(&id) else { return "" };
    if !character(sheet) || dead(sheet) || amount == 0 {
        return "";
    }
    let most = sheet.int("hp_max").unwrap_or(0).max(1);
    let amount = i64::from(amount);
    if before <= 0 {
        if amount >= most {
            sheet.set_int(DEAD, 1);
            return "; dies";
        }
        return if failed(sheet, 1) { "; dies" } else { "; a death saving throw failure" };
    }
    if before > amount {
        return "";
    }
    let massive = amount - before >= most;
    clear_saves(sheet);
    if massive {
        sheet.set_int(DEAD, 1);
    }
    map.set_condition(id, "unconscious", 1);
    map.set_condition(id, "prone", 1);
    if massive { "; dies outright" } else { "; falls unconscious" }
}
