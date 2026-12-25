use super::*;
use isocosm_core::table_sheet::{Meter, SheetGroup, SheetLine, SheetView};
use isocosm_system::ars::rules;

fn line(label: impl Into<String>, value: impl Into<String>, detail: impl Into<String>) -> SheetLine {
    SheetLine { label: label.into(), value: value.into(), detail: detail.into(), action: None }
}

fn group(groups: &mut Vec<SheetGroup>, title: &str, lines: Vec<SheetLine>) {
    if !lines.is_empty() {
        groups.push(SheetGroup { title: title.into(), lines });
    }
}

fn int(sheet: &SheetData, key: &str) -> i64 {
    sheet.int(&ars::field(key)).unwrap_or(0)
}

fn text<'a>(sheet: &'a SheetData, key: &str) -> &'a str {
    sheet.text(&ars::field(key)).unwrap_or("")
}

fn named<'a>(sheet: &'a SheetData, prefix: &str) -> impl Iterator<Item = (String, &'a FieldValue)> {
    let prefix = ars::field(&format!("{prefix}:"));
    sheet.fields.iter().filter_map(move |(k, v)| k.strip_prefix(prefix.as_str()).map(|rest| (rest.to_owned(), v)))
}

pub(super) fn kind_of(r: &records::Records, sheet: &SheetData) -> String {
    let kind = match text(sheet, "type") {
        "magus" => "Magus",
        "companion" => "Companion",
        "creature" => "Creature",
        _ => "Grog",
    };
    let house = r.house(text(sheet, "house")).map_or(String::new(), |h| format!(" of House {}", h.name));
    format!("{kind}{house}")
}

pub(super) fn wounds(r: &records::Records, sheet: &SheetData) -> Vec<(String, i64)> {
    r.wounds.order.iter().filter_map(|w| {
        let n = int(sheet, &format!("wounds:{w}"));
        (n > 0).then(|| (w.clone(), n))
    }).collect()
}

fn condition(r: &records::Records, sheet: &SheetData) -> Meter {
    let most = r.fatigue.levels.len().saturating_sub(1);
    let lost = usize::try_from(int(sheet, "fatigue_lost")).unwrap_or(0).min(most);
    let mut label = r.fatigue.levels.get(lost).cloned().unwrap_or_default();
    let held = wounds(r, sheet);
    if int(sheet, "dead") > 0 {
        label = "Dead".into();
    } else if !held.is_empty() {
        let held: Vec<String> = held.iter().map(|(w, n)| format!("{n} {w}")).collect();
        label = format!("{label}; Wounds: {}", held.join(", "));
    }
    let now = if int(sheet, "dead") > 0 { 0 } else { most - lost };
    Meter { label, now: now as i64, most: most as i64 }
}

fn trait_lines(r: &records::Records, sheet: &SheetData, build: Option<&draft::Build>) -> Vec<SheetLine> {
    let taken: Vec<(String, Option<String>)> = match build {
        Some(build) => build.traits.iter().map(|t| (t.id.clone(), t.target.clone())).collect(),
        None => named(sheet, "trait").map(|(id, _)| {
            let target = Some(text(sheet, &format!("for:{id}")).to_owned()).filter(|t| !t.is_empty());
            (id, target)
        }).collect(),
    };
    let mut lines: Vec<SheetLine> = taken.into_iter().filter_map(|(id, target)| {
        let t = r.trait_(&id)?;
        let flaw = r.flaws.iter().any(|f| f.id == id);
        let weight = match t.weight.as_str() { "major" => "Major", "minor" => "Minor", "free" => "Free", _ => "" };
        let detail = if t.text.is_empty() { &t.summary } else { &t.text };
        Some(line(target.map_or(t.name.clone(), |target| format!("{} ({})", t.name, r.name(&target))),
            format!("{weight} {}", if flaw { "Flaw" } else { "Virtue" }).trim(), detail))
    }).collect();
    for key in ["other:virtues", "virtues_text", "qualities"] {
        let words = text(sheet, key);
        if !words.is_empty() {
            lines.push(line(if key == "qualities" { "Qualities" } else { "Also listed" }, "", words));
        }
    }
    lines
}

fn ability_lines(r: &records::Records, sheet: &SheetData) -> Vec<SheetLine> {
    let mut lines: Vec<SheetLine> = r.abilities.iter().filter_map(|a| {
        let score = int(sheet, &a.id);
        let bonus = int(sheet, &format!("puissant:{}", a.id));
        (score > 0).then(|| {
            let called = text(sheet, &format!("called:{}", a.id));
            let value = if bonus > 0 { format!("{score} (+{bonus})") } else { score.to_string() };
            let specialty = text(sheet, &format!("specialty:{}", a.id));
            let detail = if specialty.is_empty() { String::new() } else { format!("Specialty: {specialty}") };
            line(if called.is_empty() { a.name.as_str() } else { called }, value, detail)
        })
    }).collect();
    let others = text(sheet, "other:abilities");
    if !others.is_empty() {
        lines.push(line("Also listed", "", others));
    }
    lines
}

fn spell_lines(r: &records::Records, sheet: &SheetData, offered: &[String]) -> Vec<SheetLine> {
    let mut lines: Vec<SheetLine> = named(sheet, "spell").filter_map(|(id, _)| r.spell(&id)).map(|s| {
        let level = sheet.int(&ars::field(&format!("level:{}", s.id))).unwrap_or(i64::from(s.level));
        let ritual = if s.ritual { ", Ritual" } else { "" };
        let detail = format!("Range {}, Duration {}, Target {}{ritual}. {}", s.range, s.duration, s.target,
            if s.text.is_empty() { &s.summary } else { &s.text });
        let intent = format!("vtt.ars-cast-{}", s.id);
        SheetLine { label: s.name.clone(), value: format!("{} {} {level}", r.name(&s.technique), r.name(&s.form)),
            detail, action: offered.contains(&intent).then_some(intent) }
    }).collect();
    let others = text(sheet, "other:spells");
    if !others.is_empty() {
        lines.push(line("Also listed", "", others));
    }
    lines
}

fn gear_lines(r: &records::Records, sheet: &SheetData) -> Vec<SheetLine> {
    let mut lines = Vec::new();
    if let Some(creature) = r.creature(text(sheet, "source")) {
        for a in &creature.attacks {
            let shown = |v: Option<i64>| v.map_or("-".to_owned(), |v| format!("{v:+}"));
            lines.push(line(&a.name, format!("Attack {}", shown(a.attack)),
                format!("Initiative {:+}, Defense {}, Damage {}", a.init, shown(a.defense), shown(a.damage))));
        }
    }
    for w in r.weapons.iter().filter(|w| rules::flagged(sheet, &format!("weapon:{}", w.id))) {
        let totals = format!("Initiative {:+}, Attack {:+}, Defense {:+}, Damage {:+}, Load {}{}", w.init, w.attack,
            w.defense, w.damage, w.load,
            if int(sheet, "str") < w.strength { format!(", needs Strength {:+}", w.strength) } else { String::new() });
        lines.push(line(&w.name, "carried", totals));
    }
    if let Some(armor) = r.armour(text(sheet, "armor")) {
        let full = rules::flagged(sheet, "armor_full");
        lines.push(line(format!("{} armour", armor.name), if full { "full" } else { "partial" },
            format!("Protection {:+}", if full { armor.full_protection } else { armor.partial_protection })));
    }
    lines.extend(named(sheet, "item").map(|(name, v)| line(name, v.as_int().map_or(String::new(), |n| n.to_string()), "")));
    let listed = text(sheet, "equipment");
    if !listed.is_empty() {
        lines.push(line("Listed equipment", "", listed));
    }
    lines
}

pub(super) struct Seen<'a> {
    pub body: u64,
    pub name: &'a str,
    pub age: i64,
    pub build: Option<&'a draft::Build>,
    pub season: String,
    pub offered: Vec<String>,
}

pub(super) fn view(r: &records::Records, sheet: &SheetData, seen: Seen) -> SheetView {
    let mut stats: Vec<SheetLine> = r.characteristics.iter()
        .filter(|c| sheet.fields.contains_key(&ars::field(&c.id)))
        .map(|c| line(&c.name, format!("{:+}", int(sheet, &c.id)), "")).collect();
    let (confidence, points) = rules::confidence_of(sheet);
    stats.push(line("Size", format!("{:+}", int(sheet, "size")), ""));
    stats.push(line("Soak", format!("{:+}", crate::ruleset::ars::soak_of(r, sheet)), ""));
    if confidence > 0 {
        stats.push(line("Confidence", confidence.to_string(), format!("{points} Confidence Points")));
    }
    if int(sheet, "might") > 0 {
        stats.push(line(format!("Might ({})", text(sheet, "might_form")), int(sheet, "might").to_string(), ""));
    }
    let burden = rules::encumbrance(r, sheet);
    if burden > 0 {
        stats.push(line("Encumbrance", burden.to_string(), ""));
    }
    let mut groups = Vec::new();
    group(&mut groups, "Arts", r.arts.iter().filter(|a| int(sheet, &a.id) > 0).map(|a| {
        let bonus = int(sheet, &format!("puissant:{}", a.id));
        let value = if bonus > 0 { format!("{} (+{bonus})", int(sheet, &a.id)) } else { int(sheet, &a.id).to_string() };
        line(&a.name, value, "")
    }).collect());
    group(&mut groups, "Abilities", ability_lines(r, sheet));
    group(&mut groups, "Spells", spell_lines(r, sheet, &seen.offered));
    group(&mut groups, "Virtues and Flaws", trait_lines(r, sheet, seen.build));
    let creature = r.creature(text(sheet, "source"));
    group(&mut groups, "Powers", creature.map_or_else(Vec::new,
        |c| c.powers.iter().map(|p| line(&p.name, "", &p.text)).collect()));
    let mut personality: Vec<SheetLine> = named(sheet, "personality")
        .map(|(name, v)| line(name, format!("{:+}", v.as_int().unwrap_or(0)), "")).collect();
    personality.extend(named(sheet, "reputation")
        .map(|(name, v)| line(format!("Reputation: {name}"), v.as_int().unwrap_or(0).to_string(), "")));
    if !text(sheet, "reputation_text").is_empty() {
        personality.push(line("Reputations", "", text(sheet, "reputation_text")));
    }
    group(&mut groups, "Personality and Reputation", personality);
    group(&mut groups, "Arms and equipment", gear_lines(r, sheet));
    let aging: Vec<SheetLine> = named(sheet, "aging").filter(|(_, v)| v.as_int().unwrap_or(0) > 0)
        .map(|(c, v)| line(format!("Aging points in {}", r.name(&c)), v.as_int().unwrap_or(0).to_string(), "")).collect();
    group(&mut groups, "Aging", aging);
    let mut notes = vec![seen.season];
    let penalty = rules::penalty(r, sheet);
    if penalty < 0 {
        notes.push(format!("{penalty} to rolls from Wounds and Fatigue"));
    }
    for key in ["appearance", "vis_text"] {
        if !text(sheet, key).is_empty() {
            notes.push(text(sheet, key).to_owned());
        }
    }
    let years = if seen.age > 0 && text(sheet, "type") != "creature" { format!(", {} years old", seen.age) } else { String::new() };
    SheetView {
        body: seen.body,
        name: seen.name.to_owned(),
        summary: format!("{}{years}", kind_of(r, sheet)),
        health: Some(condition(r, sheet)),
        stats,
        groups,
        notes,
        changes: Vec::new(),
    }
}
