use std::collections::BTreeMap;

use cosmograph::{Command, Session};

pub struct CommandBatch<T> {
    pub value: T,
    pub commands: Vec<Command>,
    pub final_tick: Option<u64>,
    pub section_updates: BTreeMap<String, Option<Vec<u8>>>,
}

pub struct BatchCommit<'a> {
    pub before: &'a Session,
    pub before_sections: &'a BTreeMap<String, Vec<u8>>,
    pub before_revision: u64,
    pub candidate: &'a Session,
    pub sections: &'a BTreeMap<String, Vec<u8>>,
    pub revision: u64,
    pub cut: super::Cut,
}

pub trait CommitGate {
    fn before_batch(&self, batch: BatchCommit<'_>) -> Result<(), String> {
        self.before_publish(
            batch.before,
            batch.before_sections,
            batch.before_revision,
            batch.candidate,
            batch.sections,
            batch.revision,
        )
    }

    fn before_publish(
        &self,
        before: &Session,
        before_sections: &BTreeMap<String, Vec<u8>>,
        before_revision: u64,
        candidate: &Session,
        candidate_sections: &BTreeMap<String, Vec<u8>>,
        candidate_revision: u64,
    ) -> Result<(), String>;
}
