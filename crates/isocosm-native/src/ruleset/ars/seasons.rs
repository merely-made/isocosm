use super::*;
use isocosm_system::ars::rules::{ability_xp, art_xp, score, with_affinity};

const AGING_AGE: i64 = 35;

pub(super) fn perform(table: &mut Table, deed: &Deed, params: &Params) -> Result<String, String> {
    match deed.verb {
        Verb::Name | Verb::Member | Verb::Vis | Verb::Text => covenant(table, deed, params),
        Verb::Aging => aging(table, deed, params),
        Verb::Teach => offer_to_teach(table, deed),
        _ => activity(table, deed, params),
    }
}

fn charter<'a>(table: &'a mut Table<'_>) -> &'a mut Charter {
    &mut table.state.covenant.get_or_insert_with(Covenant::default).charter
}

fn covenant(table: &mut Table, deed: &Deed, params: &Params) -> Result<String, String> {
    table.gm()?;
    let tick = table.session.sim.state().tick;
    match deed.verb {
        Verb::Name => {
            let name = params.words("name").to_owned();
            let year = params.number("year", charter::FOUNDING_YEAR, 1, 3000);
            let season = params.words("season").to_owned();
            let season = table.records().time.season_names.iter().position(|s| *s == season).unwrap_or(0);
            let held = charter(table);
            held.name = name.clone();
            held.year = year;
            held.season = u32::try_from(season).unwrap_or(0);
            held.epoch = tick;
            let label = table.records().time.season_names[season].clone();
            Ok(format!("GM ruling: the covenant is {}, and it is {label} {year}", if name.is_empty() { "unnamed" } else { &name }))
        },
        Verb::Member => {
            let body: u64 = params.required("member", "a character")?.parse().map_err(|_| "choose from the list")?;
            let id = token(body)?;
            table.sheet(id)?;
            let name = table.name(body);
            let held = charter(table);
            if held.members.remove(&id) {
                Ok(format!("{name} leaves the covenant"))
            } else {
                held.members.insert(id);
                Ok(format!("{name} joins the covenant"))
            }
        },
        Verb::Vis => {
            let art = params.required("art", "an Art")?.to_owned();
            if table.records().art(&art).is_none() {
                return Err("choose an Art".into());
            }
            let change = params.number("pawns", 0, -500, 500);
            let name = table.records().name(&art);
            let held = charter(table).vis.entry(art).or_default();
            let now = i64::from(*held) + change;
            *held = u32::try_from(now).map_err(|_| "the covenant does not hold that much")?;
            Ok(format!("GM ruling: the covenant now holds {now} pawns of {name} vis"))
        },
        _ => {
            let spell = params.required("spell", "a spell")?.to_owned();
            let entry = table.records().spell(&spell).ok_or("that spell is not in the selected books")?;
            let level = if entry.general {
                u32::try_from(params.number("level", 5, 5, 75)).unwrap_or(5)
            } else {
                entry.level
            };
            let name = entry.name.clone();
            charter(table).texts.insert(spell, level);
            Ok(format!("GM ruling: the library gains a laboratory text for {name}, level {level}"))
        },
    }
}

fn busy(table: &Table, id: TokenId) -> bool {
    table.state.covenant.as_ref().is_some_and(|c| c.studies.contains_key(&id) || c.charter.works.contains_key(&id))
}

fn lab_total(table: &Table, id: TokenId, technique: &str, form: &str, requisites: &[String], aura: i64) -> Result<i64, String> {
    let sheet = table.sheet(id)?;
    let r = table.records();
    let art = |a: &str| rules::score_of(sheet, a);
    Ok(rules::lowest(r, technique, requisites, art) + rules::lowest(r, form, requisites, art)
        + sheet.int(&ars::field("int")).unwrap_or(0) + rules::score_of(sheet, "magic-theory") + aura)
}

fn learned_score(table: &Table, id: TokenId, subject: &str) -> Result<u32, String> {
    Ok(u32::try_from(table.sheet(id)?.int(&ars::field(subject)).unwrap_or(0)).unwrap_or(0))
}

struct Plan {
    work: Work,
    teacher: Option<TokenId>,
    words: String,
}

fn activity(table: &mut Table, deed: &Deed, params: &Params) -> Result<String, String> {
    let (actor, id) = table.actor(deed)?;
    table.able(id)?;
    if busy(table, id) {
        return Err("one activity a season: this character is already busy".into());
    }
    let now = table.session.sim.state().tick;
    let until = now.checked_add(season_ticks_for(table.session, table.records())).ok_or("clock overflow")?;
    let plan = plan(table, deed.verb, actor, id, params, until)?;
    let name = table.name(actor);
    let covenant = table.state.covenant.get_or_insert_with(Covenant::default);
    if let Some(teacher) = plan.teacher {
        covenant.charter.works.insert(teacher, Work { kind: "teaching".into(), subject: "teaching".into(),
            quality: 2, limit: None, until, open: false });
    }
    covenant.charter.works.insert(id, plan.work);
    Ok(format!("{name} begins a season {}; it ends after a season of downtime", plan.words))
}

fn teacher(table: &Table, actor: u64, params: &Params) -> Result<(u64, TokenId), String> {
    let body: u64 = params.required("teacher", "a teacher")?.parse().map_err(|_| "choose a teacher from the list")?;
    if body == actor {
        return Err("choose someone else to learn from".into());
    }
    let id = token(body)?;
    table.sheet(id).map_err(|_| "the teacher has no Ars sheet")?;
    if offers_to_teach(table, id) {
        return Ok((body, id));
    }
    table.mine(body).map_err(|_| "their player has not offered to teach this season")?;
    if busy(table, id) {
        return Err("the teacher is already busy this season".into());
    }
    Ok((body, id))
}

fn offers_to_teach(table: &Table, id: TokenId) -> bool {
    table.state.covenant.as_ref().and_then(|c| c.charter.works.get(&id)).is_some_and(|work| work.open)
}

fn offer_to_teach(table: &mut Table, deed: &Deed) -> Result<String, String> {
    let (actor, id) = table.actor(deed)?;
    let name = table.name(actor);
    if offers_to_teach(table, id) {
        charter(table).works.remove(&id);
        return Ok(format!("{name} no longer offers to teach"));
    }
    table.able(id)?;
    if busy(table, id) {
        return Err("one activity a season: this character is already busy".into());
    }
    let now = table.session.sim.state().tick;
    let until = now.checked_add(season_ticks_for(table.session, table.records())).ok_or("clock overflow")?;
    let work = Work { kind: "teaching".into(), subject: "teaching".into(), quality: 2, limit: None, until, open: true };
    charter(table).works.insert(id, work);
    Ok(format!("{name} offers to teach for a season"))
}

fn subject(table: &Table, params: &Params) -> Result<(String, String, bool), String> {
    let subject = params.required("subject", "what to work on")?.to_owned();
    let r = table.records();
    let art = r.art(&subject).is_some();
    if !art && r.ability(&subject).is_none() {
        return Err("choose an Art or Ability".into());
    }
    let name = r.name(&subject);
    Ok((subject, name, art))
}

fn plan(table: &Table, verb: Verb, actor: u64, id: TokenId, params: &Params, until: u64) -> Result<Plan, String> {
    let work = |kind: &str, subject: String, quality: i64, limit: Option<u32>| Work {
        kind: kind.into(), subject, quality: u32::try_from(quality.max(0)).unwrap_or(0), limit, until, open: false,
    };
    let bonus = table.sheet(id)?.int(&ars::field("teaching_bonus")).unwrap_or(0);
    Ok(match verb {
        Verb::Practice => {
            let (subject, name, art) = subject(table, params)?;
            if art {
                return Err("Arts are not learned by practice".into());
            }
            Plan { work: work("practice", subject, 4, None), teacher: None, words: format!("practising {name}") }
        },
        Verb::Expose => {
            let (subject, name, _) = subject(table, params)?;
            Plan { work: work("exposure", subject, 2, None), teacher: None, words: format!("of work that teaches {name} by exposure") }
        },
        Verb::Train => {
            let (subject, name, art) = subject(table, params)?;
            if art {
                return Err("Arts are not learned by training".into());
            }
            let (body, master) = teacher(table, actor, params)?;
            let limit = learned_score(table, master, &subject)?;
            if limit < 2 || limit <= learned_score(table, id, &subject)? {
                return Err("the master needs a score of at least 2, higher than the pupil's".into());
            }
            Plan { work: work("training", subject, i64::from(limit) + 3 + bonus, Some(limit)), teacher: Some(master),
                words: format!("training in {name} under {}", table.name(body)) }
        },
        Verb::Lesson => {
            let (subject, name, art) = subject(table, params)?;
            let (body, master) = teacher(table, actor, params)?;
            let limit = learned_score(table, master, &subject)?;
            let least = if art { 5 } else { 2 };
            if limit < least || limit <= learned_score(table, id, &subject)? {
                return Err(format!("the teacher needs a score of at least {least}, higher than the pupil's"));
            }
            let sheet = table.sheet(master)?;
            let quality = sheet.int(&ars::field("com")).unwrap_or(0) + rules::score_of(sheet, "teaching") + 3 + 6 + bonus;
            Plan { work: work("teaching", subject, quality, Some(limit)), teacher: Some(master),
                words: format!("of lessons in {name} from {}", table.name(body)) }
        },
        Verb::Extract => {
            if table.sheet(id)?.text(&ars::field("type")) != Some("magus") {
                return Err("only a magus can extract vis".into());
            }
            let total = lab_total(table, id, "creo", "vim", &[], params.number("aura", 0, 0, 10))?;
            if total <= 0 || params.number("aura", 0, 0, 10) == 0 {
                return Err("extracting vis needs a Magic aura and a Lab Total above zero".into());
            }
            Plan { work: work("extraction", "vim".into(), (total + 9) / 10, None), teacher: None, words: "extracting Vim vis".into() }
        },
        _ => {
            let chosen = params.required("spell", "a spell")?.to_owned();
            let spell = table.records().spell(&chosen).ok_or("that spell is not in the selected books")?;
            if table.sheet(id)?.text(&ars::field("type")) != Some("magus") {
                return Err("only a magus learns spells".into());
            }
            if rules::flagged(table.sheet(id)?, &format!("spell:{chosen}")) {
                return Err("that spell is already known".into());
            }
            let aura = params.number("aura", 0, -20, 20);
            let mine = lab_total(table, id, &spell.technique, &spell.form, &spell.requisites, aura)?;
            let (level, master, from) = if verb == Verb::Learn {
                let (body, master) = teacher(table, actor, params)?;
                let held = table.sheet(master)?;
                if !rules::flagged(held, &format!("spell:{chosen}")) {
                    return Err("the teacher does not know that spell".into());
                }
                let level = held.int(&ars::field(&format!("level:{chosen}"))).unwrap_or(i64::from(spell.level));
                if lab_total(table, master, &spell.technique, &spell.form, &spell.requisites, aura)? < level {
                    return Err("the teacher's Lab Total is below the spell's level".into());
                }
                (level, Some(master), table.name(body))
            } else {
                let level = table.state.covenant.as_ref().and_then(|c| c.charter.texts.get(&chosen))
                    .ok_or("the library holds no laboratory text for that spell")?;
                (i64::from(*level), None, "a laboratory text".into())
            };
            if mine < level {
                return Err(format!("a Lab Total of {mine} is below the spell's level of {level}"));
            }
            Plan { work: work("spell", chosen.clone(), level, None), teacher: master,
                words: format!("learning {} from {from}", spell.name) }
        },
    })
}

pub(super) fn complete(table: &mut Table, actor: u64, id: TokenId) -> Result<String, String> {
    let now = table.session.sim.state().tick;
    let work = table.state.covenant.as_ref().and_then(|c| c.charter.works.get(&id)).ok_or("no season's work under way")?.clone();
    if now < work.until {
        return Err("the season has not passed yet; propose downtime first".into());
    }
    let name = table.name(actor);
    let note = match work.kind.as_str() {
        _ if work.open => format!("no one came to learn from {name} this season"),
        "extraction" => {
            let held = charter(table).vis.entry(work.subject.clone()).or_default();
            *held = held.saturating_add(work.quality);
            format!("{name} extracts {} pawns of {} vis", work.quality, table.records().name(&work.subject))
        },
        "spell" => {
            let spell = table.records().spell(&work.subject).ok_or("unknown spell")?.clone();
            let sheet = table.sheet_mut(id)?;
            sheet.fields.insert(ars::field(&format!("spell:{}", spell.id)), FieldValue::Bool(true));
            if spell.general {
                sheet.set_int(ars::field(&format!("level:{}", spell.id)), i64::from(work.quality));
            }
            if let Some(procedure) = &spell.procedure {
                sheet.fields.insert(format!("known:{procedure}"), FieldValue::Bool(true));
            }
            format!("{name} has learned {}", spell.name)
        },
        _ if work.subject == "teaching" => gain(table, id, "teaching", 2, None, &name)?,
        _ => gain(table, id, &work.subject, work.quality, work.limit, &name)?,
    };
    charter(table).works.remove(&id);
    Ok(note)
}

fn gain(table: &mut Table, id: TokenId, subject: &str, quality: u32, limit: Option<u32>, name: &str) -> Result<String, String> {
    let art = table.records().art(subject).is_some();
    let called = table.records().name(subject);
    let sheet = table.sheet_mut(id)?;
    let cost = if art { art_xp as fn(u32) -> u32 } else { ability_xp };
    let key = ars::field(&format!("xp:{subject}"));
    let held = u32::try_from(sheet.int(&key).unwrap_or(0)).unwrap_or(0);
    let affinity = rules::flagged(sheet, &format!("affinity:{subject}"));
    let mut xp = held.saturating_add(with_affinity(quality, affinity));
    if let Some(limit) = limit {
        xp = xp.min(cost(limit)).max(held);
    }
    sheet.set_int(key, i64::from(xp));
    let now = score(xp, cost);
    sheet.set_int(ars::field(subject), i64::from(now));
    Ok(format!("{name} gains {} experience in {called}, now {now}", xp - held))
}

fn aging(table: &mut Table, deed: &Deed, params: &Params) -> Result<String, String> {
    let (actor, id) = table.actor(deed)?;
    let tick = table.session.sim.state().tick;
    let ticks = season_ticks_for(table.session, table.records());
    let seasons = table.records().time.seasons_per_year;
    let held = table.state.covenant.as_ref().map(|c| c.charter.clone()).unwrap_or_default();
    let (year, season) = held.now(tick, ticks, seasons);
    if season + 1 != table.records().time.season_names.len() {
        return Err("aging is rolled in winter".into());
    }
    let sheet = table.sheet(id)?;
    let age = age(sheet, table.session);
    if age < AGING_AGE {
        return Err(format!("aging rolls start at {AGING_AGE}"));
    }
    if sheet.int(&ars::field("aged_year")) == Some(year) {
        return Err("this winter's aging roll is already made".into());
    }
    let die = table.stress(0);
    let living = params.number("living", 0, -2, 2);
    let longevity = params.number("longevity", 0, 0, 40);
    let total = die.value + (age + 9) / 10 - living - longevity;
    let name = table.name(actor);
    table.record(format!("{name}: aging"), "aging total".into(), &die, total);
    let chosen = params.words("characteristic");
    let chosen = if chosen.is_empty() { "sta" } else { chosen }.to_owned();
    if !table.records().characteristics.iter().any(|c| c.id == chosen) {
        return Err("choose a Characteristic".into());
    }
    let points: Vec<(String, i64)> = match total {
        10..=12 => vec![(chosen.clone(), 1)],
        14 => vec![("qik".into(), 1)],
        15 => vec![("sta".into(), 1)],
        16 => vec![("per".into(), 1)],
        17 => vec![("pre".into(), 1)],
        18 => vec![("str".into(), 1), ("sta".into(), 1)],
        19 => vec![("dex".into(), 1), ("qik".into(), 1)],
        20 => vec![("com".into(), 1), ("pre".into(), 1)],
        21 => vec![("int".into(), 1), ("per".into(), 1)],
        _ => Vec::new(),
    };
    let breakdown = total == 13 || total >= 22;
    let sheet = table.sheet_mut(id)?;
    sheet.set_int(ars::field("aged_year"), year);
    if total < 3 {
        return Ok(format!("{name} shows no apparent aging this winter (aging total {total})"));
    }
    let apparent = ars::field("apparent_age");
    let looks = sheet.int(&apparent).unwrap_or(AGING_AGE);
    sheet.set_int(apparent, looks + 1);
    let decrepit = ars::field("decrepitude_xp");
    let mut decrepitude = u32::try_from(sheet.int(&decrepit).unwrap_or(0)).unwrap_or(0);
    let mut points = points;
    if breakdown {
        let needed = ability_xp(score(decrepitude, ability_xp) + 1).saturating_sub(decrepitude);
        points.push((chosen, i64::from(needed)));
    }
    let mut changes = Vec::new();
    for (characteristic, count) in points {
        decrepitude = decrepitude.saturating_add(u32::try_from(count).unwrap_or(0));
        let key = ars::field(&format!("aging:{characteristic}"));
        let mut aging = sheet.int(&key).unwrap_or(0) + count;
        let mut value = sheet.int(&ars::field(&characteristic)).unwrap_or(0);
        while aging > value.abs() {
            aging -= value.abs() + 1;
            value -= 1;
            changes.push(format!("{characteristic} falls to {value:+}"));
        }
        sheet.set_int(key, aging);
        sheet.set_int(ars::field(&characteristic), value);
        changes.push(format!("{count} aging points"));
    }
    sheet.set_int(decrepit, i64::from(decrepitude));
    let mut note = format!("{name} ages (aging total {total})");
    if !changes.is_empty() {
        note = format!("{note}: {}", changes.join(", "));
    }
    if breakdown {
        let crisis = rules::simple_die(&mut table.state.rng);
        let total = crisis.value + (age + 9) / 10 + i64::from(score(decrepitude, ability_xp));
        table.record(format!("{name}: aging crisis"), "crisis total".into(), &crisis, total);
        let outcome = match total {
            ..=8 => "bedridden for a week",
            9..=14 => "bedridden for a month",
            15 => "a minor illness: Stamina roll of 3 to survive",
            16 => "a serious illness: Stamina roll of 6 to survive",
            17 => "a major illness: Stamina roll of 9 to survive",
            18 => "a critical illness: Stamina roll of 12 to survive",
            _ => "a terminal illness, unless magic intervenes",
        };
        note = format!("{note}; aging crisis: {outcome}");
    }
    Ok(note)
}
