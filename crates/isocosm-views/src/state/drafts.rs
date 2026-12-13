//! Window-local authoring review. These rows never go into a VTT seat projection.

use std::collections::{BTreeMap, BTreeSet};

type DraftId = [u8; 32];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftFactRow {
    pub id: DraftId,
    pub kind: String,
    pub text: String,
    pub published: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftAlternative {
    pub id: DraftId,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftReviewGroup {
    pub id: DraftId,
    pub title: String,
    pub alternatives: Vec<DraftAlternative>,
    pub accepted: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftPane {
    pub scope: String,
    /// Only the local publisher can review against the native host cut.
    pub publish_revision: Option<u64>,
    pub facts: Vec<DraftFactRow>,
    pub groups: Vec<DraftReviewGroup>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftSelection {
    pub chosen: DraftId,
    pub reviewed: BTreeSet<DraftId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftPublish {
    pub revision: u64,
    pub facts: BTreeSet<DraftId>,
    pub choices: Vec<DraftSelection>,
}

#[derive(Default)]
pub struct DraftsWindow {
    pub pane: Option<DraftPane>,
    pub open: bool,
    facts: BTreeSet<DraftId>,
    choices: BTreeMap<DraftId, DraftId>,
    request: Option<DraftPublish>,
}

impl DraftsWindow {
    pub fn update(&mut self, next: Option<DraftPane>) {
        if self.pane == next {
            return;
        }
        self.facts.clear();
        self.choices.clear();
        self.request = None;
        self.open &= next.is_some();
        self.pane = next;
    }

    pub fn fact_is_selected(&self, id: DraftId) -> bool {
        self.facts.contains(&id)
    }

    pub fn choice_is_selected(&self, group: DraftId, id: DraftId) -> bool {
        self.choices.get(&group) == Some(&id)
    }

    pub fn toggle_fact(&mut self, id: DraftId) {
        if !self.facts.remove(&id) {
            self.facts.insert(id);
        }
    }

    pub fn choose(&mut self, group: DraftId, id: DraftId) {
        if self.choices.get(&group) == Some(&id) {
            self.choices.remove(&group);
        } else {
            self.choices.insert(group, id);
        }
    }

    pub fn has_selection(&self) -> bool {
        !self.facts.is_empty() || !self.choices.is_empty()
    }

    pub fn request_publish(&mut self) {
        let Some(pane) = &self.pane else {
            return;
        };
        let Some(revision) = pane.publish_revision else {
            return;
        };
        if !self.has_selection() {
            return;
        }
        let choices = pane
            .groups
            .iter()
            .filter_map(|group| {
                Some(DraftSelection {
                    chosen: *self.choices.get(&group.id)?,
                    reviewed: group.alternatives.iter().map(|option| option.id).collect(),
                })
            })
            .collect();
        self.request = Some(DraftPublish {
            revision,
            facts: self.facts.clone(),
            choices,
        });
    }

    pub fn take_publish(&mut self) -> Option<DraftPublish> {
        self.request.take()
    }

    pub fn has_publish_request(&self) -> bool {
        self.request.is_some()
    }
}
