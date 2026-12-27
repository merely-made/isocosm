use crate::{anatomy::books, meaning::mass, schema::*, simulation::Simulation};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub mod diagnostic;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watched {
    pub tick: Tick,
    pub process: Key,
    pub actor: Id,
    pub target: Option<Id>,
    pub count: u64,
    pub target_matter: u128,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Watch {
    processes: BTreeSet<Key>,
    acts: Vec<Watched>,
    kept: usize,
    pub(crate) hazard_hits: u64,
    kept_hazard_hits: u64,
    pub(crate) hazard_deaths: u64,
    kept_hazard_deaths: u64,
    ecology: Option<crate::ecology::JointCapture>,
    diagnostic: Option<diagnostic::Sink>,
}

impl Watch {
    pub(crate) fn diagnosing(&self) -> bool {
        self.diagnostic.is_some()
    }
}

impl Simulation {
    pub(crate) fn begin_ecology_witness(&mut self, spec: &crate::ecology::JointSpec) -> crate::Result<()> {
        if self.watch.ecology.is_some() { return Err("joint witness capture is already active".into()); }
        self.watch.ecology = Some(crate::ecology::JointCapture { spec: spec.clone(), acts: vec![], kept: 0 });
        Ok(())
    }

    pub(crate) fn end_ecology_witness(&mut self) -> Vec<crate::ecology::ActionProof> {
        self.watch.ecology.take().map_or_else(Vec::new, |capture| capture.acts)
    }

    pub(crate) fn ecology_spec(&self, process: &str) -> Option<&crate::ecology::JointSpec> {
        self.watch.ecology.as_ref().filter(|capture|
            capture.spec.observes(process)).map(|capture| &capture.spec)
    }

    pub(crate) fn record_ecology(&mut self, act: crate::ecology::ActionProof) {
        if let Some(capture) = &mut self.watch.ecology { capture.acts.push(act); }
    }
    pub fn minute_hazard_hits(&self) -> u64 {
        self.watch.hazard_hits
    }

    pub fn minute_hazard_deaths(&self) -> u64 {
        self.watch.hazard_deaths
    }

    pub fn watch(&mut self, process: &str) {
        self.watch.processes.insert(process.into());
    }

    pub fn take_watched(&mut self) -> Vec<Watched> {
        std::mem::take(&mut self.watch.acts)
    }

    pub(crate) fn watching(&self, process: &str, target: Option<Id>) -> Option<u128> {
        if !self.watch.processes.contains(process) {
            return None;
        }
        let held = target.and_then(|t| self.body_at_start(t));
        Some(held.map_or(0, |e| mass(&books(e), &self.genesis.rules)))
    }

    pub(crate) fn watched(&mut self, act: Watched) {
        self.watch.acts.push(act);
    }

    pub(crate) fn watch_from(&mut self) {
        self.diagnostic_checkpoint();
        self.watch.kept = self.watch.acts.len();
        self.watch.kept_hazard_hits = self.watch.hazard_hits;
        self.watch.kept_hazard_deaths = self.watch.hazard_deaths;
        if let Some(capture) = &mut self.watch.ecology { capture.kept = capture.acts.len(); }
    }

    pub(crate) fn unwatch(&mut self) {
        self.diagnostic_rollback();
        self.watch.acts.truncate(self.watch.kept);
        self.watch.hazard_hits = self.watch.kept_hazard_hits;
        self.watch.hazard_deaths = self.watch.kept_hazard_deaths;
        if let Some(capture) = &mut self.watch.ecology { capture.acts.truncate(capture.kept); }
    }
}
