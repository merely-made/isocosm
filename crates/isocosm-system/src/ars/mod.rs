pub mod draft;
pub mod make;
pub mod policy;
pub mod records;
mod compose;
pub mod references;
pub mod rules;
pub mod sample;

use isocosm_core::{FieldValue, SheetData};

pub const SYSTEM: &str = "ars5";
pub const LABEL: &str = "Ars Magica Fifth Edition";

pub fn field(name: &str) -> String {
    format!("ars:{name}")
}

pub fn sheet(r: &records::Records, build: &draft::Build, name: &str) -> SheetData {
    let mut sheet = SheetData::new(SYSTEM);
    sheet.set_text("name", name);
    sheet.set_text("body_form", "corpus");
    sheet.set_text(field("type"), build.kind.as_str());
    if let Some(house) = &build.house {
        sheet.set_text(field("house"), house.as_str());
    }
    sheet.set_int(field("age"), i64::from(build.age));
    let taken: Vec<&records::Trait> = build.traits.iter().filter_map(|t| r.trait_(&t.id)).collect();
    sheet.set_int(field("size"), taken.iter().map(|t| t.size).sum());
    sheet.set_int(field("soak"), taken.iter().map(|t| t.soak).sum());
    sheet.set_int(field("penalty_relief"), taken.iter().map(|t| t.penalty_relief).sum());
    sheet.set_int(field("book_bonus"), taken.iter().map(|t| i64::from(t.book_bonus)).sum());
    sheet.set_int(field("teaching_bonus"), taken.iter().map(|t| i64::from(t.teaching_bonus)).sum());
    let standing = if build.kind == "grog" { (0, 0) } else { (1, 3) };
    let confidence = taken.iter().find_map(|t| t.confidence).unwrap_or(standing.0);
    let points = taken.iter().find_map(|t| t.confidence_points).unwrap_or(standing.1);
    sheet.set_int(field("confidence"), i64::from(confidence));
    sheet.set_int(field("confidence_points"), i64::from(points));
    sheet.set_int(field("fatigue_lost"), 0);
    for (id, value) in &build.characteristics {
        sheet.set_int(field(id), *value);
    }
    for art in &r.arts {
        sheet.set_int(field(&art.id), i64::from(build.art(&art.id)));
    }
    for ability in &r.abilities {
        sheet.set_int(field(&ability.id), i64::from(build.ability(&ability.id)));
    }
    for (id, xp) in &build.xp {
        sheet.set_int(field(&format!("xp:{id}")), i64::from(*xp));
    }
    for taken in &build.traits {
        sheet.fields.insert(field(&format!("trait:{}", taken.id)), FieldValue::Bool(true));
        let Some(target) = &taken.target else { continue };
        sheet.set_text(field(&format!("for:{}", taken.id)), target.as_str());
        match taken.id.as_str() {
            "puissant-art" => sheet.set_int(field(&format!("puissant:{target}")), 3),
            "puissant-ability" => sheet.set_int(field(&format!("puissant:{target}")), 2),
            "affinity-with-art" | "affinity-with-ability" => {
                sheet.fields.insert(field(&format!("affinity:{target}")), FieldValue::Bool(true));
            },
            "deficient-form" | "deficient-technique" => {
                sheet.fields.insert(field(&format!("deficient:{target}")), FieldValue::Bool(true));
            },
            _ => {},
        }
    }
    sheet.set_int(field("penetration"), i64::from(build.ability("penetration")));
    for spell in &build.spells {
        sheet.fields.insert(field(&format!("spell:{spell}")), FieldValue::Bool(true));
        if let Some(level) = build.levels.get(spell) {
            sheet.set_int(field(&format!("level:{spell}")), i64::from(*level));
        }
        if let Some(procedure) = r.spell(spell).and_then(|s| s.procedure.as_deref()) {
            sheet.fields.insert(format!("known:{procedure}"), FieldValue::Bool(true));
        }
    }
    sheet
}

pub fn study(r: &records::Records, sheet: &mut SheetData, subject: &str, level: u32, quality: u32) -> Result<u32, String> {
    let art = r.art(subject).is_some();
    if !art && r.ability(subject).is_none() {
        return Err(format!("{subject} is not an Art or Ability of this slice"));
    }
    let cost = if art { rules::art_xp as fn(u32) -> u32 } else { rules::ability_xp };
    let key = field(&format!("xp:{subject}"));
    let xp = u32::try_from(sheet.int(&key).unwrap_or(0)).map_err(|_| "negative experience")?;
    let affinity = sheet.fields.get(&field(&format!("affinity:{subject}"))) == Some(&FieldValue::Bool(true));
    let gain = rules::summa_gain(xp, level, quality, affinity, cost)
        .ok_or_else(|| format!("this summa's Level {level} teaches nothing past the current score"))?;
    sheet.set_int(key, i64::from(xp + gain));
    sheet.set_int(field(subject), i64::from(rules::score(xp + gain, cost)));
    Ok(gain)
}

#[cfg(test)]
mod tests;
