use super::*;
use isocosm_system::ars::records::Attack;

pub(super) fn perform(table: &mut Table, deed: &Deed, params: &Params) -> Result<String, String> {
    let (actor, id) = table.actor(deed)?;
    match deed.verb {
        Verb::Roll => roll(table, actor, id, params),
        Verb::Attack => attack(table, actor, id, params),
        Verb::Rest => rest(table, actor, id),
        _ => recover(table, actor, id, params),
    }
}

fn roll(table: &mut Table, actor: u64, id: TokenId, params: &Params) -> Result<String, String> {
    table.able(id)?;
    let characteristic = params.required("characteristic", "a Characteristic")?.to_owned();
    let ability = params.words("ability").to_owned();
    let r = table.records();
    if !r.characteristics.iter().any(|c| c.id == characteristic) {
        return Err("choose a Characteristic".into());
    }
    let mut label = r.name(&characteristic);
    if !ability.is_empty() && ability != "none" {
        let known = r.ability(&ability).ok_or("that Ability is not in the selected books")?;
        if rules::score_of(table.sheet(id)?, &ability) == 0 && known.kind != "general" {
            return Err(format!("{} may not be used untrained", known.name));
        }
        label = format!("{label} + {}", known.name);
    }
    let confidence = table.confidence(id, params.number("confidence", 0, 0, 5))?;
    let sheet = table.sheet(id)?;
    let trained = if ability.is_empty() || ability == "none" { 0 } else { rules::score_of(sheet, &ability) };
    let modifier = sheet.int(&ars::field(&characteristic)).unwrap_or(0) + trained
        + i64::from(params.flag("specialty")) + rules::penalty(table.records(), sheet)
        + params.number("modifier", 0, -50, 50) + confidence;
    let die = if params.flag("stressed") {
        table.stress(u32::try_from(params.number("botch", 1, 0, 20)).unwrap_or(1))
    } else {
        rules::simple_die(&mut table.state.rng)
    };
    let total = if die.botch { 0 } else { modifier + die.value };
    let ease = params.number("ease", 0, 0, 100);
    let name = table.name(actor);
    table.record(format!("{name}: {label}"), format!("die {modifier:+}"), &die, total);
    let verdict = if die.botch {
        "; a botch".into()
    } else if ease == 0 {
        String::new()
    } else if total >= ease {
        format!("; succeeds against Ease Factor {ease}")
    } else {
        format!("; fails against Ease Factor {ease}")
    };
    Ok(format!("{name} rolls {label}: {total}{verdict}"))
}

struct Strike {
    with: String,
    attack: i64,
    damage: i64,
}

fn listed(table: &Table, sheet: &SheetData) -> Vec<Attack> {
    sheet.text(&ars::field("source")).and_then(|id| table.records().creature(id))
        .map(|c| c.attacks.clone()).unwrap_or_default()
}

fn strike(table: &Table, sheet: &SheetData, chosen: &str) -> Result<Strike, String> {
    let r = table.records();
    if let Some(entry) = listed(table, sheet).into_iter().find(|a| a.name == chosen) {
        let (Some(attack), Some(damage)) = (entry.attack, entry.damage) else {
            return Err(format!("{} is not an attack", entry.name));
        };
        return Ok(Strike { with: entry.name, attack, damage });
    }
    let weapon = r.weapon(chosen).ok_or("that weapon is not in the selected books")?;
    if !matches!(weapon.id.as_str(), "fist" | "kick") && !rules::flagged(sheet, &format!("weapon:{}", weapon.id)) {
        return Err(format!("{} is not carried", weapon.name));
    }
    if weapon.shield {
        return Err("a shield adds to Defense; attack with a weapon".into());
    }
    let int = |key: &str| sheet.int(&ars::field(key)).unwrap_or(0);
    Ok(Strike {
        with: weapon.name.clone(),
        attack: int("dex") + rules::score_of(sheet, &weapon.ability) + weapon.attack,
        damage: int("str") + weapon.damage,
    })
}

pub(crate) fn defense(r: &records::Records, sheet: &SheetData) -> i64 {
    if let Some(creature) = sheet.text(&ars::field("source")).and_then(|id| r.creature(id)) {
        return creature.attacks.iter().filter_map(|a| a.defense).max().unwrap_or(0);
    }
    let shield: i64 = r.weapons.iter()
        .filter(|w| w.shield && rules::flagged(sheet, &format!("weapon:{}", w.id)))
        .map(|w| w.defense).max().unwrap_or(0);
    let held = r.weapons.iter()
        .filter(|w| !w.shield && !w.missile && (w.id == "fist" || rules::flagged(sheet, &format!("weapon:{}", w.id))))
        .map(|w| rules::score_of(sheet, &w.ability) + w.defense).max().unwrap_or(0);
    sheet.int(&ars::field("qik")).unwrap_or(0) + held + shield
}

fn attack(table: &mut Table, actor: u64, id: TokenId, params: &Params) -> Result<String, String> {
    table.able(id)?;
    let target: u64 = params.required("target", "whom to attack")?.parse().map_err(|_| "choose a target from the list")?;
    if target == actor {
        return Err("choose someone else to attack".into());
    }
    let other = token(target)?;
    if table.sheet(other).map_err(|_| "the target has no Ars sheet")?.int("ars:dead").unwrap_or(0) > 0 {
        return Err("the target is already dead".into());
    }
    let weapon = params.required("weapon", "a weapon")?;
    let strike = strike(table, table.sheet(id)?, weapon)?;
    let confidence = table.confidence(id, params.number("confidence", 0, 0, 5))?;
    let botch = u32::try_from(params.number("botch", 1, 0, 20)).unwrap_or(1);
    let penalty = rules::penalty(table.records(), table.sheet(id)?);
    let attack = strike.attack + penalty + confidence + params.number("modifier", 0, -50, 50);
    let thrown = table.stress(botch);
    let attack = if thrown.botch { 0 } else { attack + thrown.value };
    let held = table.sheet(other)?;
    let guard = defense(table.records(), held) + rules::penalty(table.records(), held);
    let parried = table.stress(1);
    let guard = if parried.botch { 0 } else { guard + parried.value };
    let (name, foe) = (table.name(actor), table.name(target));
    table.record(format!("{name}: attack with {}", strike.with), "attack total".into(), &thrown, attack);
    table.record(format!("{foe}: defense"), "defense total".into(), &parried, guard);
    let advantage = attack - guard;
    if thrown.botch || advantage <= 0 {
        let botched = if thrown.botch { " and botches" } else { "" };
        return Ok(format!("{name} misses {foe} with {} (attack {attack}, defense {guard}){botched}", strike.with));
    }
    let soak = table.soak(other)?;
    let wound = table.hurt(target, strike.damage + advantage, soak)?;
    Ok(format!("{name} hits {foe} with {} (attack {attack}, defense {guard}): {wound}", strike.with))
}

fn rest(table: &mut Table, actor: u64, id: TokenId) -> Result<String, String> {
    let sheet = table.sheet_mut(id)?;
    let lost = sheet.int(&ars::field("fatigue_lost")).unwrap_or(0);
    if lost == 0 {
        return Err("this character is already fresh".into());
    }
    sheet.set_int(ars::field("fatigue_lost"), lost - 1);
    Ok(format!("{} rests and recovers one Fatigue level", table.name(actor)))
}

const RECOVERY: [(&str, i64, i64, Option<&str>, &str); 3] = [
    ("light", 4, 10, None, "medium"),
    ("medium", 6, 12, Some("light"), "heavy"),
    ("heavy", 9, 15, Some("medium"), "incapacitated"),
];

fn shift(sheet: &mut SheetData, level: &str, by: i64) {
    let key = ars::field(&format!("wounds:{level}"));
    let count = sheet.int(&key).unwrap_or(0) + by;
    sheet.set_int(key, count.max(0));
}

fn recover(table: &mut Table, actor: u64, id: TokenId, params: &Params) -> Result<String, String> {
    let wound = params.required("wound", "a Wound")?.to_owned();
    let sheet = table.sheet(id)?;
    if sheet.int(&ars::field(&format!("wounds:{wound}"))).unwrap_or(0) <= 0 {
        return Err("there is no such Wound".into());
    }
    let stored = ars::field(&format!("recovery:{wound}"));
    let bonus = params.number("modifier", 0, -20, 40);
    let base = sheet.int(&ars::field("sta")).unwrap_or(0) + sheet.int(&stored).unwrap_or(0) + bonus;
    let die = table.stress(1);
    let total = if die.botch { 0 } else { base + die.value };
    let name = table.name(actor);
    table.record(format!("{name}: recovery from a {wound} Wound"), format!("die {base:+}"), &die, total);
    if wound == "incapacitated" {
        return incapacitated(table, actor, id, total);
    }
    let (_, stable, improve, better, worse) = *RECOVERY.iter().find(|row| row.0 == wound).ok_or("that Wound does not heal by rest")?;
    let sheet = table.sheet_mut(id)?;
    let outcome = if total >= improve {
        shift(sheet, &wound, -1);
        sheet.set_int(stored, 0);
        match better {
            Some(level) => {
                shift(sheet, level, 1);
                format!("improves to a {level} Wound")
            },
            None => "heals".into(),
        }
    } else if total >= stable {
        sheet.set_int(&stored, sheet.int(&stored).unwrap_or(0) + 3);
        "is stable, and the next roll gains 3".into()
    } else {
        shift(sheet, &wound, -1);
        shift(sheet, worse, 1);
        sheet.set_int(stored, 0);
        format!("worsens to {worse}")
    };
    Ok(format!("{name}'s {wound} Wound {outcome} (recovery total {total})"))
}

fn incapacitated(table: &mut Table, actor: u64, id: TokenId, total: i64) -> Result<String, String> {
    let name = table.name(actor);
    if total <= 0 {
        table.sheet_mut(id)?.set_int(ars::field("dead"), 1);
        native(table.session, Command::Kill { entity: actor })?;
        return Ok(format!("{name} dies of their Wounds (recovery total {total})"));
    }
    let sheet = table.sheet_mut(id)?;
    let stored = ars::field("recovery:incapacitated");
    let outcome = if total >= 9 {
        shift(sheet, "incapacitated", -1);
        shift(sheet, "heavy", 1);
        sheet.set_int(stored, 0);
        "comes round with a heavy Wound"
    } else {
        sheet.set_int(&stored, sheet.int(&stored).unwrap_or(0) - 1);
        "lingers, and the next roll loses 1"
    };
    Ok(format!("{name} {outcome} (recovery total {total})"))
}
