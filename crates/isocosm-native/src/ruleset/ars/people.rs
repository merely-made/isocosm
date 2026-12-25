use super::*;
use isocosm_system::ars::make;

pub(super) fn perform(table: &mut Table, deed: &Deed, params: &Params) -> Result<String, String> {
    match deed.verb {
        Verb::Template | Verb::Creature => create(table, deed, params),
        Verb::Pick => pick(table, deed, params),
        _ => {
            let (actor, id) = table.actor(deed)?;
            match deed.verb {
                Verb::Arm => arm(table, actor, id, params),
                Verb::Wear => wear(table, actor, id, params),
                _ => note(table, actor, id, params),
            }
        },
    }
}

fn create(table: &mut Table, deed: &Deed, params: &Params) -> Result<String, String> {
    let actor = deed.actor.ok_or("choose a body")?;
    let creature = deed.verb == Verb::Creature;
    if creature {
        table.gm()?;
    }
    let id = if creature { token(actor)? } else { table.mine(actor)? };
    if table.map.sheets.contains_key(&id) || table.state.drafts.contains_key(&id) {
        return Err("this body already has a character or a draft".into());
    }
    let chosen = params.required(if creature { "creature" } else { "template" }, "one from the list")?;
    let typed = params.words("name");
    let r = &table.catalog.records;
    let (mut sheet, printed) = if creature {
        let c = r.creature(chosen).ok_or("that creature is not in the selected books")?;
        let name = if typed.is_empty() { c.name.clone() } else { typed.to_owned() };
        (make::creature_sheet(r, c, &name), c.name.clone())
    } else {
        let t = r.template(chosen).ok_or("that template is not in the selected books")?;
        let name = if typed.is_empty() { t.name.clone() } else { typed.to_owned() };
        (make::template_sheet(r, t, &name), t.name.clone())
    };
    let now = i64::try_from(table.session.sim.state().tick).map_err(|_| "clock overflow")?;
    sheet.set_int(ars::field("made"), now);
    let name = sheet.text("name").unwrap_or_default().to_owned();
    table.map.set_sheet(id, sheet);
    Ok(format!("{name} enters play from the {printed} entry"))
}

fn pick(table: &mut Table, deed: &Deed, params: &Params) -> Result<String, String> {
    let (actor, id) = table.actor(deed)?;
    let value = params.required("value", "one from the list")?;
    let draft = unfinished(table.state, table.map, id)?;
    readable(&table.catalog.records, draft)?;
    let made = draft::choose(&table.catalog.records, draft, &deed.about, value)?;
    Ok(format!("{} chose {} for {}", character_name(table.session, actor), made.label, made.title))
}

fn arm(table: &mut Table, actor: u64, id: TokenId, params: &Params) -> Result<String, String> {
    let chosen = params.required("weapon", "a weapon or shield")?;
    let r = &table.catalog.records;
    let weapon = r.weapon(chosen).ok_or("that weapon is not in the selected books")?;
    let sheet = table.map.sheets.get_mut(&id).ok_or("no finished Ars character")?;
    let key = ars::field(&format!("weapon:{}", weapon.id));
    let carried = sheet.fields.get(&key) == Some(&FieldValue::Bool(true));
    if carried {
        sheet.fields.remove(&key);
    } else {
        sheet.fields.insert(key, FieldValue::Bool(true));
    }
    rules::refresh_gear(r, sheet);
    let name = weapon.name.clone();
    Ok(format!("{} {} {name}", table.name(actor), if carried { "puts away" } else { "takes up" }))
}

fn wear(table: &mut Table, actor: u64, id: TokenId, params: &Params) -> Result<String, String> {
    let chosen = params.required("armor", "a kind of armour")?;
    let full = params.flag("full");
    let r = &table.catalog.records;
    let sheet = table.map.sheets.get_mut(&id).ok_or("no finished Ars character")?;
    let note = if chosen == "none" {
        sheet.fields.remove(&ars::field("armor"));
        sheet.fields.remove(&ars::field("armor_full"));
        "takes off their armour".to_owned()
    } else {
        let armor = r.armour(chosen).ok_or("that armour is not in the selected books")?;
        sheet.set_text(ars::field("armor"), armor.id.as_str());
        sheet.fields.insert(ars::field("armor_full"), FieldValue::Bool(full));
        format!("puts on {} {} armour", if full { "full" } else { "partial" }, armor.name.to_lowercase())
    };
    rules::refresh_gear(r, sheet);
    Ok(format!("{} {note}", table.name(actor)))
}

fn note(table: &mut Table, actor: u64, id: TokenId, params: &Params) -> Result<String, String> {
    let kind = params.words("kind");
    let subject = params.required("name", "what to write")?.to_owned();
    let score = params.number("score", 0, -6, 10);
    let remove = params.flag("remove");
    let (prefix, label) = match kind {
        "reputation" => ("reputation", "Reputation"),
        "equipment" => ("item", "item"),
        _ => ("personality", "Personality Trait"),
    };
    let key = ars::field(&format!("{prefix}:{subject}"));
    let sheet = table.sheet_mut(id)?;
    if remove {
        sheet.fields.remove(&key).ok_or("there is no such entry")?;
        return Ok(format!("{} loses the {label} {subject}", table.name(actor)));
    }
    sheet.set_int(key, score);
    Ok(format!("{} records the {label} {subject} {score:+}", table.name(actor)))
}
