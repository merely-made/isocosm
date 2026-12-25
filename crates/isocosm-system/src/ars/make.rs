use super::draft::{Build, Taken};
use super::records::{Creature, Records, Scored, Template};
use super::rules::{ability_xp, art_xp, refresh_gear};
use super::{field, sheet, SYSTEM};
use isocosm_core::{FieldValue, SheetData};

fn flag(sheet: &mut SheetData, name: &str) {
    sheet.fields.insert(field(name), FieldValue::Bool(true));
}

fn line(sheet: &mut SheetData, name: &str, parts: Vec<String>) {
    if !parts.is_empty() {
        sheet.set_text(field(name), parts.join("; "));
    }
}

fn scored(entry: &Scored) -> String {
    if entry.specialty.is_empty() {
        format!("{} {}", entry.name, entry.score)
    } else {
        format!("{} {} ({})", entry.name, entry.score, entry.specialty)
    }
}

fn traits_of(sheet: &mut SheetData, entries: &[Scored]) {
    for entry in entries {
        sheet.set_int(field(&format!("personality:{}", entry.name)), entry.score);
    }
}

pub fn template_sheet(r: &Records, template: &Template, name: &str) -> SheetData {
    let mut build = Build {
        kind: template.kind.clone(),
        house: template.house.clone().filter(|h| r.house(h).is_some()),
        age: template.age,
        characteristics: template.characteristics.clone(),
        ..Build::default()
    };
    let (mut virtues, mut abilities, mut spells) = (Vec::new(), Vec::new(), Vec::new());
    for chosen in &template.virtues {
        if r.trait_(&chosen.id).is_none() {
            virtues.push(chosen.name.clone());
            continue;
        }
        let target = Some(chosen.target.clone()).filter(|t| !t.is_empty());
        let flaw = r.flaws.iter().any(|f| f.id == chosen.id);
        build.traits.push(Taken { id: chosen.id.clone(), target, points: 0, flaw });
    }
    let mut specialties = Vec::new();
    for entry in &template.abilities {
        let held = build.xp.contains_key(&entry.id);
        if r.ability(&entry.id).is_none() || held {
            abilities.push(scored(entry));
            continue;
        }
        build.xp.insert(entry.id.clone(), ability_xp(entry.score.max(0) as u32));
        specialties.push((entry.id.clone(), entry.name.clone(), entry.specialty.clone()));
    }
    for (art, score) in &template.arts {
        build.xp.insert(art.clone(), art_xp(*score));
    }
    for known in &template.spells {
        match r.spell(&known.id) {
            Some(spell) => {
                if spell.general {
                    build.levels.insert(known.id.clone(), known.level);
                }
                build.spells.push(known.id.clone());
            },
            None => spells.push(format!("{} {}", known.name, known.level)),
        }
    }
    let mut made = sheet(r, &build, name);
    for (id, printed, specialty) in specialties {
        if !specialty.is_empty() {
            made.set_text(field(&format!("specialty:{id}")), specialty);
        }
        if r.ability(&id).is_some_and(|a| a.name != printed) {
            made.set_text(field(&format!("called:{id}")), printed);
        }
    }
    made.set_int(field("size"), template.size);
    if template.confidence > 0 {
        made.set_int(field("confidence"), i64::from(template.confidence));
        made.set_int(field("confidence_points"), i64::from(template.confidence_points));
    }
    traits_of(&mut made, &template.personality);
    line(&mut made, "equipment", template.equipment.clone());
    line(&mut made, "other:virtues", virtues);
    line(&mut made, "other:abilities", abilities);
    line(&mut made, "other:spells", spells);
    for weapon in template.weapons.iter().filter(|w| r.weapon(w).is_some()) {
        flag(&mut made, &format!("weapon:{weapon}"));
    }
    if r.armour(&template.armor).is_some() {
        made.set_text(field("armor"), template.armor.as_str());
        if template.full_armor {
            flag(&mut made, "armor_full");
        }
    }
    made.set_text(field("source"), template.id.as_str());
    refresh_gear(r, &mut made);
    made
}

pub fn creature_sheet(r: &Records, creature: &Creature, name: &str) -> SheetData {
    let mut made = SheetData::new(SYSTEM);
    made.set_text("name", name);
    made.set_text("body_form", "corpus");
    made.set_text(field("type"), "creature");
    made.set_text(field("source"), creature.id.as_str());
    for (id, value) in &creature.characteristics {
        made.set_int(field(id), *value);
    }
    made.set_int(field("size"), creature.size);
    made.set_int(field("soak_total"), creature.soak);
    made.set_int(field("might"), creature.might);
    made.set_text(field("might_form"), creature.might_form.to_lowercase());
    made.set_int(field("fatigue_lost"), 0);
    made.set_int(field("confidence"), i64::from(creature.confidence));
    made.set_int(field("confidence_points"), i64::from(creature.confidence_points));
    let mut others = Vec::new();
    for entry in &creature.abilities {
        if r.ability(&entry.id).is_none() || made.fields.contains_key(&field(&entry.id)) {
            others.push(scored(entry));
            continue;
        }
        made.set_int(field(&entry.id), entry.score);
        if !entry.specialty.is_empty() {
            made.set_text(field(&format!("specialty:{}", entry.id)), entry.specialty.as_str());
        }
        if r.ability(&entry.id).is_some_and(|a| a.name != entry.name) {
            made.set_text(field(&format!("called:{}", entry.id)), entry.name.as_str());
        }
    }
    line(&mut made, "other:abilities", others);
    traits_of(&mut made, &creature.personality);
    for (name, text) in [("virtues_text", &creature.virtues), ("qualities", &creature.qualities),
        ("reputation_text", &creature.reputations), ("vis_text", &creature.vis), ("appearance", &creature.appearance)] {
        if !text.is_empty() {
            made.set_text(field(name), text.as_str());
        }
    }
    made
}
