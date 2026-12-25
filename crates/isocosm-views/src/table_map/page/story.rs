use super::*;
use crate::table_map::STORY;
use crate::{VttActionRequest, VttProjectionView};
use isocosm_core::table_story::{
    self as shared, CastMember, ENTRY_VALUE, EntryKind, EntryView, Pin, Reach, STORY_VALUE,
    StoryView,
};
use std::collections::BTreeSet;

mod draw;
#[cfg(test)]
mod tests;
pub(super) use draw::panel;

const LINES: usize = 12;
const MATCHES: usize = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Part {
    #[default]
    Talk,
    Journal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Voice {
    #[default]
    Myself,
    Character(u64),
    Narrator,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Draft {
    id: Option<u64>,
    body: Option<u64>,
    kind: EntryKind,
    reach: Reach,
}

#[derive(Default)]
pub struct StoryUi {
    view: Option<StoryView>,
    entries: Vec<EntryView>,
    part: Part,
    voice: Voice,
    whisper: BTreeSet<u64>,
    earlier: usize,
    open: Option<u64>,
    draft: Option<Draft>,
    tied: Option<u64>,
    tie_reach: Reach,
    removing: bool,
}

impl StoryUi {
    fn read(&mut self, view: &VttProjectionView) {
        let mut head = None;
        let mut entries = Vec::new();
        for value in view.cards.iter().flat_map(|card| &card.values) {
            if value.label == STORY_VALUE {
                head = serde_json::from_str::<StoryView>(&value.value).ok();
            } else if value.label == ENTRY_VALUE {
                entries.extend(serde_json::from_str::<EntryView>(&value.value).ok());
            }
        }
        entries.sort_by_key(|entry| (entry.kind.label(), entry.name.to_lowercase(), entry.id));
        self.view = head;
        self.entries = entries;
        self.settle();
    }

    fn settle(&mut self) {
        let Some(view) = &self.view else { return };
        let speaks = |body| {
            view.cast
                .iter()
                .any(|member| member.body == body && member.speaks)
        };
        if matches!(self.voice, Voice::Character(body) if !speaks(body))
            || self.voice == Voice::Narrator && !view.gm
        {
            self.voice = Voice::Myself;
        }
        self.whisper
            .retain(|id| view.companions.iter().any(|c| c.participant == *id));
        let held = |id| self.entries.iter().any(|entry| entry.id == id);
        if self.open.is_some_and(|id| !held(id)) {
            self.open = None;
            self.removing = false;
        }
        if self.tied.is_some_and(|id| !held(id)) {
            self.tied = None;
        }
    }

    fn entry(&self, id: u64) -> Option<&EntryView> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    fn found(&self, search: &str) -> Vec<&EntryView> {
        let search = search.trim().to_lowercase();
        let holds = |words: &str| words.to_lowercase().contains(&search);
        self.entries
            .iter()
            .filter(|entry| {
                holds(&entry.name)
                    || holds(&entry.text)
                    || holds(entry.kind.label())
                    || entry.tags.iter().any(|tag| holds(tag))
                    || entry.ties.iter().any(|tie| holds(&tie.words))
            })
            .collect()
    }

    fn unwritten(&self) -> Vec<&CastMember> {
        let cast = self.view.iter().flat_map(|view| &view.cast);
        cast.filter(|member| !self.entries.iter().any(|e| e.body == Some(member.body)))
            .collect()
    }
}

impl UiState {
    pub(crate) fn refresh_story(&mut self, projections: &[VttProjectionView]) {
        match projections.iter().find(|view| view.id == STORY) {
            Some(view) => self.story.read(view),
            None => {
                self.story = StoryUi::default();
                self.fields.clear("story:");
            },
        }
    }

    fn request_story(&mut self, action: &str, payload: impl serde::Serialize) -> bool {
        let offered = self
            .vtt_projections
            .iter()
            .find(|view| view.id == STORY)
            .and_then(|view| {
                let offers =
                    |card: &&crate::VttCardView| card.actions.iter().any(|a| a.id == action);
                view.cards
                    .iter()
                    .find(offers)
                    .map(|card| (card.id.clone(), view.epoch, view.revision))
            });
        let (Some((card, epoch, revision)), Ok(payload)) = (offered, serde_json::to_vec(&payload))
        else {
            self.status = "This seat cannot do that here.".into();
            return false;
        };
        self.vtt_action_request = Some(VttActionRequest {
            projection: STORY.into(),
            card,
            action: action.into(),
            payload,
            epoch,
            revision,
        });
        true
    }

    fn story_say(&mut self, key: &str, text: String) {
        let say = shared::Say {
            text,
            speaker: match self.story.voice {
                Voice::Character(body) => Some(body),
                _ => None,
            },
            narrate: self.story.voice == Voice::Narrator,
            to: self.story.whisper.iter().copied().collect(),
        };
        if self.request_story(shared::SAY, say) {
            self.fields.take(key);
            self.story.earlier = 0;
        }
    }

    fn story_say_line(&mut self) {
        let words = self.fields.text("story:say");
        if !words.trim().is_empty() {
            self.story_say("story:say", words);
        }
    }

    fn story_roll(&mut self) {
        let dice = self.fields.text("story:dice");
        let dice = dice.trim();
        if dice.is_empty() {
            self.status = "Say what to roll, like 2d6+3.".into();
            return;
        }
        self.story_say("story:dice", format!("/roll {dice}"));
    }

    fn story_open(&mut self, id: u64) {
        let Some(entry) = self.story.entry(id) else {
            return;
        };
        let name = entry.name.clone();
        self.fields.clear("story:link");
        self.fields.set("story:rename", &name);
        self.story.open = Some(id);
        self.story.draft = None;
        self.story.tied = None;
        self.story.tie_reach = Reach::Everyone;
        self.story.removing = false;
    }

    fn story_draft_new(&mut self, about: Option<CastMember>) {
        self.fields.clear("story:name");
        self.fields.clear("story:text");
        self.fields.clear("story:tags");
        if let Some(member) = &about {
            self.fields.set("story:name", &member.name);
        }
        let kind = if about.is_some() {
            EntryKind::Person
        } else {
            EntryKind::Note
        };
        let body = about.map(|member| member.body);
        self.story.draft = Some(Draft {
            id: None,
            body,
            kind,
            reach: Reach::Everyone,
        });
        self.story.open = None;
    }

    fn story_draft_edit(&mut self, id: u64) {
        let Some(entry) = self.story.entry(id).cloned() else {
            return;
        };
        self.fields.set("story:name", &entry.name);
        self.fields.set("story:text", &entry.text);
        self.fields.set("story:tags", &entry.tags.join(", "));
        self.story.draft = Some(Draft {
            id: Some(entry.id),
            body: entry.body,
            kind: entry.kind,
            reach: entry.reach,
        });
    }

    fn story_save(&mut self) {
        let Some(draft) = self.story.draft else {
            return;
        };
        let name = self.fields.text("story:name").trim().to_owned();
        if name.is_empty() {
            self.status = "Give it a name first.".into();
            return;
        }
        let tags = self.fields.text("story:tags");
        let write = shared::Write {
            id: draft.id,
            kind: draft.kind,
            name,
            text: self.fields.text("story:text"),
            tags: tags
                .split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(Into::into)
                .collect(),
            reach: draft.reach,
            body: draft.body,
        };
        if self.request_story(shared::WRITE, write) {
            self.story.draft = None;
        }
    }

    fn story_rename(&mut self) {
        let body = self
            .story
            .open
            .and_then(|id| self.story.entry(id))
            .and_then(|e| e.body);
        let name = self.fields.text("story:rename").trim().to_owned();
        let Some(body) = body else { return };
        if name.is_empty() {
            self.status = "A character needs a name.".into();
            return;
        }
        self.request_story(shared::RENAME, shared::Rename { body, name });
    }

    fn story_tie(&mut self) {
        let words = self.fields.text("story:link-words").trim().to_owned();
        let (Some(from), Some(to)) = (self.story.open, self.story.tied) else {
            self.status = "Choose what to link to.".into();
            return;
        };
        if words.is_empty() {
            self.status = "Say how they are linked.".into();
            return;
        }
        let link = shared::Link {
            from,
            to,
            words,
            reach: self.story.tie_reach,
        };
        if self.request_story(shared::LINK, link) {
            self.fields.clear("story:link");
            self.story.tied = None;
        }
    }

    fn story_remove(&mut self) {
        let Some(id) = self.story.open else { return };
        if !self.story.removing {
            self.story.removing = true;
            return;
        }
        if self.request_story(shared::REMOVE, shared::Target { id }) {
            self.story.open = None;
            self.story.removing = false;
        }
    }

    fn story_pin_here(&mut self, id: u64) {
        let Some(shown) = self.table_map.shown.clone() else {
            return;
        };
        let pin = Pin {
            site: shown.map.site,
            at: self.table_map.camera.column(&shown),
        };
        self.request_story(shared::PIN, shared::Pinning { id, pin: Some(pin) });
    }

    fn story_look(&mut self, pin: Pin) {
        let Some(shown) = self.table_map.shown.clone() else {
            return;
        };
        let here = pin.site == shown.map.site;
        if here {
            self.table_map.camera.look_at(&shown, pin.at);
        }
        let loaded = (0..2).all(|k| (shown.map.min[k]..shown.map.max[k]).contains(&pin.at[k]));
        if !here || !loaded {
            self.request_map("vtt.map-look", json!({ "site": pin.site, "at": pin.at }));
        }
    }

    pub(crate) fn story_entered(&mut self, key: &str) {
        match key {
            "story:say" => self.story_say_line(),
            "story:dice" => self.story_roll(),
            "story:name" | "story:text" | "story:tags" => self.story_save(),
            "story:rename" => self.story_rename(),
            "story:link-words" => self.story_tie(),
            _ => {},
        }
    }
}
