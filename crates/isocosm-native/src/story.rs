use super::{Act, Built, VttEndpoint};
use crate::native::{GameBindings, handoff::{Handoffs, gm_may_play, holders}};
use chirograph::IntentEffect;
use cosmograph::{Session, schema::Id};
use cosmograph_host::endpoint::disclosure::{Item, action, card, value};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use isocosm_core::table_story::{
    self as shared, CastMember, Companion, ENTRY_VALUE, EntryView, STORY_VALUE, StoryView,
    TalkLine, Tie,
};
use journal::{Held, Journal, Record, Talk};
use std::collections::BTreeMap;

#[path = "story/edits.rs"]
mod edits;
#[path = "story/journal.rs"]
pub(crate) mod journal;

pub(crate) const HEAD: &str = "story";
const OBJECT: &str = r#"{"type":"object"}"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edit {
    Say,
    Write,
    Remove,
    Reveal,
    Link,
    Pin,
    Rename,
}

const EDITS: [(Edit, &str, &str); 7] = [
    (Edit::Say, shared::SAY, "Say"),
    (Edit::Write, shared::WRITE, "Write in the journal"),
    (Edit::Remove, shared::REMOVE, "Remove"),
    (Edit::Reveal, shared::REVEAL, "Reveal"),
    (Edit::Link, shared::LINK, "Link"),
    (Edit::Pin, shared::PIN, "Pin to the map"),
    (Edit::Rename, shared::RENAME, "Rename a character"),
];

pub(crate) fn payload(intent: &str, json: &[u8]) -> Option<Result<Vec<u8>, String>> {
    use crate::vtt_payload::typed;
    let (edit, ..) = EDITS.iter().find(|(_, id, _)| *id == intent)?;
    Some(match edit {
        Edit::Say => typed::<shared::Say>(json),
        Edit::Write => typed::<shared::Write>(json),
        Edit::Remove | Edit::Reveal => typed::<shared::Target>(json),
        Edit::Link => typed::<shared::Link>(json),
        Edit::Pin => typed::<shared::Pinning>(json),
        Edit::Rename => typed::<shared::Rename>(json),
    })
}

pub(crate) struct Reader<'a> {
    pub game: &'a GameBindings,
    pub seat: Seat,
    pub me: Id,
    pub gm: bool,
}

impl<'a> Reader<'a> {
    fn new(game: &'a GameBindings, access: OrdinaryAccess) -> Self {
        Self {
            game,
            seat: access.seat,
            me: access.participant.0,
            gm: access.seat == Seat::Dm,
        }
    }

    fn acting(&self) -> bool {
        self.seat != Seat::CreativeObserver
    }

    fn seated(&self, session: &Session, id: Id) -> bool {
        session
            .sim
            .state()
            .population
            .get(id)
            .is_some_and(cosmograph::directing::is_participant)
    }

    fn admits(&self, record: &Record) -> bool {
        record.reach.admits(self.me, self.gm, record.author)
    }

    fn reads(&self, journal: &Journal, record: &Record) -> bool {
        let ends = match &record.held {
            Some(Held::Link(link)) => vec![link.from, link.to],
            _ => Vec::new(),
        };
        self.admits(record)
            && ends
                .into_iter()
                .all(|id| journal.record(id).is_some_and(|end| self.admits(end)))
    }
}

fn called(session: &Session, body: Id) -> Option<String> {
    let name = session.sim.name_of(body)?.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

pub(crate) fn cast(session: &Session, reader: &Reader) -> Vec<CastMember> {
    let handoffs = Handoffs::read(session).unwrap_or_default();
    let mut cast: Vec<CastMember> = reader
        .game
        .characters()
        .values()
        .filter(|recipe| !handoffs.retired(recipe.entity))
        .filter_map(|recipe| {
            let body = recipe.entity;
            let held = session.sim.state().population.get(body)?;
            let mine = session.sim.plays_body(reader.me, body);
            let open = held
                .authored
                .as_ref()
                .is_some_and(|a| a.tags.contains(crate::native::OPEN_TAG));
            if !(reader.gm || mine || open || holders(session, body).next().is_some()) {
                return None;
            }
            Some(CastMember {
                body,
                name: called(session, body)?,
                speaks: reader.acting()
                    && (mine || reader.gm && gm_may_play(session, reader.me, body)),
                renames: reader.acting() && (mine || reader.gm),
            })
        })
        .collect();
    cast.sort_by(|a, b| a.name.cmp(&b.name).then(a.body.cmp(&b.body)));
    cast
}

fn people(session: &Session, game: &GameBindings) -> BTreeMap<Id, String> {
    let groups = session.sim.state().population.groups.iter();
    let seated = groups
        .filter(|(_, group)| cosmograph::directing::is_participant(&group.entity))
        .flat_map(|(first, group)| *first..*first + group.count);
    let played = |participant: Id| {
        let mut names: Vec<String> = game
            .characters()
            .values()
            .filter(|recipe| session.sim.plays_body(participant, recipe.entity))
            .filter_map(|recipe| called(session, recipe.entity))
            .collect();
        names.sort();
        (!names.is_empty()).then(|| names.join(" and "))
    };
    seated
        .enumerate()
        .map(|(n, participant)| {
            let gm = game
                .seats()
                .is_some_and(|seats| seats.holds_gm(participant));
            let name = called(session, participant)
                .or_else(|| gm.then(|| "GM".to_owned()))
                .or_else(|| played(participant))
                .unwrap_or_else(|| format!("Player {}", n + 1));
            (participant, name)
        })
        .collect()
}

fn name_in(people: &BTreeMap<Id, String>, id: Id) -> String {
    people.get(&id).cloned().unwrap_or_else(|| "Someone".into())
}

fn talk(
    session: &Session,
    talk: &Talk,
    reader: &Reader,
    people: &BTreeMap<Id, String>,
) -> Vec<TalkLine> {
    talk.lines
        .iter()
        .filter(|line| line.reaches(reader.me))
        .map(|line| TalkLine {
            id: line.id,
            who: match (line.narration, line.speaker) {
                (true, _) => "Narrator".into(),
                (false, Some(body)) => {
                    called(session, body).unwrap_or_else(|| name_in(people, line.by))
                },
                (false, None) => name_in(people, line.by),
            },
            text: line.text.clone(),
            narration: line.narration,
            mine: line.by == reader.me,
            to: line.to.iter().map(|id| name_in(people, *id)).collect(),
            roll: line.roll.clone(),
        })
        .collect()
}

fn entries(
    session: &Session,
    journal: &Journal,
    reader: &Reader,
    people: &BTreeMap<Id, String>,
) -> Vec<EntryView> {
    let names: BTreeMap<u64, String> = journal
        .entries()
        .map(|(record, entry)| {
            let name = entry.body.and_then(|body| called(session, body));
            (record.id, name.unwrap_or_else(|| entry.name.clone()))
        })
        .collect();
    let name_of = |id: u64| names.get(&id).cloned();
    let editable = |record: &Record| reader.acting() && (reader.gm || record.author == reader.me);
    journal
        .entries()
        .filter(|(record, _)| reader.reads(journal, record))
        .map(|(record, entry)| {
            let ties = journal
                .links()
                .filter(|(held, _)| reader.reads(journal, held))
                .filter_map(|(held, link)| {
                    let outward = link.from == record.id;
                    let other = if outward {
                        link.to
                    } else if link.to == record.id {
                        link.from
                    } else {
                        return None;
                    };
                    Some(Tie {
                        id: held.id,
                        other,
                        name: name_of(other)?,
                        words: link.words.clone(),
                        outward,
                        reach: held.reach,
                        editable: editable(held),
                    })
                })
                .collect();
            EntryView {
                id: record.id,
                kind: entry.kind,
                name: name_of(record.id).unwrap_or_else(|| entry.name.clone()),
                text: entry.text.clone(),
                tags: entry.tags.clone(),
                reach: record.reach,
                author: name_in(people, record.author),
                editable: editable(record),
                body: entry.body,
                pin: entry.pin,
                ties,
            }
        })
        .collect()
}

pub(crate) fn build(endpoint: &VttEndpoint, cx: &super::Cx) -> Result<Built, String> {
    let access = cx.cut.access;
    endpoint.world.read_sections(|session, sections| {
        let bytes = sections.get(super::MODE).map_or(&[][..], Vec::as_slice);
        let game = GameBindings::decode(bytes)?;
        let reader = Reader::new(&game, access);
        let people = people(session, &game);
        let held = Talk::read(sections)?;
        let view = StoryView {
            gm: reader.gm,
            acting: reader.acting(),
            talk: talk(session, &held, &reader, &people),
            folded: held.folded,
            companions: people
                .iter()
                .filter(|(id, _)| **id != reader.me)
                .map(|(id, name)| Companion {
                    participant: *id,
                    name: name.clone(),
                })
                .collect(),
            cast: cast(session, &reader),
        };
        let mut built = Built::new();
        let text = serde_json::to_string(&view).map_err(|e| e.to_string())?;
        let mut actions = Vec::new();
        if reader.acting() {
            for (edit, id, label) in EDITS {
                actions.push(action(id, label, "", OBJECT, IntentEffect::DomainTruth));
                built
                    .acts
                    .insert((HEAD.into(), id.into()), Act::Story(edit));
            }
        }
        built.items.push(Item {
            id: HEAD.into(),
            card: card("Story", vec![value(STORY_VALUE, text)], &[]),
            actions,
        });
        let journal = Journal::read(session)?;
        for entry in entries(session, &journal, &reader, &people) {
            let text = serde_json::to_string(&entry).map_err(|e| e.to_string())?;
            built.push(
                Item {
                    id: format!("entry:{}", entry.id),
                    card: card(&entry.name, vec![value(ENTRY_VALUE, text)], &[]),
                    actions: Vec::new(),
                },
                Vec::new(),
            );
        }
        Ok(built)
    })?
}

fn read<T: serde::de::DeserializeOwned>(payload: &[u8]) -> Result<T, String> {
    chirograph::wire::decode(payload).map_err(|error| error.to_string())
}

pub(crate) fn act(endpoint: &mut VttEndpoint, edit: Edit, payload: &[u8]) -> Result<(), String> {
    let access = endpoint.window.projection()?.access;
    let before = endpoint.window.cut()?;
    endpoint
        .world
        .product_sections(before, |session, sections| {
            crate::native::current_access(session, access)?;
            let bytes = sections.get(super::MODE).map_or(&[][..], Vec::as_slice);
            crate::native::seats::require_held(bytes, access)?;
            let game = GameBindings::decode(bytes)?;
            let reader = Reader::new(&game, access);
            if !reader.acting() {
                return Err("this seat only watches".into());
            }
            let mut sections = sections.clone();
            match edit {
                Edit::Say => edits::say(session, &mut sections, &reader, &read(payload)?)?,
                Edit::Write => edits::write(session, &reader, &read(payload)?)?,
                Edit::Remove => edits::remove(session, &reader, read(payload)?)?,
                Edit::Reveal => edits::reveal(session, &reader, read(payload)?)?,
                Edit::Link => edits::link(session, &reader, &read(payload)?)?,
                Edit::Pin => edits::pin(session, &reader, read(payload)?)?,
                Edit::Rename => edits::rename(session, &reader, &read(payload)?)?,
            }
            Ok(((), sections))
        })
}
