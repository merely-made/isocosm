use super::*;
use cosmograph_overlay::Seat;
use isocosm_campaign::ItemInstance;
use isocosm_system::pf2e::{derive::derive, records};

pub(crate) mod play;

pub(super) fn check(state: &State) -> Result<(), String> {
    let r = records::builtin();
    for draft in state.drafts.values() {
        pf2e::draft::walk(r, draft)?;
    }
    for (id, sheet) in &state.sheets {
        if sheet.system == pf2e::SYSTEM {
            state
                .drafts
                .get(id)
                .ok_or("a Pathfinder 2e sheet has no creation record")?
                .finished(r)?;
        }
    }
    Ok(())
}

fn unfinished<'a>(state: &'a mut State, map: &MapDocument, id: TokenId) -> Result<&'a mut Draft, String> {
    if map.sheets.contains_key(&id) {
        return Err("this character is already finished".into());
    }
    state.drafts.get_mut(&id).ok_or_else(|| "this body has no creation draft".into())
}

pub(super) fn gm(access: OrdinaryAccess) -> Result<(), String> {
    (access.seat == Seat::Dm).then_some(()).ok_or_else(|| "this needs a GM seat".into())
}

pub(super) const ITEM: &str = "pf2e:";

fn character_build(state: &State, id: TokenId) -> Result<pf2e::draft::Build, String> {
    state.drafts.get(&id).ok_or("no Pathfinder 2e character")?.finished(records::builtin())
}

pub(super) fn apply(
    state: &mut State,
    map: &mut MapDocument,
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    access: OrdinaryAccess,
    action: &Action,
    payload: &[u8],
) -> Result<(String, Vec<RollRecord>), String> {
    use frame::authorize;
    let r = records::builtin();
    let note = match action {
        Action::Create(actor) => {
            let id = authorize(session, access, *actor)?;
            if map.sheets.contains_key(&id) || state.drafts.contains_key(&id) {
                return Err("this body already has a character or a draft".into());
            }
            state.drafts.insert(id, Draft::default());
            format!("Character {actor} starts a Pathfinder character")
        },
        Action::Choose { actor, slot, value } => {
            let id = authorize(session, access, *actor)?;
            let made = unfinished(state, map, id)?.choose(r, slot, value)?;
            format!("Character {actor} chose {} for {}", made.label, made.title)
        },
        Action::Undo(actor) => {
            let id = authorize(session, access, *actor)?;
            let draft = unfinished(state, map, id)?;
            let last = pf2e::draft::walk(r, draft)?.made.pop().ok_or("nothing to take back")?;
            draft.undo()?;
            format!("Character {actor} took back {} for {}", last.label, last.title)
        },
        Action::Finish(actor) => {
            let id = authorize(session, access, *actor)?;
            let build = unfinished(state, map, id)?.finished(r)?;
            let derived = derive(r, &build);
            let mut sheet = SheetData::new(pf2e::SYSTEM);
            sheet.set_text("name", format!("Character {actor}"));
            sheet.set_int("level", derived.level);
            sheet.set_int("hp_current", derived.hp_max);
            sheet.set_int("coins_cp", build.coins);
            map.set_sheet(id, sheet);
            let inventory = state.inventories.entry(id).or_default();
            for (item, quantity) in &build.gear {
                let item_id = ItemId(format!("ruleset:pf2e:{}", state.next_item));
                state.next_item = state.next_item.checked_add(1).ok_or("item identity overflow")?;
                inventory.items.insert(item_id.clone(), ItemInstance {
                    id: item_id,
                    template: format!("{ITEM}{item}"),
                    name: r.items[item].name.clone(),
                    quantity: *quantity,
                    tags: vec![r.items[item].kind.clone()],
                    modifiers: vec![],
                    appearance_layers: vec![], material: None, make: None, condition: None,
                });
            }
            let ancestry = build.ancestry.as_ref().map_or("", |a| r.ancestries[a].name.as_str());
            let class = build.class.as_ref().map_or("", |c| r.classes[c].name.as_str());
            format!(
                "Character {actor} finished as a 1st-level {ancestry} {class} with {} Hit Points; gear is unmarked table equipment",
                derived.hp_max
            )
        },
        Action::Discard(actor) => {
            let id = authorize(session, access, *actor)
                .or_else(|refused| gm(access).map_err(|_| refused).and_then(|()| token(*actor)))?;
            unfinished(state, map, id)?;
            state.drafts.remove(&id);
            format!("Character {actor}'s unfinished draft was discarded")
        },
        Action::GiveItem { actor, item, count } => {
            gm(access)?;
            let id = token(*actor)?;
            if map.sheet(id).is_none() {
                return Err("finish the character first".into());
            }
            let given = give(state, id, item, *count)?;
            format!("Character {actor} received {given} x{count}")
        },
        Action::Heal { target, amount } => {
            gm(access)?;
            let id = token(*target)?;
            if *amount == 0 {
                return Err("healing needs a positive amount".into());
            }
            let most = derive(r, &character_build(state, id)?).hp_max;
            let sheet = map.sheets.get_mut(&id).ok_or("finish the character first")?;
            if sheet.int("dead").unwrap_or(0) > 0 {
                return Err("healing cannot bring back the dead".into());
            }
            let healed = sheet.int("hp_current").unwrap_or(0).saturating_add(i64::from(*amount)).min(most);
            sheet.set_int("hp_current", healed);
            if sheet.int("dying").unwrap_or(0) > 0 {
                sheet.set_int("wounded", sheet.int("wounded").unwrap_or(0) + 1);
            }
            sheet.set_int("dying", 0);
            sheet.set_int("unconscious", 0);
            format!("Character {target} heals to {healed} Hit Points")
        },
        _ => return play::apply(state, map, session, sections, access, action, payload),
    };
    Ok((note, Vec::new()))
}

fn give(state: &mut State, id: TokenId, key: &str, count: u32) -> Result<String, String> {
    let item = records::builtin().items.get(key).ok_or("that item is not in the equipment list")?;
    if !(1..=999).contains(&count) {
        return Err("give between 1 and 999".into());
    }
    let template = format!("{ITEM}{key}");
    let inventory = state.inventories.entry(id).or_default();
    if let Some(held) = inventory.items.values_mut().find(|held| held.template == template) {
        held.quantity = held.quantity.checked_add(count).ok_or("too many of those")?;
        return Ok(item.name.clone());
    }
    let item_id = ItemId(format!("ruleset:pf2e:{}", state.next_item));
    state.next_item = state.next_item.checked_add(1).ok_or("item identity overflow")?;
    state.inventories.entry(id).or_default().items.insert(item_id.clone(), ItemInstance {
        id: item_id,
        template,
        name: item.name.clone(),
        quantity: count,
        tags: vec![item.kind.clone()],
        modifiers: vec![],
        appearance_layers: vec![], material: None, make: None, condition: None,
    });
    Ok(item.name.clone())
}
