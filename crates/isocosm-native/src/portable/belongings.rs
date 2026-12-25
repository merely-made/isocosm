use super::character::{bindings, called, locate, own};
use super::waiting;
use super::*;
use crate::ruleset::{self, State};

pub(super) fn carried_items(state: &State, token: TokenId) -> Option<ItemsFile> {
    let inventory = state.inventories.get(&token)?.clone();
    let weapon_damage = state
        .weapon_damage
        .iter()
        .filter(|(id, _)| inventory.items.contains_key(*id))
        .map(|(id, dice)| (id.clone(), dice.clone()))
        .collect();
    Some(ItemsFile {
        inventory,
        weapon_damage,
    })
}

pub(super) fn belongings(
    cx: &Ctx,
    session: &Session,
    sections: &BTreeMap<String, Vec<u8>>,
    body: Id,
) -> Result<(String, ItemsFile), String> {
    locate(&bindings(sections)?, body)?;
    own(cx, session, body)?;
    let items = State::read(sections)?
        .and_then(|state| carried_items(&state, ruleset::token(body).ok()?))
        .filter(|items| !items.inventory.items.is_empty())
        .ok_or("that character carries nothing")?;
    Ok((
        called(session, body).unwrap_or_else(|| "Unnamed".into()),
        items,
    ))
}

pub(super) fn give(
    session: &Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    body: Id,
    items: &ItemsFile,
    replace: bool,
) -> Result<(), String> {
    let held = &items.inventory;
    let token = ruleset::token(body)?;
    let mut state = match State::read(sections)? {
        Some(state) => state,
        None => State::new(session.sim.genesis().seed),
    };
    let mut fresh = state.inventories.remove(&token).unwrap_or_default();
    if replace {
        for id in std::mem::take(&mut fresh).items.keys() {
            state.weapon_damage.remove(id);
        }
    }
    if fresh.items.len() + held.items.len() > MOST_ITEMS {
        return Err("that is more than one character can carry".into());
    }
    let mut ids = BTreeMap::new();
    for (old, item) in &held.items {
        let id = ItemId(format!("brought:{}", state.next_item));
        state.next_item = state
            .next_item
            .checked_add(1)
            .ok_or("item identity overflow")?;
        let mut item = item.clone();
        item.id = id.clone();
        fresh.items.insert(id.clone(), item);
        if let Some(dice) = items.weapon_damage.get(old) {
            state.weapon_damage.insert(id.clone(), dice.clone());
        }
        ids.insert(old.clone(), id);
    }
    for (slot, old) in &held.equipped {
        if let Some(id) = ids.get(old) {
            fresh.equipped.entry(*slot).or_insert_with(|| id.clone());
        }
    }
    state.inventories.insert(token, fresh);
    state.store(sections)
}

pub(super) fn equip(
    cx: &Ctx,
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    onto: Option<Id>,
    items: &ItemsFile,
) -> Result<String, String> {
    let body = onto.ok_or("choose a character to give these to first")?;
    let (key, binding) = locate(&bindings(sections)?, body)?;
    own(cx, session, body)?;
    ranges::items(items)?;
    let who = called(session, body).unwrap_or_else(|| "that character".into());
    if cx.gm() {
        ruleset::playing(session, body)?;
        give(session, sections, body, items, false)?;
        return Ok(format!("Gave the items to {who}."));
    }
    let mut ledger = Ledger::read(sections)?;
    ledger.characters.entry(key).or_insert_with(|| Kept {
        id: cosmograph::digest(&("isocosm.identity", cx.campaign, &binding.arrival_entry)),
        ..Kept::default()
    });
    let mut change = ledger.waiting.get(&body).cloned().unwrap_or_default();
    change.added = Some(items.clone());
    waiting::hold(&mut ledger, body, change)?;
    ledger.write(sections)?;
    Ok(format!("Those items for {who} are waiting for the GM."))
}

pub(super) fn apply_sheet(
    session: &Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    body: Id,
    file: &SheetFile,
) -> Result<Option<SheetFile>, String> {
    if file.edition != ruleset::edition(sections)? {
        return Ok(Some(file.clone()));
    }
    let token = ruleset::token(body)?;
    let mut state = match State::read(sections)? {
        Some(state) => state,
        None => State::new(session.sim.genesis().seed),
    };
    state.sheets.insert(token, file.sheet.clone());
    if let Some(draft) = &file.creation {
        state.drafts.insert(token, draft.clone());
    }
    state.store(sections)?;
    Ok(None)
}
