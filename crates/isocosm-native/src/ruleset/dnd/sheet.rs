use super::*;

fn creature_sheet(key: &str) -> Result<SheetData, String> {
    let monster = monster(key).ok_or("that creature is not in the bestiary")?;
    let mut sheet = blank_sheet();
    sheet.fields.extend(monster_sheet(&monster).fields);
    sheet.set_text("creature", monster.key);
    Ok(sheet)
}

fn edited(sheet: &mut SheetData, numbers: &BTreeMap<String, i64>, flags: &BTreeMap<String, bool>)
    -> Result<(), String> {
    for (key, value) in numbers {
        let (field, value, range) = match key.as_str() {
            "level" => ("level".to_owned(), *value, 1..=20),
            "str" | "dex" | "con" | "int" | "wis" | "cha" => (key.clone(), *value, 1..=30),
            "armor_class" => ("ac".to_owned(), *value, 1..=40),
            "hit_points" => ("hp_current".to_owned(), *value, 0..=2000),
            "most_hit_points" => ("hp_max".to_owned(), *value, 1..=2000),
            "speed" => ("speed".to_owned(), *value / FEET_PER_SQUARE, 0..=40),
            "proficiency" => ("prof".to_owned(), *value, 0..=10),
            "constitution_save" => ("con_save_bonus".to_owned(), *value, -20..=20),
            other => {
                let rank = other
                    .strip_prefix("slot_")
                    .and_then(|rank| rank.parse::<u8>().ok())
                    .filter(|rank| SLOTS.contains(rank))
                    .ok_or("that is not part of the sheet")?;
                (format!("slot:{rank}"), *value, 0..=20)
            },
        };
        if !range.contains(&value) {
            return Err("one of those numbers is out of range".into());
        }
        sheet.set_int(field, value);
    }
    for (key, value) in flags {
        let field = match key.as_str() {
            "inorganic" => {
                super::super::spells::set_inorganic(sheet, *value);
                continue;
            },
            "focus" => "material_or_focus".to_owned(),
            other if other.starts_with("save_") => {
                let ability = ABILITIES.iter().find(|(id, _)| other.strip_prefix("save_") == Some(*id))
                    .ok_or("that is not part of the sheet")?.0;
                save_field(ability)
            },
            other => {
                let skill = other
                    .strip_prefix("skill_")
                    .filter(|skill| SKILLS.iter().any(|(id, ..)| id == skill))
                    .ok_or("that is not part of the sheet")?;
                skill_field(skill)
            },
        };
        sheet.fields.insert(field, FieldValue::Bool(*value));
    }
    let most = sheet.int("hp_max").unwrap_or(0);
    if sheet.int("hp_current").unwrap_or(0) > most {
        sheet.set_int("hp_current", most);
    }
    Ok(())
}

fn give(state: &mut State, id: TokenId, key: &str, count: u32) -> Result<String, String> {
    let item = srd_items().into_iter().find(|i| i.key == key).ok_or("that item is not in the catalog")?;
    if !(1..=999).contains(&count) {
        return Err("give between 1 and 999".into());
    }
    let template = format!("{ITEM}{key}");
    let held = state.inventories.get(&id).and_then(|inventory| {
        inventory.items.values().find(|held| held.template == template).map(|held| held.id.clone())
    });
    if let Some(item_id) = held {
        let instance = state.inventories.entry(id).or_default().items.get_mut(&item_id)
            .ok_or("that item is gone")?;
        instance.quantity = instance.quantity.checked_add(count).ok_or("too many of those")?;
        return Ok(item.name);
    }
    let item_id = ItemId(format!("ruleset:weapon:{}", state.next_item));
    state.next_item = state.next_item.checked_add(1).ok_or("item identity overflow")?;
    if item.category == "Weapon"
        && let Some(damage) = item.detail.split_whitespace().next()
        && isocosm_core::roll(damage, &mut Rng::new(1)).is_some()
    {
        state.weapon_damage.insert(item_id.clone(), damage.into());
    }
    state.inventories.entry(id).or_default().items.insert(
        item_id.clone(),
        ItemInstance {
            id: item_id,
            template,
            name: item.name.clone(),
            quantity: count,
            tags: vec![item.category.to_lowercase()],
            modifiers: vec![],
            appearance_layers: vec![],
            material: None,
            make: None,
            condition: None,
        },
    );
    Ok(item.name)
}

pub(crate) fn equip(state: &mut State, id: TokenId, item_id: &ItemId) -> Result<String, String> {
    let inventory = state.inventories.get_mut(&id).ok_or("no inventory")?;
    let held = inventory.items.get(item_id).ok_or("that is not in this character's inventory")?;
    let name = held.name.clone();
    let record = item(&held.template);
    let slot = match record.as_ref().map(|r| (r.category.as_str(), r.key.as_str())) {
        Some(("Armor", "shield")) => EquipmentSlot::OffHand,
        Some(("Armor", _)) => EquipmentSlot::Body,
        Some(("Weapon", _)) | None => EquipmentSlot::MainHand,
        Some(_) => return Err(format!("{name} is carried, not readied")),
    };
    inventory.equipped.insert(slot, item_id.clone());
    Ok(name)
}

pub(crate) fn apply(
    state: &mut State,
    map: &mut MapDocument,
    session: &Session,
    access: OrdinaryAccess,
    action: &Action,
) -> Result<(String, Vec<RollRecord>), String> {
    use frame::{edit, make};
    let name = |id: u64| super::super::character_name(session, id);
    let note = match action {
        Action::Create(actor) | Action::Make { actor, .. } => {
            let token = make(session, access, *actor)?;
            if map.sheets.contains_key(&token) {
                return Err("this character already has a sheet".into());
            }
            let sheet = match action {
                Action::Make { stats, .. } => made(stats)?,
                _ => made(&Stats::default())?,
            };
            map.conditions.remove(&token);
            place(map, token, sheet);
            format!("{} has a new character sheet", name(*actor))
        },
        Action::Creature { actor, creature } => {
            let token = edit(session, access, *actor)?;
            let sheet = creature_sheet(creature)?;
            map.conditions.remove(&token);
            place(map, token, sheet);
            format!("{} now uses the {} statistics", name(*actor), monster(creature).map_or_else(String::new, |m| m.name))
        },
        Action::EditSheet { actor, numbers, flags } => {
            let token = edit(session, access, *actor)?;
            let sheet = map.sheets.get_mut(&token).ok_or("no character sheet")?;
            edited(sheet, numbers, flags)?;
            if numbers.contains_key("hit_points") {
                settle(map, token);
            }
            effects::advance(map, clock(session))?;
            format!("The GM changed {}'s sheet", name(*actor))
        },
        Action::GiveItem { actor, item, count } => {
            let token = edit(session, access, *actor)?;
            if map.sheet(token).is_none() {
                return Err("make a character sheet first".into());
            }
            let given = give(state, token, item, *count)?;
            format!("{} received {given} x{count}", name(*actor))
        },
        Action::Teach { actor, spell, ability } => {
            let token = edit(session, access, *actor)?;
            let sheet = map.sheets.get_mut(&token).ok_or("no character sheet")?;
            let learned = match spell.as_str() {
                "magic-weapon" => {
                    sheet.fields.insert("known:dnd5:magic-weapon".into(), FieldValue::Bool(true));
                    "Magic Weapon"
                },
                "fire-bolt" | "shatter" => {
                    let spell = if spell == "shatter" { super::super::spells::Spell::Shatter }
                        else { super::super::spells::Spell::FireBolt };
                    super::super::spells::set_grant(sheet, spell, Some(&super::super::spells::Grant {
                        ability: ability.clone(),
                        attack_override: None,
                        dc_override: None,
                    }))?;
                    spell.name()
                },
                other => {
                    let learned = super::casting::learn(sheet, other, ability)?;
                    return Ok((format!("{} learned {learned}", name(*actor)), Vec::new()));
                },
            };
            format!("{} learned {learned}", name(*actor))
        },
        Action::Heal { target, amount } => {
            let token = edit(session, access, *target)?;
            if *amount == 0 {
                return Err("healing needs a positive amount".into());
            }
            let sheet = map.sheets.get_mut(&token).ok_or("no character sheet")?;
            if dead(sheet) {
                return Err(format!("{} is dead; the GM can change the sheet", name(*target)));
            }
            let healed = sheet.int("hp_current").unwrap_or(0).saturating_add(i64::from(*amount))
                .min(sheet.int("hp_max").unwrap_or(0));
            sheet.set_int("hp_current", healed);
            settle(map, token);
            effects::advance(map, clock(session))?;
            format!("{} heals to {healed} Hit Points", name(*target))
        },
        _ => return Err("this action does not change a D&D sheet".into()),
    };
    Ok((note, Vec::new()))
}
