use super::belongings::{apply_sheet, give};
use super::*;
use crate::ruleset::{self, State};
use chirograph::IntentEffect;
use cosmograph_host::endpoint::disclosure::{NULL, action, value};
use isocosm_core::table_sheet::{SHEET_VALUE, SheetView};

pub(crate) const ACCEPT: &str = "vtt.file-accept";
pub(crate) const TURN_DOWN: &str = "vtt.file-turn-down";
const MOST_WAITING: usize = 64;
const MOST_BYTES: usize = 256 * 1024;
const NOTE: &str = "Changes from their file are waiting for the GM";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Waiting {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<SheetFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inventory: Option<ItemsFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added: Option<ItemsFile>,
}

impl Waiting {
    pub fn is_empty(&self) -> bool {
        self.sheet.is_none() && self.inventory.is_none() && self.added.is_none()
    }
}

pub(super) fn hold(ledger: &mut Ledger, body: Id, change: Waiting) -> Result<(), String> {
    if change.is_empty() {
        ledger.waiting.remove(&body);
        return Ok(());
    }
    if serde_json::to_vec(&change).map_err(|e| e.to_string())?.len() > MOST_BYTES {
        return Err("that file is too large to wait for the GM".into());
    }
    if !ledger.waiting.contains_key(&body) && ledger.waiting.len() >= MOST_WAITING {
        return Err("too much is already waiting for the GM".into());
    }
    ledger.waiting.insert(body, change);
    Ok(())
}

fn without_name(sheet: &SheetData) -> SheetData {
    let mut sheet = sheet.clone();
    sheet.fields.remove("name");
    sheet
}

pub(super) fn changes_sheet(state: Option<&State>, kept: Option<&SheetFile>, edition: &str, token: TokenId,
    incoming: &SheetFile) -> bool {
    if incoming.edition != edition {
        return kept.is_none_or(|kept| {
            kept.edition != incoming.edition || without_name(&kept.sheet) != without_name(&incoming.sheet)
                || kept.creation != incoming.creation
        });
    }
    let Some(state) = state else { return true };
    let same = state.sheets.get(&token).is_some_and(|held| without_name(held) == without_name(&incoming.sheet));
    let drafted = incoming.creation.as_ref().is_none_or(|draft| state.drafts.get(&token) == Some(draft));
    !(same && drafted)
}

fn contents(items: &ItemsFile) -> Result<Vec<String>, String> {
    let held = &items.inventory;
    let mut out = held.items.iter().map(|(id, item)| {
        let mut item = item.clone();
        item.id = ItemId(String::new());
        let slots: Vec<_> = held.equipped.iter().filter(|(_, held)| *held == id).map(|(slot, _)| slot).collect();
        serde_json::to_string(&(item, items.weapon_damage.get(id), slots)).map_err(|e| e.to_string())
    }).collect::<Result<Vec<_>, _>>()?;
    out.sort();
    Ok(out)
}

pub(super) fn changes_items(current: Option<&ItemsFile>, incoming: &ItemsFile) -> Result<bool, String> {
    let current = current.map(contents).transpose()?.unwrap_or_default();
    Ok(current != contents(incoming)?)
}

pub(super) fn decide(cx: &Ctx, session: &mut Session, sections: &mut BTreeMap<String, Vec<u8>>, body: Id,
    accept: bool) -> Result<String, String> {
    if !cx.gm() {
        return Err("only a GM may decide that".into());
    }
    let mut ledger = Ledger::read(sections)?;
    let change = ledger.waiting.remove(&body).ok_or("nothing is waiting for that character")?;
    let who = session.sim.name_of(body).map(str::trim).filter(|name| !name.is_empty())
        .unwrap_or("that character").to_owned();
    if !accept {
        ledger.write(sections)?;
        return Ok(format!("Turned down the changes for {who}."));
    }
    ruleset::playing(session, body)?;
    if let Some(sheet) = &change.sheet {
        ranges::sheet(sheet)?;
        let game = GameBindings::decode(sections.get(MODE).map_or(&[][..], Vec::as_slice))?;
        let key = game.characters().iter().find(|(_, held)| held.entity == body).map(|(key, _)| key.clone())
            .ok_or("that is not a character of this campaign")?;
        let stored = apply_sheet(session, sections, body, sheet)?;
        ledger.characters.entry(key).or_default().sheet = stored;
    }
    if let Some(items) = &change.inventory {
        ranges::items(items)?;
        give(session, sections, body, items, true)?;
    }
    if let Some(items) = &change.added {
        ranges::items(items)?;
        give(session, sections, body, items, false)?;
    }
    ledger.write(sections)?;
    Ok(format!("Accepted the changes for {who}."))
}

pub(crate) fn offer(built: &mut Built, sections: &BTreeMap<String, Vec<u8>>, access: OrdinaryAccess)
    -> Result<(), String> {
    let ledger = Ledger::read(sections)?;
    for body in ledger.waiting.keys() {
        let id = format!("sheet:{body}");
        let Some(item) = built.items.iter_mut().find(|item| item.id == id) else { continue };
        item.card.values.push(value("From their file", "waiting for the GM"));
        for shown in item.card.values.iter_mut().filter(|shown| shown.label == SHEET_VALUE) {
            let mut view: SheetView = serde_json::from_str(&shown.value).map_err(|e| e.to_string())?;
            view.notes.push(NOTE.into());
            shown.value = serde_json::to_string(&view).map_err(|e| e.to_string())?;
        }
        if access.seat != Seat::Dm {
            continue;
        }
        for (edit, intent, label) in [
            (Edit::Accept(*body), ACCEPT, "Accept the changes from their file"),
            (Edit::TurnDown(*body), TURN_DOWN, "Turn them down"),
        ] {
            item.actions.push(action(intent, label, "", NULL, IntentEffect::DomainTruth));
            built.acts.insert((id.clone(), intent.into()), Act::File(edit));
        }
    }
    Ok(())
}
