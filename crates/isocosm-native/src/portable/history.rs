use super::*;
use cosmograph::{
    Command,
    asserted::{Assertion, HistoryLine},
};
use isocosm_campaign::{Arrival, Chronicle, VESSEL};

const IDENTITY: &str = "identity";
const HIDDEN: [&str; 3] = ["secret", "gm", "hidden"];
const PASSED: &str = "changed-hands";
const PREFIX: &str = "kept:";

fn prefix(id: &str) -> String {
    format!("{PREFIX}{id}:")
}

fn original<'a>(key: &'a str, id: &str) -> &'a str {
    key.strip_prefix(&prefix(id)).unwrap_or(key)
}

pub(super) fn lines(
    cx: &Ctx,
    session: &Session,
    key: &str,
    entity: Id,
    id: &str,
    name: &str,
) -> Vec<HistoryLine> {
    let authored = session
        .sim
        .state()
        .events
        .values()
        .filter_map(|e| e.authored.as_ref());
    let mut held: Vec<HistoryLine> = authored
        .filter(|line| line.participants.iter().any(|p| p == key))
        .filter(|line| {
            cx.gm()
                || (cx.events.contains(&line.event_key())
                    && !line.tags.iter().any(|tag| HIDDEN.contains(&tag.as_str())))
        })
        .map(|line| HistoryLine {
            key: original(&line.key, id).to_owned(),
            participants: vec![id.to_owned()],
            place: line.place.clone().filter(|_| cx.gm()),
            ..line.clone()
        })
        .collect();
    let mut holder = None;
    for entry in &session.entries {
        if let Command::Take {
            participant,
            critter,
        }
        | Command::TakeAlso {
            participant,
            critter,
        } = &entry.command
            && *critter == entity
            && holder
                .replace(*participant)
                .is_some_and(|held| held != *participant)
        {
            let told = cosmograph::digest(&(cx.campaign, &entry.id));
            held.push(HistoryLine {
                key: format!("hands:{told}"),
                time: i64::try_from(entry.tick).unwrap_or(i64::MAX),
                kind: PASSED.into(),
                text: format!("{name} passed to another player."),
                participants: vec![id.to_owned()],
                place: None,
                tags: BTreeSet::new(),
            });
        }
    }
    held.sort_by(|a, b| (a.time, &a.key).cmp(&(b.time, &b.key)));
    held
}

fn small(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

pub(super) fn chronicle(
    kept: &Kept,
    lineage: &str,
    name: &str,
    lines: &[HistoryLine],
) -> Result<Vec<u8>, String> {
    let broken = |_| "that character's history cannot be written".to_owned();
    let start = Chronicle {
        species: match kept.parts.is_empty() {
            true => small(lineage),
            false => kept.species,
        },
        parts: match kept.parts.is_empty() {
            true => vec![PartOrigin::default()],
            false => kept.parts.clone(),
        },
        deeds: kept.deeds.clone(),
    };
    let mut arrival = Arrival::founded(start).map_err(broken)?;
    let carried: BTreeSet<String> = arrival.history().into_iter().map(|line| line.key).collect();
    if !carried.contains(IDENTITY) {
        arrival.record(&HistoryLine {
            key: IDENTITY.into(),
            time: 0,
            kind: IDENTITY.into(),
            text: name.to_owned(),
            participants: vec![kept.id.clone()],
            place: None,
            tags: BTreeSet::new(),
        });
    }
    for line in lines {
        if !carried.contains(&line.key) {
            arrival.record(line);
        }
    }
    arrival.to_bytes().map_err(broken)
}

pub(super) struct Told {
    pub species: u32,
    pub parts: Vec<PartOrigin>,
    pub deeds: Vec<Deed>,
    pub lines: Vec<HistoryLine>,
}

pub(super) fn is_identity(deed: &Deed) -> bool {
    deed.vessel == VESSEL && deed.verb == IDENTITY
}

pub(super) fn read(bytes: &[u8]) -> Result<Told, String> {
    let arrival = Arrival::read(bytes)
        .map_err(|_| "that history file is damaged or from a newer game".to_owned())?;
    let chronicle = arrival.chronicle();
    if chronicle.deeds.len() > MOST_DEEDS || chronicle.parts.len() > MOST_DEEDS {
        return Err("that history is too long to bring in".into());
    }
    Ok(Told {
        species: chronicle.species,
        parts: chronicle.parts.clone(),
        deeds: chronicle.deeds.clone(),
        lines: arrival.history(),
    })
}

pub(super) fn stranger(bytes: &[u8], stem: &str) -> Result<CharacterFile, String> {
    let told = read(bytes)?;
    let named = told.lines.iter().find(|line| line.key == IDENTITY);
    let id = named
        .and_then(|line| line.participants.first().cloned())
        .unwrap_or_else(|| {
            let theirs = told.deeds.iter().find(|d| d.vessel != VESSEL);
            let first = theirs.map(|d| (&d.vessel, &d.verb, d.at, &d.detail));
            let part = told
                .parts
                .first()
                .map(|p| (p.from_species, p.from_part, p.epoch));
            cosmograph::digest(&(told.species, part, first))
        });
    Ok(CharacterFile {
        id,
        name: named.map_or_else(|| shared::file_stem(stem), |line| line.text.clone()),
        chronicle: shared::pack(bytes),
        ..CharacterFile::default()
    })
}

pub(super) fn remember(
    session: &mut Session,
    key: &str,
    id: &str,
    lines: &[HistoryLine],
) -> Result<(), String> {
    let held: BTreeSet<Key> = session.sim.state().events.keys().cloned().collect();
    let written: BTreeSet<String> = session
        .sim
        .state()
        .events
        .values()
        .filter_map(|e| e.authored.as_ref())
        .filter(|line| line.participants.iter().any(|p| p == key))
        .map(|line| original(&line.key, id).to_owned())
        .collect();
    for line in lines {
        if line.key == IDENTITY || line.kind == PASSED || written.contains(&line.key) {
            continue;
        }
        let carried = HistoryLine {
            key: format!("{}{}", prefix(id), line.key),
            participants: vec![key.to_owned()],
            place: None,
            ..line.clone()
        };
        if !held.contains(&carried.event_key()) {
            session.command(Command::Assert(Assertion::History(carried)))?;
        }
    }
    Ok(())
}
