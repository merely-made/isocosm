// SPDX-License-Identifier: MPL-2.0
use super::*;
use mesocosm_runtime::{Runtime, runtime::LineageStart};

pub(super) struct Choice {
    pub range: Result<LineageStart, String>,
    pub site: Option<u64>,
    pub member: Option<u64>,
    pub selected: std::collections::BTreeSet<u64>,
    pub page: usize,
}

impl Choice {
    pub fn new(session: &Session) -> Self {
        Self { range: LineageStart::projection(session), site: None, member: None, selected: Default::default(), page: 0 }
    }

    pub fn select(&mut self, site: u64) {
        self.site = Some(site);
        self.member = None;
        self.selected.clear();
        if let Ok(start) = &self.range {
            self.page = start.homes.keys().position(|&id| id == site).unwrap_or(0) / 8;
        }
    }

    pub fn toggle(&mut self, id: u64) {
        if self.selected.remove(&id) {
            if self.member == Some(id) { self.member = self.selected.first().copied(); }
        } else {
            self.selected.insert(id);
            self.member.get_or_insert(id);
        }
    }

    pub fn enter(&self, ticks: u32) -> Result<Runtime, String> {
        let start = self.range.clone()?;
        let founded = start.projected_world();
        if let Some(site) = self.site {
            if let Some(focus) = self.member {
                start.deploy(founded, ticks, site, self.selected.clone(), focus)
            } else if !start.residents(site)?.is_empty() {
                Err("Select at least one resident to deploy.".into())
            } else {
                start.at_home(founded, ticks, site, None)
            }
        } else {
            start.quick_play(founded, ticks)
        }
    }
}

impl UiState {
    pub(super) fn store_projection(&mut self, version: Version, entry: Entry) -> Result<(), String> {
        let panel = self.founding.as_ref().ok_or("Open the world editor first")?;
        let session = match version {
            Version::Original => panel.original.as_ref().ok_or("No original projection")?,
            Version::Edited => &panel.session,
        };
        let request = match entry {
            Entry::Play => super::super::WorldRequest::Play(Box::new(panel.entry.enter(10)?)),
            Entry::Watch => {
                session.sim.site(panel.site)?;
                super::super::WorldRequest::Watch(Box::new(session.clone()), panel.site)
            }
            Entry::Save => super::super::WorldRequest::Save(Box::new(session.clone())),
        };
        self.world_request = Some(request);
        Ok(())
    }
}
