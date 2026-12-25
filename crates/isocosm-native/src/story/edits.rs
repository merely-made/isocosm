use super::journal::{Entry, Held, Journal, Line, Link, Record, Talk};
use super::{Reader, cast};
use cosmograph::{Command, Session, schema::Id};
use cosmograph_overlay::Seat;
use isocosm_core::table_story::{
    EntryKind, NAME_LIMIT, Pinning, Reach, Rename, RolledDice, SPOKEN_LIMIT, Say, TAG_LIMIT,
    TEXT_LIMIT, Target, WORDS_LIMIT, Write,
};
use std::collections::BTreeMap;

const GONE: &str = "that is not in the journal";
const NOT_YOURS: &str = "only its writer or a GM may change that";

fn short<'a>(words: &'a str, limit: usize, what: &str) -> Result<&'a str, String> {
    let words = words.trim();
    if words.chars().count() > limit {
        return Err(format!("that {what} is too long"));
    }
    Ok(words)
}

fn dice_command(text: &str) -> Option<&str> {
    let rest = text
        .strip_prefix("/roll")
        .or_else(|| text.strip_prefix("/r"))?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
}

pub(super) fn say(
    session: &Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    reader: &Reader,
    input: &Say,
) -> Result<(), String> {
    let text = short(&input.text, SPOKEN_LIMIT, "line")?;
    if text.is_empty() {
        return Err("say something first".into());
    }
    if input.narrate && !reader.gm {
        return Err("only a GM narrates".into());
    }
    if let Some(body) = input.speaker
        && !cast(session, reader)
            .iter()
            .any(|member| member.body == body && member.speaks)
    {
        return Err("you speak only as a character you control".into());
    }
    let mut to: Vec<Id> = input.to.clone();
    to.sort_unstable();
    to.dedup();
    if to.iter().any(|id| !reader.seated(session, *id)) {
        return Err("that person is not at this table".into());
    }
    to.retain(|id| *id != reader.me);
    if to.is_empty() && !input.to.is_empty() {
        return Err("choose someone else to whisper to".into());
    }
    let (words, roll) = match dice_command(text) {
        None => (text.to_owned(), None),
        Some("") => return Err("say what to roll, like /roll 2d6+3".into()),
        Some(asked) => {
            let asked = short(asked, 100, "roll")?;
            let (expr, label) = match isocosm_core::roll(asked, &mut isocosm_core::Rng::new(1)) {
                Some(_) => (asked, ""),
                None => asked.split_once(char::is_whitespace).unwrap_or((asked, "")),
            };
            let (total, dice) = crate::ruleset::free_roll(session, sections, expr)?;
            (
                label.trim().to_owned(),
                Some(RolledDice {
                    expr: expr.into(),
                    dice,
                    total,
                }),
            )
        },
    };
    let mut talk = Talk::read(sections)?;
    talk.add(Line {
        id: 0,
        by: reader.me,
        speaker: input.speaker.filter(|_| !input.narrate),
        narration: input.narrate,
        to,
        text: words,
        roll,
    });
    talk.store(sections)
}

fn tags(given: &[String]) -> Result<Vec<String>, String> {
    let mut tags = Vec::new();
    for tag in given {
        let tag = short(tag, 24, "tag")?.to_owned();
        if !tag.is_empty() && !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    if tags.len() > TAG_LIMIT {
        return Err("that is too many tags".into());
    }
    Ok(tags)
}

fn readable<'a>(journal: &'a Journal, reader: &Reader, id: u64) -> Result<&'a Record, String> {
    journal
        .record(id)
        .filter(|record| reader.reads(journal, record))
        .ok_or_else(|| GONE.to_owned())
}

fn owned<'a>(journal: &'a Journal, reader: &Reader, id: u64) -> Result<&'a Record, String> {
    let record = readable(journal, reader, id)?;
    if !reader.gm && record.author != reader.me {
        return Err(NOT_YOURS.into());
    }
    Ok(record)
}

fn keep(
    session: &mut Session,
    reader: &Reader,
    journal: &Journal,
    record: &Record,
) -> Result<(), String> {
    if journal.record(record.id) == Some(record) {
        return Ok(());
    }
    if !reader.gm {
        journal.room(record)?;
    }
    journal.write(session, record)
}

pub(super) fn write(session: &mut Session, reader: &Reader, input: &Write) -> Result<(), String> {
    let journal = Journal::read(session)?;
    let held = input.id.map(|id| owned(&journal, reader, id)).transpose()?;
    let old = match held.map(|record| &record.held) {
        Some(Some(Held::Entry(entry))) => Some(entry),
        Some(_) => return Err(GONE.into()),
        None => None,
    };
    let body = old.map_or(input.body, |entry| entry.body);
    if old.is_none()
        && let Some(body) = body
        && !cast(session, reader)
            .iter()
            .any(|member| member.body == body)
    {
        return Err("that character is not one you know".into());
    }
    let author = held.map_or(reader.me, |record| record.author);
    if input.reach == Reach::Author && author != reader.me {
        return Err("only its writer can keep it to themselves".into());
    }
    let named = body
        .and_then(|body| session.sim.name_of(body))
        .map(str::to_owned);
    let name = match named {
        Some(name) => name,
        None => short(&input.name, NAME_LIMIT, "name")?.to_owned(),
    };
    if name.is_empty() {
        return Err("give it a name first".into());
    }
    let entry = Entry {
        kind: input.kind,
        name,
        text: short(&input.text, TEXT_LIMIT, "text")?.to_owned(),
        tags: tags(&input.tags)?,
        body,
        pin: old
            .and_then(|entry| entry.pin)
            .filter(|_| input.kind == EntryKind::Place),
    };
    let record = Record {
        id: input.id.unwrap_or_else(|| journal.next()),
        author,
        reach: input.reach,
        held: Some(Held::Entry(entry)),
    };
    keep(session, reader, &journal, &record)
}

fn revise(
    session: &mut Session,
    reader: &Reader,
    id: u64,
    change: impl FnOnce(&Session, &mut Record) -> Result<(), String>,
) -> Result<(), String> {
    let journal = Journal::read(session)?;
    let mut record = owned(&journal, reader, id)?.clone();
    change(session, &mut record)?;
    keep(session, reader, &journal, &record)
}

pub(super) fn remove(session: &mut Session, reader: &Reader, input: Target) -> Result<(), String> {
    revise(session, reader, input.id, |_, record| {
        record.held = None;
        Ok(())
    })
}

pub(super) fn reveal(session: &mut Session, reader: &Reader, input: Target) -> Result<(), String> {
    revise(session, reader, input.id, |_, record| {
        record.reach = Reach::Everyone;
        Ok(())
    })
}

pub(super) fn pin(session: &mut Session, reader: &Reader, input: Pinning) -> Result<(), String> {
    revise(session, reader, input.id, |session, record| {
        let Some(Held::Entry(entry)) = &mut record.held else {
            return Err(GONE.into());
        };
        if entry.kind != EntryKind::Place {
            return Err("only a place can be pinned to the map".into());
        }
        if let Some(pin) = input.pin
            && !session.sim.state().sites.contains_key(&pin.site)
        {
            return Err("that spot is not on the map".into());
        }
        entry.pin = input.pin;
        Ok(())
    })
}

pub(super) fn link(
    session: &mut Session,
    reader: &Reader,
    input: &isocosm_core::table_story::Link,
) -> Result<(), String> {
    let journal = Journal::read(session)?;
    for id in [input.from, input.to] {
        let record = readable(&journal, reader, id)?;
        if !matches!(record.held, Some(Held::Entry(_))) {
            return Err(GONE.into());
        }
    }
    if input.from == input.to {
        return Err("link two different entries".into());
    }
    let words = short(&input.words, WORDS_LIMIT, "link")?;
    if words.is_empty() {
        return Err("say how they are linked".into());
    }
    let record = Record {
        id: journal.next(),
        author: reader.me,
        reach: input.reach,
        held: Some(Held::Link(Link {
            from: input.from,
            to: input.to,
            words: words.into(),
        })),
    };
    keep(session, reader, &journal, &record)
}

pub(super) fn rename(session: &mut Session, reader: &Reader, input: &Rename) -> Result<(), String> {
    let known = cast(session, reader)
        .into_iter()
        .any(|member| member.body == input.body);
    if !known || reader.seat != Seat::Dm && !session.sim.plays_body(reader.me, input.body) {
        return Err("only a GM or the player of that character may rename them".into());
    }
    let name = short(&input.name, NAME_LIMIT, "name")?;
    if name.is_empty() {
        return Err("a character needs a name".into());
    }
    if session.sim.name_of(input.body) == Some(name) {
        return Ok(());
    }
    session.command(Command::Name {
        by: reader.me,
        of: input.body,
        name: name.into(),
    })?;
    Ok(())
}
