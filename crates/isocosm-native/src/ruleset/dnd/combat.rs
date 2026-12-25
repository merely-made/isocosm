use super::*;

const FINESSE: [&str; 6] = ["dagger", "dart", "rapier", "scimitar", "shortsword", "whip"];
const LONG_REACH: [&str; 5] = ["glaive", "halberd", "lance", "pike", "whip"];
const SHOT: [(&str, u64, u64); 9] = [
    ("shortbow", 80, 320),
    ("longbow", 150, 600),
    ("crossbow-light", 80, 320),
    ("crossbow-heavy", 100, 400),
    ("crossbow-hand", 30, 120),
    ("sling", 30, 120),
    ("blowgun", 25, 100),
    ("dart", 20, 60),
    ("net", 5, 15),
];
const THROWN: [(&str, u64, u64); 6] = [
    ("dagger", 20, 60),
    ("handaxe", 20, 60),
    ("javelin", 30, 120),
    ("light-hammer", 20, 60),
    ("spear", 20, 60),
    ("trident", 20, 60),
];

#[derive(Clone, Debug)]
pub(crate) struct Offence {
    pub with: String,
    pub name: String,
    pub to_hit: i64,
    pub damage: String,
    reach: u64,
    range: Option<(u64, u64)>,
    score: i64,
    weapon: Option<ItemId>,
}

impl Offence {
    pub(crate) fn summary(&self) -> String {
        let reach = match self.range {
            Some((near, far)) => format!("range {near}/{far} ft"),
            None => format!("reach {} ft", self.reach),
        };
        let flat = |part: &str| part.parse::<i64>().ok();
        let damage = match self.damage.rsplit_once(['+', '-']) {
            Some((first, more)) if self.damage.contains('-') => flat(first).zip(flat(more)).map(|(a, b)| a - b),
            Some((first, more)) => flat(first).zip(flat(more)).map(|(a, b)| a + b),
            None => None,
        };
        let damage = damage.map_or_else(|| self.damage.clone(), |held| held.max(0).to_string());
        format!("{:+} to hit, {damage} damage, {reach}", self.to_hit)
    }

    fn allows(&self, feet: u64) -> Option<bool> {
        if feet <= self.reach {
            return Some(false);
        }
        self.range.filter(|(_, far)| feet <= *far).map(|(near, _)| feet > near)
    }
}

fn distances(text: &str, word: &str) -> Option<(u64, u64)> {
    let rest = &text[text.find(word)? + word.len()..];
    let number = rest.trim_start().split(|c: char| !(c.is_ascii_digit() || c == '/')).next()?;
    let (near, far) = number.split_once('/').unwrap_or((number, number));
    Some((near.parse().ok()?, far.parse().ok()?))
}

fn with_bonus(dice: &str, bonus: i64) -> String {
    match bonus {
        0 => dice.to_owned(),
        _ => format!("{dice}{bonus:+}"),
    }
}

pub(crate) fn offences(sheet: &SheetData, inventory: Option<&Inventory>) -> Vec<Offence> {
    let score = |ability: &str| sheet.int(ability).unwrap_or(10);
    let prof = sheet.int("prof").unwrap_or(2);
    let mut out = Vec::new();
    if let Some(monster) = sheet.text("creature").and_then(monster) {
        for (index, action) in monster.actions.iter().enumerate() {
            let (Some(to_hit), Some(damage)) = (action.to_hit, action.damage.as_deref()) else { continue };
            let Some(dice) = damage.split_whitespace().next() else { continue };
            let desc = action.desc.to_lowercase();
            let range = distances(&desc, "range ");
            let reach = distances(&desc, "reach ").map_or(if range.is_some() { 0 } else { 5 }, |(near, _)| near);
            out.push(Offence {
                with: format!("creature:{index}"),
                name: action.name.clone(),
                to_hit: i64::from(to_hit),
                damage: dice.to_owned(),
                reach,
                range,
                score: 10,
                weapon: None,
            });
        }
    }
    if let Some(inventory) = inventory
        && let Some(item_id) = inventory.equipped.get(&EquipmentSlot::MainHand)
        && let Some(held) = inventory.items.get(item_id)
        && let Some(record) = item(&held.template)
        && record.category == "Weapon"
        && let Some(dice) = record.detail.split_whitespace().next()
        && isocosm_core::roll(dice, &mut Rng::new(1)).is_some()
    {
        let key = record.key.as_str();
        let shot = SHOT.iter().find(|(id, ..)| *id == key);
        let ability = if FINESSE.contains(&key) {
            score("str").max(score("dex"))
        } else if shot.is_some() {
            score("dex")
        } else {
            score("str")
        };
        out.push(Offence {
            with: "weapon".into(),
            name: held.name.clone(),
            to_hit: modifier(ability) + prof,
            damage: with_bonus(dice, modifier(ability)),
            reach: match shot {
                Some(_) => 0,
                None if LONG_REACH.contains(&key) => 10,
                None => 5,
            },
            range: shot.or_else(|| THROWN.iter().find(|(id, ..)| *id == key)).map(|(_, near, far)| (*near, *far)),
            score: ability,
            weapon: Some(item_id.clone()),
        });
    }
    out.push(Offence {
        with: "unarmed".into(),
        name: "Unarmed strike".into(),
        to_hit: modifier(score("str")) + prof,
        damage: with_bonus("1", modifier(score("str"))),
        reach: 5,
        range: None,
        score: score("str"),
        weapon: None,
    });
    out
}

pub(crate) fn armor_class(sheet: &SheetData, inventory: Option<&Inventory>) -> i64 {
    let worn = |slot| {
        let inventory = inventory?;
        item(&inventory.items.get(inventory.equipped.get(&slot)?)?.template)
    };
    let dex = modifier(sheet.int("dex").unwrap_or(10));
    let base = worn(EquipmentSlot::Body)
        .and_then(|armor| {
            let ac: i64 = armor.detail.strip_prefix("AC ")?.trim().parse().ok()?;
            Some(ac + match armor.key.as_str() {
                "padded-armor" | "leather-armor" | "studded-leather-armor" => dex,
                "hide-armor" | "chain-shirt" | "scale-mail" | "breastplate" | "half-plate-armor" => dex.min(2),
                _ => 0,
            })
        })
        .unwrap_or_else(|| sheet.int("ac").unwrap_or(10));
    base + if worn(EquipmentSlot::OffHand).is_some_and(|shield| shield.key == "shield") { 2 } else { 0 }
}

pub(crate) fn feet(from: [i64; 3], to: [i64; 3], cells_per_square: u32) -> u64 {
    let cells = (0..3).map(|axis| from[axis].abs_diff(to[axis])).max().unwrap_or(0);
    cells.saturating_mul(FEET_PER_SQUARE as u64).div_ceil(u64::from(cells_per_square.max(1)))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn reaches(
    state: &State,
    session: &Session,
    sections: &BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    actor: u64,
    target: u64,
    offence: &Offence,
    payload: &[u8],
) -> Result<(u32, String, bool), String> {
    let mut long = false;
    let (squares, ruling) = frame::reach_with(state, session, sections, access, actor, target, payload,
        &mut |start, end, scale| {
            let away = feet(start, end, scale);
            long = offence.allows(away).ok_or_else(|| {
                format!("{away} feet is too far for {}", offence.name)
            })?;
            let squares = u32::try_from(away.div_ceil(FEET_PER_SQUARE as u64)).map_err(|_| "distance overflow")?;
            Ok((squares, format!("{away} feet away")))
        })?;
    Ok((squares, ruling, long))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn strike(
    state: &mut State,
    map: &mut MapDocument,
    session: &mut Session,
    sections: &BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    actor: u64,
    target: u64,
    with: &str,
    ruled: bool,
    lean: Lean,
    payload: &[u8],
) -> Result<(String, Vec<RollRecord>), String> {
    let a = frame::authorize(session, access, actor)?;
    let b = super::super::token(target)?;
    if actor == target {
        return Err("choose someone else to attack".into());
    }
    let attacker_name = super::super::character_name(session, actor);
    let sheet = map.sheet(a).ok_or("the attacker has no character sheet")?;
    if down(sheet) {
        return Err("this character cannot act".into());
    }
    require_able(map, a, &attacker_name)?;
    let Some(target_sheet) = map.sheet(b) else {
        return Err("the target has no character sheet".into());
    };
    if dead(target_sheet) {
        return Err("the target is dead".into());
    }
    let fallen = character(target_sheet) && down(target_sheet);
    let available = offences(sheet, state.inventories.get(&a));
    let offence = match with {
        "" => available.iter().find(|o| o.weapon.is_some()).or_else(|| available.first()),
        _ => available.iter().find(|o| o.with == with),
    }
    .ok_or("that attack is not available")?
    .clone();
    let built;
    let ruling_payload = if ruled {
        frame::dm(access)?;
        if state.cells_per_square.is_some() {
            return Err("distance is measured on this table".into());
        }
        built = frame::ruling(1, "GM ruled the bodies within five feet with a clear path by choosing Rule within reach and attack");
        built.as_slice()
    } else {
        payload
    };
    let (distance, ruling, long) =
        reaches(state, session, sections, access, actor, target, &offence, ruling_payload)?;
    if let (Some(item), Some(inventory)) = (&offence.weapon, state.inventories.get(&a)) {
        frame::unmarked(sections, inventory, item)?;
    }
    let adjacent = distance <= 1;
    let melee = offence.reach > 0 && !long && u64::from(distance) * FEET_PER_SQUARE as u64 <= offence.reach;
    let reaction = combatant(state, a).is_some() && !current(state, a);
    if reaction {
        if access.seat != Seat::Dm && !melee {
            return Err(format!("it is not {attacker_name}'s turn"));
        }
        if access.seat != Seat::Dm && state.turns.get(&b).is_some_and(|turn| turn.disengaged) {
            return Err("that target disengaged and provokes no opportunity attack".into());
        }
        if melee {
            spend_reaction(state, access, a, &attacker_name)
                .map_err(|_| format!("it is not {attacker_name}'s turn and their reaction is used"))?;
        }
    } else {
        let count = if offence.with.starts_with("creature:") {
            map.sheet(a).and_then(|sheet| sheet.text("creature")).and_then(monster).map_or(1, |m| multiattack(&m))
        } else {
            1
        };
        spend_attack(state, access, a, &attacker_name, count)?;
    }
    let helped = state.turns.get_mut(&a).and_then(|turn| turn.helper.take()).is_some();
    let (advantage, disadvantage) = attack_lean(state, map, a, b, adjacent, long);
    let lean = lean.combine(advantage || helped, disadvantage);
    let inventory = offence.weapon.as_ref().and_then(|_| state.inventories.get(&a));
    let mut system = srd_5e();
    let spec = system.actions.iter_mut().find(|a| a.key == "attack")
        .and_then(|a| a.target.as_mut()).ok_or("the attack rule is missing")?;
    spec.damage = if offence.with.starts_with("creature:") {
        offence.damage.clone()
    } else {
        offence.damage.split(['+', '-']).next().unwrap_or("1").to_owned()
    };
    spec.range = u32::MAX;
    let mut attacker = system.effective_map_sheet(map, a, map.sheet(a).ok_or("no sheet")?, inventory)?;
    let prof = attacker.int("prof").unwrap_or(2);
    let extra = attacker.int("attack_bonus").unwrap_or(0);
    attacker.set_int("str", offence.score);
    attacker.set_int("attack_bonus", extra + offence.to_hit - modifier(offence.score) - prof);
    let held = state.inventories.get(&b);
    let mut defender = system.effective_map_sheet(map, b, map.sheet(b).ok_or("no sheet")?, held)?;
    let ac = armor_class(&defender, held);
    defender.set_int("ac", ac);
    if fallen {
        defender.set_int("hp_current", 1);
    }
    let distance = i32::try_from(distance).map_err(|_| "distance overflow")?;
    let mut attempt = || {
        system
            .resolve_action("attack", a, &attacker, (0, 0), b, &defender, (distance, 0), &mut state.rng)
            .map_err(|e| format!("attack refused: {e:?}"))
    };
    let mut result = attempt()?;
    let mut dice = result.attack.dice.clone();
    if lean != Lean::Normal {
        let second = attempt()?;
        dice.extend(second.attack.dice.iter().copied());
        let higher = second.attack.total > result.attack.total;
        let lower = second.attack.total < result.attack.total;
        if (lean == Lean::Advantage && higher) || (lean == Lean::Disadvantage && lower) {
            result = second;
        }
        result.attack.expr = format!("{}, {}", result.attack.expr,
            if lean == Lean::Advantage { "advantage" } else { "disadvantage" });
        result.attack.dice = dice.clone();
    }
    let mut rolls = vec![result.attack.clone()];
    let natural = result.hit && result.degree >= 2;
    let automatic = result.hit && !natural && adjacent && (has(map, b, "paralyzed") || has(map, b, "unconscious"));
    let critical = natural || automatic;
    let mut after = String::new();
    if let Some(mut damage) = result.damage {
        if automatic
            && let Some(extra) = offence.damage.split(['+', '-']).next().filter(|part| part.contains('d'))
            && let Some((total, faces)) = isocosm_core::roll(extra, &mut state.rng)
        {
            damage.total = damage.total.saturating_add(total);
            damage.dice.extend(faces);
        }
        let amount = u32::try_from(damage.total.max(0)).map_err(|_| "damage overflow")?;
        after = format!("; {amount} damage");
        after.push_str(&frame::hurt(state, map, session, b, amount, &mut rolls)?);
        if critical && fallen
            && let Some(sheet) = map.sheets.get_mut(&b)
            && !dead(sheet)
        {
            after.push_str(if failed(sheet, 1) { "; dies" } else { "; a second failure for the critical hit" });
        }
        rolls.push(damage);
    }
    let by = EditBy::Actor(actor);
    after.push_str(&world::emitted(session, sections, state, actor, target, &result.world, by)?);
    let outcome = if critical { "critical hit" } else if result.hit { "hit" } else { "miss" };
    let name = |id| super::super::character_name(session, id);
    let long = if long { ", at long range" } else { "" };
    let spent = if reaction && melee { ", as an opportunity attack" } else { "" };
    let words = lean.words(&dice);
    Ok((
        format!(
            "{} attacks {} with {}: {outcome}{after}; {ruling}{long}{spent}{words}",
            name(actor), name(target), offence.name
        ),
        rolls,
    ))
}

pub(crate) fn can_attack(session: &Session, access: OrdinaryAccess, state: &State, actor: u64) -> bool {
    controls(session, access, actor)
        && (access.seat == Seat::Dm
            || u32::try_from(actor).is_ok_and(|actor| {
                let id = TokenId(actor);
                combatant(state, id).is_none_or(|turn| current(state, id) || turn.reaction)
            }))
}
