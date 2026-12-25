use super::records::{self, Records};
use super::field;
use isocosm_core::{FieldValue, Rng, SheetData};

const BURDEN_LOADS: [u32; 10] = [1, 3, 6, 10, 15, 21, 28, 36, 45, 55];
const DOUBLING_LIMIT: i64 = 1 << 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Die {
    pub value: i64,
    pub faces: Vec<u16>,
    pub botch: bool,
}

pub fn simple_die(rng: &mut Rng) -> Die {
    let face = rng.die(10) as u16;
    Die { value: i64::from(face), faces: vec![face], botch: false }
}

pub fn stress_die(rng: &mut Rng, botch_dice: u32) -> Die {
    let mut faces = Vec::new();
    let mut factor = 1i64;
    loop {
        let face = rng.die(10) as u16;
        faces.push(face);
        match face {
            1 if factor < DOUBLING_LIMIT => factor *= 2,
            10 if factor == 1 => {
                let mut botch = false;
                for _ in 0..botch_dice {
                    let check = rng.die(10) as u16;
                    faces.push(check);
                    botch |= check == 10;
                }
                return Die { value: 0, faces, botch };
            },
            face => return Die { value: i64::from(face) * factor, faces, botch: false },
        }
    }
}

pub fn lowest(r: &Records, main: &str, requisites: &[String], art: impl Fn(&str) -> i64) -> i64 {
    let kind = r.art(main).map(|a| a.kind.as_str());
    requisites.iter().filter(|other| r.art(other).map(|a| a.kind.as_str()) == kind)
        .fold(art(main), |low, other| low.min(art(other)))
}

pub fn spell_limit(r: &Records, spell: &records::Spell, art: impl Fn(&str) -> i64, rest: i64) -> i64 {
    lowest(r, &spell.technique, &spell.requisites, &art) + lowest(r, &spell.form, &spell.requisites, &art) + rest + 3
}

pub fn refresh_gear(r: &Records, sheet: &mut SheetData) {
    let initiative = r.weapons.iter()
        .filter(|w| !w.shield && flagged(sheet, &format!("weapon:{}", w.id)))
        .map(|w| w.init).max().unwrap_or(0);
    let burden = encumbrance(r, sheet);
    sheet.set_int(field("weapon_initiative"), initiative);
    sheet.set_int(field("burden"), burden);
}

pub fn confidence_of(sheet: &SheetData) -> (i64, i64) {
    let standing = match sheet.text(&field("type")) {
        Some("grog") => (0, 0),
        _ => (1, 3),
    };
    (sheet.int(&field("confidence")).unwrap_or(standing.0), sheet.int(&field("confidence_points")).unwrap_or(standing.1))
}

pub fn burden(load: u32) -> i64 {
    BURDEN_LOADS.iter().filter(|needed| load >= **needed).count() as i64
}

pub fn encumbrance(r: &Records, sheet: &SheetData) -> i64 {
    let mut load: u32 = r.weapons.iter()
        .filter(|w| flagged(sheet, &format!("weapon:{}", w.id))).map(|w| w.load).sum();
    if let Some(armor) = sheet.text(&field("armor")).and_then(|id| r.armour(id)) {
        load += if flagged(sheet, "armor_full") { armor.full_load } else { armor.partial_load };
    }
    let strength = sheet.int(&field("str")).unwrap_or(0).max(0);
    (burden(load) - strength).max(0)
}

pub fn flagged(sheet: &SheetData, name: &str) -> bool {
    sheet.fields.get(&field(name)) == Some(&FieldValue::Bool(true))
}

pub fn score_of(sheet: &SheetData, id: &str) -> i64 {
    sheet.int(&field(id)).unwrap_or(0) + sheet.int(&field(&format!("puissant:{id}"))).unwrap_or(0)
}

pub fn wound_penalty(r: &Records, sheet: &SheetData) -> i64 {
    let total: i64 = r.wounds.penalties.iter()
        .map(|(level, penalty)| sheet.int(&field(&format!("wounds:{level}"))).unwrap_or(0) * penalty)
        .sum();
    (total + sheet.int(&field("penalty_relief")).unwrap_or(0)).min(0)
}

pub fn fatigue_penalty(r: &Records, sheet: &SheetData) -> i64 {
    let lost = usize::try_from(sheet.int(&field("fatigue_lost")).unwrap_or(0)).unwrap_or(0);
    let penalty = r.fatigue.penalties.get(lost).or_else(|| r.fatigue.penalties.last()).copied().unwrap_or(0);
    (penalty + sheet.int(&field("penalty_relief")).unwrap_or(0)).min(0)
}

pub fn penalty(r: &Records, sheet: &SheetData) -> i64 {
    wound_penalty(r, sheet) + fatigue_penalty(r, sheet)
}

pub fn incapacitated(r: &Records, sheet: &SheetData) -> bool {
    let lost = usize::try_from(sheet.int(&field("fatigue_lost")).unwrap_or(0)).unwrap_or(0);
    sheet.int(&field("dead")).unwrap_or(0) > 0
        || sheet.int(&field("wounds:incapacitated")).unwrap_or(0) > 0
        || lost + 1 >= r.fatigue.levels.len()
}

pub fn initiative_total(sheet: &SheetData, stress_die: i64) -> i64 {
    let r = records::builtin();
    sheet.int(&field("qik")).unwrap_or(0) + sheet.int(&field("weapon_initiative")).unwrap_or(0)
        - sheet.int(&field("burden")).unwrap_or(0)
        + penalty(r, sheet)
        + stress_die
}

pub fn ability_xp(score: u32) -> u32 {
    5 * score * (score + 1) / 2
}

pub fn art_xp(score: u32) -> u32 {
    score * (score + 1) / 2
}

pub fn score(xp: u32, cost: fn(u32) -> u32) -> u32 {
    (0..).find(|n| cost(n + 1) > xp).unwrap_or(0)
}

pub fn with_affinity(xp: u32, affinity: bool) -> u32 {
    if affinity { xp + xp.div_ceil(2) } else { xp }
}

pub fn spend_for(needed: u32, affinity: bool) -> u32 {
    (0..=needed).find(|s| with_affinity(*s, affinity) >= needed).unwrap_or(needed)
}

pub fn summa_gain(xp: u32, level: u32, quality: u32, affinity: bool, cost: fn(u32) -> u32) -> Option<u32> {
    let cap = cost(level);
    if xp >= cap {
        return None;
    }
    Some(with_affinity(quality, affinity).min(cap - xp))
}

pub fn wound(r: &Records, excess: i64, size: i64) -> Option<usize> {
    if excess <= 0 {
        return None;
    }
    let band = (r.wounds.first_band + size).max(1);
    let level = usize::try_from((excess - 1) / band).unwrap_or(usize::MAX);
    Some(level.min(r.wounds.order.len() - 1))
}

pub fn ability_cap(r: &Records, age: u32, affinity: bool) -> u32 {
    let cap = r.rules.ability_caps.iter().find(|[under, _]| age < *under).map_or(5, |[_, cap]| *cap);
    cap + if affinity { r.rules.affinity_cap_bonus } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ars::records::builtin;

    #[test]
    fn scores_follow_the_experience_tables() {
        assert_eq!((ability_xp(1), ability_xp(2), ability_xp(5)), (5, 15, 75));
        assert_eq!((art_xp(1), art_xp(5), art_xp(10)), (1, 15, 55));
        assert_eq!(score(75, ability_xp), 5);
        assert_eq!(score(74, ability_xp), 4);
        assert_eq!(score(15, art_xp), 5);
        assert_eq!(with_affinity(5, true), 8);
        assert_eq!(spend_for(10, true), 7);
    }

    #[test]
    fn a_summa_teaches_its_quality_up_to_its_level() {
        assert_eq!(summa_gain(0, 5, 10, false, art_xp), Some(10));
        assert_eq!(summa_gain(10, 5, 10, false, art_xp), Some(5), "stops at the Level");
        assert_eq!(summa_gain(15, 5, 10, false, art_xp), None);
        assert_eq!(summa_gain(0, 10, 10, true, art_xp), Some(15));
    }

    #[test]
    fn wounds_band_by_size() {
        let r = builtin();
        assert_eq!(wound(r, 0, 0), None);
        assert_eq!(wound(r, 5, 0), Some(0));
        assert_eq!(wound(r, 6, 0), Some(1));
        assert_eq!(wound(r, 16, 0), Some(3));
        assert_eq!(wound(r, 21, 0), Some(4));
        assert_eq!(wound(r, 5, -1), Some(1), "Size -1 moves every boundary down one");
        assert_eq!(wound(r, 99, 0), Some(4));
    }
}
