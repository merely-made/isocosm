use super::*;
use isocosm_system::ars::records::Spell;

struct Casting<'a> {
    technique: &'a str,
    form: &'a str,
    requisites: &'a [String],
}

fn casting_score(r: &records::Records, sheet: &SheetData, arts: &Casting, params: &Params) -> i64 {
    let art = |id: &str| rules::score_of(sheet, id);
    let te = rules::lowest(r, arts.technique, arts.requisites, art);
    let fo = rules::lowest(r, arts.form, arts.requisites, art);
    let mut total = te + fo + if params.flag("focus") { te.min(fo) } else { 0 };
    total += sheet.int(&ars::field("sta")).unwrap_or(0) + rules::penalty(r, sheet)
        + params.number("aura", 0, -20, 20) + params.number("modifier", 0, -50, 50)
        - rules::encumbrance(r, sheet);
    let deficient = [arts.technique, arts.form].iter()
        .any(|a| rules::flagged(sheet, &format!("deficient:{a}")));
    if deficient { total.div_euclid(2) } else { total }
}

fn target_of(table: &Table, caster: u64, params: &Params) -> Result<(Option<u64>, String), String> {
    let place = params.words("place");
    let chosen = params.words("target");
    if !place.is_empty() {
        return Ok((None, format!("at {place}")));
    }
    match chosen {
        "" | "self" => Ok((Some(caster), "on themself".into())),
        "none" => Ok((None, "with no one as its target".into())),
        other => {
            let body: u64 = other.parse().map_err(|_| "choose a target from the list")?;
            table.sheet(token(body)?).map_err(|_| "the target has no Ars sheet")?;
            Ok((Some(body), format!("on {}", table.name(body))))
        },
    }
}

fn resistance(table: &Table, target: u64, form: &str) -> Result<Option<i64>, String> {
    let sheet = table.sheet(token(target)?)?;
    let might = sheet.int(&ars::field("might")).unwrap_or(0);
    if might > 0 {
        return Ok(Some(might));
    }
    if sheet.text(&ars::field("type")) != Some("magus") {
        return Ok(None);
    }
    Ok(Some(rules::score_of(sheet, form) + 5 * rules::score_of(sheet, "parma-magica")))
}

fn penetration(table: &Table, id: TokenId, caster: u64, target: Option<u64>, form: &str, margin: i64,
    personal: bool, params: &Params) -> Result<String, String> {
    let sheet = table.sheet(id)?;
    let connection = params.number("connection", 0, 0, 12);
    let total = margin + rules::score_of(sheet, "penetration") * (1 + connection);
    let Some(target) = target else { return Ok(format!("; Penetration {total}")) };
    if personal && target == caster {
        return Ok(String::new());
    }
    Ok(match resistance(table, target, form)? {
        None => String::new(),
        Some(resists) if total > resists => format!("; Penetration {total} beats Magic Resistance {resists}"),
        Some(resists) => format!("; Penetration {total} does not beat Magic Resistance {resists}, so it has no effect on them"),
    })
}

fn take_vis(table: &mut Table, art: &str, pawns: i64) -> Result<(), String> {
    let pawns = u32::try_from(pawns).map_err(|_| "vis")?;
    if pawns == 0 {
        return Ok(());
    }
    let name = table.records().name(art);
    let covenant = table.state.covenant.as_mut().ok_or("the covenant holds no vis")?;
    let held = covenant.charter.vis.get_mut(art).filter(|held| **held >= pawns)
        .ok_or_else(|| format!("this needs {pawns} pawns of {name} vis, which the covenant does not hold"))?;
    *held -= pawns;
    Ok(())
}

pub(super) fn perform(table: &mut Table, deed: &Deed, params: &Params) -> Result<String, String> {
    let (actor, id) = table.actor(deed)?;
    table.able(id)?;
    if deed.verb == Verb::Spontaneous {
        return spontaneous(table, actor, id, params);
    }
    let chosen = if deed.about.is_empty() { params.required("spell", "a spell")? } else { &deed.about };
    let sheet = table.sheet(id)?;
    if !rules::flagged(sheet, &format!("spell:{chosen}")) {
        return Err("this magus has not learned that spell".into());
    }
    let spell = table.records().spell(chosen).ok_or("that spell is not in the selected books")?.clone();
    formulaic(table, actor, id, &spell, params)
}

fn formulaic(table: &mut Table, actor: u64, id: TokenId, spell: &Spell, params: &Params) -> Result<String, String> {
    let (target, aimed) = target_of(table, actor, params)?;
    let confidence = table.confidence(id, params.number("confidence", 0, 0, 5))?;
    let sheet = table.sheet(id)?;
    let r = table.records();
    let level = sheet.int(&ars::field(&format!("level:{}", spell.id))).unwrap_or(i64::from(spell.level));
    let mut score = casting_score(r, sheet, &Casting { technique: &spell.technique, form: &spell.form,
        requisites: &spell.requisites }, params) + confidence;
    let pawns = params.number("vis", 0, 0, 50);
    let vis_art = if params.words("vis_art") == "technique" { &spell.technique } else { &spell.form };
    if pawns > rules::score_of(sheet, vis_art) {
        return Err("no more pawns of vis may be used than the Art's score".into());
    }
    if spell.ritual {
        score += rules::score_of(sheet, "artes-liberales") + rules::score_of(sheet, "philosophiae");
    }
    let needed = if spell.ritual { (level + 4) / 5 } else { 0 };
    if pawns > 0 || needed > 0 {
        if needed > rules::score_of(sheet, vis_art) {
            return Err(format!("this ritual needs {needed} pawns, more than the Art's score allows"));
        }
        take_vis(table, vis_art, needed.max(pawns))?;
    }
    let boost = 2 * if spell.ritual { (pawns - needed).max(0) } else { pawns };
    let botch = u32::try_from(params.number("botch", 1, 0, 20) + pawns).unwrap_or(1);
    let die = if spell.ritual || params.flag("stressed") {
        table.stress(botch)
    } else {
        rules::simple_die(&mut table.state.rng)
    };
    let total = if die.botch { 0 } else { score + boost + die.value };
    let name = table.name(actor);
    table.record(format!("{name}: {}", spell.name), format!("casting total against level {level}"), &die, total);
    let margin = total - level;
    let (cast, fatigue) = if spell.ritual {
        match margin {
            0.. => (true, 1),
            -5..=-1 => (true, 2),
            -10..=-6 => (true, 3),
            -15..=-11 => (false, 4),
            _ => (false, 5),
        }
    } else {
        match margin {
            0.. => (true, 0),
            -10..=-1 => (true, 1),
            _ => (false, 1),
        }
    };
    let cast = cast && !die.botch;
    let kind = if spell.ritual { "performs the ritual" } else { "casts" };
    let mut note = if cast {
        format!("{name} {kind} {} {aimed} (casting total {total} against level {level})", spell.name)
    } else {
        format!("{name} fails to cast {} (casting total {total} against level {level})", spell.name)
    };
    if die.botch {
        note.push_str("; a botch, for the GM to describe");
    }
    if cast {
        note.push_str(&penetration(table, id, actor, target, &spell.form, margin,
            spell.range.starts_with("Per"), params)?);
    }
    note.push_str(&table.tire(id, fatigue)?);
    if cast {
        note.push_str(&effect(table, actor, id, target, spell, level, total)?);
    }
    Ok(note)
}

fn effect(table: &mut Table, actor: u64, id: TokenId, target: Option<u64>, spell: &Spell, level: i64, total: i64)
    -> Result<String, String> {
    let catalog = table.catalog;
    let narrated = "; the table describes what happens".to_owned();
    let Some(procedure) = spell.procedure.clone() else { return Ok(narrated) };
    let defs = &catalog.effects;
    let kind = defs.get(&procedure)?.kind;
    let Some(target) = target else { return Ok(narrated) };
    if kind == isocosm_system::active_effects::Kind::Weapon {
        return Ok(narrated);
    }
    let willing = target == actor || super::super::controls(table.session, table.access, target);
    let request = Cast {
        request_id: format!("table:{}:{}:{}", table.session.sim.state().tick, table.access.participant.0, table.state.entries_made()),
        definition: procedure,
        caster: id,
        target: Target::Creature(token(target)?),
        rank: u8::try_from(level).map_err(|_| "spell level")?,
        size_change: if kind == isocosm_system::active_effects::Kind::Size { 1 } else { 0 },
        willing,
        ruling: Some(format!("casting total {total}")),
        resisted: false,
    };
    let context = WorldCast {
        clock: clock(table.session), in_combat:false,
        check_range: &|_,_,feet| {
            if actor == target {return Ok(())}
            super::super::frame::reach_with(table.state, table.session, table.sections,
                table.access, actor, target, &[], &mut |start,end,scale| {
                    let cells=(0..3).map(|a|start[a].abs_diff(end[a])).max().unwrap_or(0);
                    if scale==0 || cells.saturating_mul(5)>u64::from(feet)*u64::from(scale) {
                        return Err("The spell cannot reach that far.".into());
                    }
                    Ok((cells.div_ceil(u64::from(scale)) as u32,format!("spell reach: {cells} cells")))
                }).map(|_|())
        },
    };
    let mut spare = table.state.rng.clone();
    let receipt = cast_in_world(table.map, &table.state.inventories, defs, &request, &context, &mut spare)?;
    let by = cosmograph::schema::EditBy::Effect { effect: super::super::world::use_id(table.session, table.state), caster: actor };
    let world = super::super::world::emitted(table.session, table.sections, table.state, actor, target, &receipt.world, by)?;
    Ok(format!(": {}{world}", receipt.outcome))
}

fn spontaneous(table: &mut Table, actor: u64, id: TokenId, params: &Params) -> Result<String, String> {
    let technique = params.required("technique", "a Technique")?.to_owned();
    let form = params.required("form", "a Form")?.to_owned();
    let r = table.records();
    if r.art(&technique).is_none_or(|a| a.kind != "technique") || r.art(&form).is_none_or(|a| a.kind != "form") {
        return Err("choose a Technique and a Form".into());
    }
    if rules::score_of(table.sheet(id)?, "parma-magica") == 0 && table.sheet(id)?.text(&ars::field("type")) != Some("magus") {
        return Err("only a magus casts spontaneous magic".into());
    }
    let (target, aimed) = target_of(table, actor, params)?;
    let confidence = table.confidence(id, params.number("confidence", 0, 0, 5))?;
    let sheet = table.sheet(id)?;
    let score = casting_score(table.records(), sheet, &Casting { technique: &technique, form: &form, requisites: &[] }, params)
        + confidence;
    let tiring = params.flag("fatiguing");
    let die = if tiring {
        table.stress(u32::try_from(params.number("botch", 1, 0, 20)).unwrap_or(1))
    } else {
        rules::Die { value: 0, faces: Vec::new(), botch: false }
    };
    let total = if die.botch { 0 } else if tiring { (score + die.value).div_euclid(2) } else { score.div_euclid(5) };
    let level = params.number("level", 0, 0, 100);
    let name = table.name(actor);
    let label = format!("{} {}", table.records().name(&technique), table.records().name(&form));
    table.record(format!("{name}: spontaneous {label}"), "spontaneous casting total".into(), &die, total);
    let what = params.words("effect");
    let what = if what.is_empty() { String::new() } else { format!(" to {what}") };
    let cast = !die.botch && total >= level && total > 0;
    let mut note = if cast {
        format!("{name} casts spontaneous {label} magic{what} {aimed} (reaches level {total})")
    } else {
        format!("{name} fails at spontaneous {label} magic{what} (reaches level {total}, needs {level})")
    };
    if die.botch {
        note.push_str("; a botch, for the GM to describe");
    }
    if cast {
        note.push_str(&penetration(table, id, actor, target, &form, total - level, false, params)?);
        note.push_str("; the table describes what happens");
    }
    note.push_str(&table.tire(id, i64::from(tiring))?);
    Ok(note)
}
