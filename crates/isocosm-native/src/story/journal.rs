use cosmograph::{Session, schema::Id};
use cosmograph_overlay::vtt::{Assertion, Fact};
use isocosm_core::table_story::{EntryKind, Pin, Reach, RolledDice};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(crate) const TALK: &str = "isocosm-native:talk";
pub(crate) const KEPT: usize = 200;
const PREFIX: &str = "journal:";
const KIND: &str = "history";
pub(crate) const ENTRIES_EACH: usize = 100;
pub(crate) const LINKS_EACH: usize = 200;
const WRITTEN_EACH: usize = 1 << 21;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Entry {
    pub kind: EntryKind,
    pub name: String,
    pub text: String,
    pub tags: Vec<String>,
    pub body: Option<Id>,
    pub pin: Option<Pin>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Link {
    pub from: u64,
    pub to: u64,
    pub words: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Held {
    Entry(Entry),
    Link(Link),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    pub id: u64,
    pub author: Id,
    pub reach: Reach,
    pub held: Option<Held>,
}

#[derive(Default)]
pub(crate) struct Journal {
    records: BTreeMap<u64, Record>,
    revisions: u64,
    written: BTreeMap<Id, usize>,
}

impl Journal {
    pub fn read(session: &Session) -> Result<Self, String> {
        let mut journal = Self::default();
        for note in &session.sim.state().notes {
            if note.core.kind != KIND || !note.core.object.starts_with(PREFIX) {
                continue;
            }
            let record: Record = serde_json::from_str(&note.djot)
                .map_err(|_| "a journal entry cannot be read".to_owned())?;
            journal.revisions += 1;
            *journal.written.entry(record.author).or_default() += note.djot.len();
            journal.records.insert(record.id, record);
        }
        Ok(journal)
    }

    pub fn next(&self) -> u64 {
        self.revisions + 1
    }

    pub fn room(&self, record: &Record) -> Result<(), String> {
        let Some(held) = &record.held else {
            return Ok(());
        };
        if self.record(record.id).is_none() {
            let (live, most, full) = match held {
                Held::Entry(_) => (
                    self.entries().filter(|(r, _)| r.author == record.author).count(),
                    ENTRIES_EACH,
                    "you have all the journal entries you can keep; remove one first",
                ),
                Held::Link(_) => (
                    self.links().filter(|(r, _)| r.author == record.author).count(),
                    LINKS_EACH,
                    "you have all the journal links you can keep; remove one first",
                ),
            };
            if live >= most {
                return Err(full.into());
            }
        }
        let size = serde_json::to_string(record).map_err(|e| e.to_string())?.len();
        let before = self.written.get(&record.author).copied().unwrap_or(0);
        if before.saturating_add(size) > WRITTEN_EACH {
            return Err("your part of the journal is full; ask a GM to write it".into());
        }
        Ok(())
    }

    pub fn record(&self, id: u64) -> Option<&Record> {
        self.records.get(&id).filter(|record| record.held.is_some())
    }

    pub fn entries(&self) -> impl Iterator<Item = (&Record, &Entry)> {
        self.records
            .values()
            .filter_map(|record| match &record.held {
                Some(Held::Entry(entry)) => Some((record, entry)),
                _ => None,
            })
    }

    pub fn links(&self) -> impl Iterator<Item = (&Record, &Link)> {
        self.records
            .values()
            .filter_map(|record| match &record.held {
                Some(Held::Link(link)) => Some((record, link)),
                _ => None,
            })
    }

    pub fn write(&self, session: &mut Session, record: &Record) -> Result<(), String> {
        let fact = Assertion::Fact(Fact {
            key: format!("{PREFIX}{}", self.next()),
            kind: KIND.into(),
            about: None,
            text: serde_json::to_string(record).map_err(|e| e.to_string())?,
            tags: Vec::new(),
        });
        crate::native::submit_contract_assertions(session, &[fact]).map_err(|e| e.to_string())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Line {
    pub id: u64,
    pub by: Id,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<Id>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub narration: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to: Vec<Id>,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<RolledDice>,
}

impl Line {
    pub fn reaches(&self, me: Id) -> bool {
        self.to.is_empty() || self.by == me || self.to.contains(&me)
    }
}

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Talk {
    pub said: u64,
    pub folded: u64,
    pub lines: Vec<Line>,
}

impl Talk {
    pub fn read(sections: &BTreeMap<String, Vec<u8>>) -> Result<Self, String> {
        sections.get(TALK).map_or_else(
            || Ok(Self::default()),
            |bytes| {
                serde_json::from_slice(bytes).map_err(|_| "the table talk cannot be read".into())
            },
        )
    }

    pub fn add(&mut self, mut line: Line) {
        self.said += 1;
        line.id = self.said;
        self.lines.push(line);
        let over = self.lines.len().saturating_sub(KEPT);
        self.lines.drain(..over);
        self.folded += over as u64;
    }

    pub fn store(&self, sections: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        sections.insert(TALK.into(), bytes);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_talk_folds_away_and_the_newest_stays() {
        let mut talk = Talk::default();
        for n in 0..KEPT + 5 {
            talk.add(Line {
                id: 0,
                by: 1,
                speaker: None,
                narration: false,
                to: Vec::new(),
                text: n.to_string(),
                roll: None,
            });
        }
        assert_eq!((talk.lines.len(), talk.folded), (KEPT, 5));
        assert_eq!(talk.lines.last().unwrap().id, (KEPT + 5) as u64);
        assert_eq!(talk.lines[0].text, "5");
    }
}
