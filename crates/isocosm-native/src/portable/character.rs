use super::belongings::{apply_sheet, carried_items, give};
use super::history::{self, Told};
use super::waiting::{self, Waiting};
use super::*;
use crate::endpoint::story::journal::{Entry, Held, Journal, Link, Record};
use crate::native::{self, NewCharacter, OPEN_TAG, RecipeBinding};
use crate::ruleset::{self, State};
use cosmograph::Command;
use isocosm_core::table_files::Existing;
use isocosm_core::table_story::{NAME_LIMIT, TAG_LIMIT, TEXT_LIMIT, WORDS_LIMIT};

const LOOK: &str = "look:";

pub(super) enum Admitted {
    Already(String),
    Done(String),
}

pub(super) fn bindings(sections: &BTreeMap<String, Vec<u8>>) -> Result<GameBindings, String> {
    GameBindings::decode(sections.get(MODE).map_or(&[][..], Vec::as_slice))
}

pub(super) fn locate(game: &GameBindings, body: Id) -> Result<(Key, RecipeBinding), String> {
    game.characters()
        .iter()
        .find(|(_, held)| held.entity == body)
        .map(|(key, held)| (key.clone(), held.clone()))
        .ok_or_else(|| "that is not a character of this campaign".into())
}

pub(super) fn called(session: &Session, body: Id) -> Option<String> {
    let name = session.sim.name_of(body)?.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

pub(super) fn own(cx: &Ctx, session: &Session, body: Id) -> Result<(), String> {
    match cx.plays(session, body) {
        true => Ok(()),
        false => Err("only a GM or the player of that character may do this".into()),
    }
}

fn background(cx: &Ctx, journal: &Journal, about: Option<Id>) -> JournalFile {
    let open = |record: &Record| record.reach.admits(cx.me(), cx.gm(), record.author);
    let names: BTreeMap<u64, (EntryKind, String)> = journal
        .entries()
        .filter(|(record, _)| open(record))
        .map(|(record, entry)| (record.id, (entry.kind, entry.name.clone())))
        .collect();
    let chosen: BTreeSet<u64> = journal
        .entries()
        .filter(|(record, entry)| open(record) && about.is_none_or(|body| entry.body == Some(body)))
        .map(|(record, _)| record.id)
        .collect();
    let entries = journal
        .entries()
        .filter(|(record, _)| chosen.contains(&record.id))
        .map(|(record, entry)| EntryFile {
            kind: entry.kind,
            name: entry.name.clone(),
            text: entry.text.clone(),
            tags: entry.tags.clone(),
            reach: record.reach,
        })
        .collect();
    let links = journal
        .links()
        .filter(|(record, link)| {
            open(record) && (chosen.contains(&link.from) || chosen.contains(&link.to))
        })
        .filter_map(|(record, link)| {
            Some(TieFile {
                from: names.get(&link.from)?.clone(),
                to: names.get(&link.to)?.clone(),
                words: link.words.clone(),
                reach: record.reach,
            })
        })
        .collect();
    JournalFile { entries, links }
}

pub(super) fn bonds(cx: &Ctx, session: &Session, body: Id, kept: &[Bond]) -> Vec<Bond> {
    let mut held: Vec<Bond> = session
        .sim
        .state()
        .relations
        .iter()
        .filter(|r| r.kind != cosmograph::directing::PLAYS)
        .filter_map(|r| {
            let (other, toward) = match (r.subject == body, r.object == body) {
                (true, _) => (r.object, false),
                (_, true) => (r.subject, true),
                _ => return None,
            };
            if !cx.gm() && !cx.bodies.contains(&other) {
                return None;
            }
            Some(Bond {
                kind: r.kind.clone(),
                with: called(session, other)?,
                value: r.value,
                toward,
            })
        })
        .collect();
    for bond in kept {
        if !held.contains(bond) {
            held.push(bond.clone());
        }
    }
    held
}

pub(super) fn remembered(
    cx: &Ctx,
    sections: &mut BTreeMap<String, Vec<u8>>,
    key: &Key,
    binding: &RecipeBinding,
) -> Result<Kept, String> {
    let mut ledger = Ledger::read(sections)?;
    let kept = ledger.characters.entry(key.clone()).or_insert_with(|| Kept {
        id: cosmograph::digest(&("isocosm.identity", cx.campaign, &binding.arrival_entry)),
        ..Kept::default()
    });
    let kept = kept.clone();
    ledger.write(sections)?;
    Ok(kept)
}

pub(super) fn gather(
    cx: &Ctx,
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    body: Id,
) -> Result<CharacterFile, String> {
    let game = bindings(sections)?;
    let (key, binding) = locate(&game, body)?;
    let mine = cx.plays(session, body);
    if !mine && !crate::endpoint::map::glimpses(session, &game, cx.access, body)? {
        return Err("you cannot see that character".into());
    }
    let kept = remembered(cx, sections, &key, &binding)?;
    let name = called(session, body).unwrap_or_else(|| "Unnamed".into());
    let held = session
        .sim
        .state()
        .population
        .get(body)
        .ok_or("that character is gone")?;
    let mut tags = held
        .authored
        .as_ref()
        .map(|a| a.tags.clone())
        .unwrap_or_default();
    let appearance = native::Appearances::read(session)?.of(body).cloned();
    if !mine {
        tags.retain(|tag| tag.starts_with(LOOK));
        let public = Kept {
            id: kept.id.clone(),
            ..Kept::default()
        };
        let chronicle = shared::pack(&history::chronicle(&public, "", &name, &[])?);
        return Ok(CharacterFile {
            id: kept.id,
            name,
            tags,
            appearance,
            chronicle,
            ..CharacterFile::default()
        });
    }
    let shape = BodyFile {
        lineage: binding.lineage.clone(),
        seed: binding.seed,
    };
    let token = ruleset::token(body)?;
    let state = State::read(sections)?;
    let edition = ruleset::edition(sections)?;
    let sheet = state
        .as_ref()
        .and_then(|state| {
            Some(SheetFile {
                edition: edition.clone(),
                sheet: state.sheets.get(&token)?.clone(),
                creation: state.drafts.get(&token).cloned(),
            })
        })
        .or_else(|| kept.sheet.clone());
    let lines = history::lines(cx, session, &key, body, &kept.id, &name);
    let chronicle = history::chronicle(&kept, &binding.lineage, &name, &lines)?;
    let written = background(cx, &Journal::read(session)?, Some(body));
    Ok(CharacterFile {
        id: kept.id.clone(),
        name,
        tags,
        appearance,
        body: Some(shape),
        sheet,
        inventory: state.as_ref().and_then(|state| carried_items(state, token)),
        journal: written,
        bonds: bonds(cx, session, body, &kept.bonds),
        chronicle: shared::pack(&chronicle),
    })
}

pub(super) fn journal(
    cx: &Ctx,
    session: &Session,
    _sections: &BTreeMap<String, Vec<u8>>,
) -> Result<JournalFile, String> {
    let held = background(cx, &Journal::read(session)?, None);
    match held.entries.is_empty() {
        true => Err("the journal is empty".into()),
        false => Ok(held),
    }
}

fn fits(entry: &EntryFile) -> bool {
    let name = entry.name.chars().count();
    (1..=NAME_LIMIT).contains(&name)
        && entry.text.chars().count() <= TEXT_LIMIT
        && entry.tags.len() <= TAG_LIMIT
        && entry
            .tags
            .iter()
            .all(|tag| tag.chars().count() <= NAME_LIMIT)
}

fn write_entries(
    cx: &Ctx,
    session: &mut Session,
    file: &JournalFile,
    about: Option<Id>,
) -> Result<usize, String> {
    if file.entries.len() > MOST_ENTRIES || file.links.len() > MOST_ENTRIES {
        return Err("that file holds too many journal entries".into());
    }
    if !file.entries.iter().all(fits)
        || file
            .links
            .iter()
            .any(|tie| tie.words.chars().count() > WORDS_LIMIT)
    {
        return Err("a journal entry in that file is too long".into());
    }
    let mut ids = BTreeMap::new();
    let mut written = 0;
    for entry in &file.entries {
        let journal = Journal::read(session)?;
        let same = journal
            .entries()
            .find(|(_, held)| {
                held.kind == entry.kind
                    && held.name == entry.name
                    && held.text == entry.text
                    && (about.is_none() || held.body == about)
            })
            .map(|(record, _)| record.id);
        let id = match same {
            Some(id) => id,
            None => {
                let id = journal.next();
                let held = Held::Entry(Entry {
                    kind: entry.kind,
                    name: entry.name.clone(),
                    text: entry.text.clone(),
                    tags: entry.tags.clone(),
                    body: about,
                    pin: None,
                });
                let record = Record {
                    id,
                    author: cx.me(),
                    reach: entry.reach,
                    held: Some(held),
                };
                if !cx.gm() {
                    journal.room(&record)?;
                }
                journal.write(session, &record)?;
                written += 1;
                id
            },
        };
        ids.insert((entry.kind.label(), entry.name.clone()), id);
    }
    for tie in &file.links {
        let journal = Journal::read(session)?;
        let find = |end: &(EntryKind, String)| {
            ids.get(&(end.0.label(), end.1.clone()))
                .copied()
                .or_else(|| {
                    journal
                        .entries()
                        .find(|(record, held)| {
                            held.kind == end.0
                                && held.name == end.1
                                && record.reach.admits(cx.me(), cx.gm(), record.author)
                        })
                        .map(|(record, _)| record.id)
                })
        };
        let (Some(from), Some(to)) = (find(&tie.from), find(&tie.to)) else {
            continue;
        };
        let known = journal
            .links()
            .any(|(_, l)| l.from == from && l.to == to && l.words == tie.words);
        if !known {
            let held = Held::Link(Link {
                from,
                to,
                words: tie.words.clone(),
            });
            let record = Record {
                id: journal.next(),
                author: cx.me(),
                reach: tie.reach,
                held: Some(held),
            };
            if !cx.gm() {
                journal.room(&record)?;
            }
            journal.write(session, &record)?;
        }
    }
    Ok(written)
}

pub(super) fn record(
    cx: &Ctx,
    session: &mut Session,
    file: &JournalFile,
) -> Result<String, String> {
    cx.gm_only()?;
    Ok(match write_entries(cx, session, file, None)? {
        0 => "Those journal entries are already here.".into(),
        1 => "Added 1 journal entry.".into(),
        count => format!("Added {count} journal entries."),
    })
}

fn recipe(session: &Session, file: &CharacterFile) -> Option<(Key, u64)> {
    let body = file.body.as_ref()?;
    let lineage = session.sim.state().lineages.get(&body.lineage)?;
    lineage.development.as_ref()?;
    Some((body.lineage.clone(), body.seed))
}

fn create(
    cx: &Ctx,
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    file: &CharacterFile,
) -> Result<(Key, Id), String> {
    let game = sections.get(MODE).cloned().unwrap_or_default();
    let mut tags = file.tags.clone();
    if !cx.gm() {
        tags.retain(|tag| tag.starts_with(LOOK));
        tags.insert(OPEN_TAG.into());
    }
    let (site, spots) = native::arrivals(session, &GameBindings::decode(&game)?, None)?;
    let shape = recipe(session, file);
    let mut refused = "there is no open ground for them to arrive on".to_owned();
    for at in spots {
        let new = NewCharacter {
            name: file.name.clone(),
            tags: tags.clone(),
            site,
            at,
            player: (!cx.gm()).then(|| cx.me()),
            appearance: file.appearance.clone(),
        };
        match native::create_character_as(session, game.clone(), cx.access, &new, shape.clone()) {
            Ok((key, entity, game)) => {
                sections.insert(MODE.into(), game);
                return Ok((key, entity));
            },
            Err(why) => refused = why,
        }
    }
    Err(refused)
}

fn sound(file: &CharacterFile) -> bool {
    let name = file.name.trim().chars().count();
    (1..=NAME_LIMIT).contains(&name)
        && (1..=128).contains(&file.id.len())
        && file
            .id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_'))
        && file.tags.len() <= 32
        && file.tags.iter().all(|tag| tag.len() <= 128)
        && file.appearance.as_ref().is_none_or(|look| look.check().is_ok())
        && file.bonds.len() <= MOST_ENTRIES
        && file
            .bonds
            .iter()
            .all(|b| b.kind.len() <= 128 && b.with.len() <= 256)
}

pub(super) fn admit(
    cx: &Ctx,
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    bring: &Bring,
    file: &CharacterFile,
) -> Result<Admitted, String> {
    if !sound(file) {
        return Err("that character file is damaged".into());
    }
    if let Some(sheet) = &file.sheet {
        ranges::sheet(sheet)?;
    }
    if let Some(items) = &file.inventory {
        ranges::items(items)?;
    }
    ranges::bonds(&file.bonds)?;
    let told = match file.chronicle.is_empty() {
        true => None,
        false => {
            let bytes = shared::unpack(&file.chronicle).ok_or("that file is damaged")?;
            Some(history::read(&bytes)?)
        },
    };
    let game = bindings(sections)?;
    let ledger = Ledger::read(sections)?;
    let found = ledger
        .characters
        .iter()
        .filter(|(_, kept)| kept.id == file.id)
        .find_map(|(key, _)| Some((key.clone(), game.characters().get(key)?.entity)));
    let update = match (found, bring.existing) {
        (Some(_), None) => return Ok(Admitted::Already(file.name.clone())),
        (Some(found), Some(Existing::Update)) => Some(found),
        _ => None,
    };
    let copy = bring.existing == Some(Existing::Copy);
    let (key, entity) = match &update {
        Some((key, entity)) => {
            own(cx, session, *entity)?;
            if cx.gm() {
                ruleset::playing(session, *entity)?;
            }
            (key.clone(), *entity)
        },
        None => create(cx, session, sections, file)?,
    };
    let mut ledger = Ledger::read(sections)?;
    let mut kept = ledger.characters.remove(&key).unwrap_or_default();
    kept.id = match copy {
        true => cosmograph::digest(&(&file.id, &key, cx.campaign)),
        false => file.id.clone(),
    };
    if let Some(told) = &told {
        keep(session, &mut kept, &key, told)?;
    }
    if !file.bonds.is_empty() {
        kept.bonds = file.bonds.clone();
    }
    if update.is_some() && called(session, entity).as_deref() != Some(file.name.trim()) {
        session.command(Command::Name {
            by: cx.me(),
            of: entity,
            name: file.name.trim().to_owned(),
        })?;
    }
    if let (Some(_), Some(appearance)) = (&update, &file.appearance) {
        native::Appearances::read(session)?.set(session, entity, cx.me(), appearance)?;
    }
    let held = update.is_some() && !cx.gm();
    let mut change = Waiting::default();
    if let Some(sheet) = &file.sheet {
        let token = ruleset::token(entity)?;
        let edition = ruleset::edition(sections)?;
        if !held {
            kept.sheet = apply_sheet(session, sections, entity, sheet)?;
        } else if waiting::changes_sheet(State::read(sections)?.as_ref(), kept.sheet.as_ref(), &edition, token, sheet) {
            change.sheet = Some(sheet.clone());
        }
    }
    if let Some(items) = &file.inventory {
        if !held {
            give(session, sections, entity, items, true)?;
        } else {
            let current = State::read(sections)?
                .and_then(|state| carried_items(&state, ruleset::token(entity).ok()?));
            if waiting::changes_items(current.as_ref(), items)? {
                change.inventory = Some(items.clone());
            }
        }
    }
    let waits = !change.is_empty();
    if update.is_some() {
        if held && change.inventory.is_none() {
            change.added = ledger.waiting.get(&entity).and_then(|earlier| earlier.added.clone());
        }
        waiting::hold(&mut ledger, entity, change)?;
    }
    write_entries(cx, session, &file.journal, Some(entity))?;
    ledger.characters.insert(key, kept);
    ledger.write(sections)?;
    let name = file.name.trim();
    Ok(Admitted::Done(match update {
        Some(_) if waits => format!("Brought {name} up to date. The new sheet and items are waiting for the GM."),
        Some(_) => format!("Brought {name} up to date."),
        None => format!("{name} is here."),
    }))
}

fn keep(session: &mut Session, kept: &mut Kept, key: &str, told: &Told) -> Result<(), String> {
    kept.species = told.species;
    kept.parts = told.parts.clone();
    for deed in &told.deeds {
        if !history::is_identity(deed) && !kept.deeds.contains(deed) {
            kept.deeds.push(deed.clone());
        }
    }
    if kept.deeds.len() > MOST_DEEDS {
        return Err("that history is too long to bring in".into());
    }
    history::remember(session, key, &kept.id, &told.lines)
}
