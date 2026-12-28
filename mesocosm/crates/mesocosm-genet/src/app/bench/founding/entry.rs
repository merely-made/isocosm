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


impl Bench {
    pub(super) fn store_projection(&mut self, version: Version, entry: Entry) -> Result<(), String> {
        let folder = self
            .world_directory
            .as_ref()
            .ok_or("No home directory for saved worlds")?;
        let panel = self
            .founding
            .as_mut()
            .ok_or("Open the founding editor first")?;
        let session = match version {
            Version::Original => panel.original.as_ref().ok_or("No original projection")?,
            Version::Edited => &panel.session,
        };
        if entry == Entry::Watch && !session.sim.state().sites.contains_key(&panel.site) {
            return Err(format!("Site {} does not exist in this world.", panel.site));
        }
        let play = if entry == Entry::Play {
            Some(panel.entry.enter(crate::app::HostConfig::default().ticks_per_second)?)
        } else { None };
        let dir = Panel::save(session, folder)?;
        panel.notice = format!("Saved {}", dir.display());
        if entry != Entry::Save {
            let mut child = std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
            if let Some(runtime) = play {
                let trace = dir.join("world.json");
                crate::played::write_world_trace(&trace, &runtime)?;
                child.arg("--watch").arg(trace);
            } else {
                child.arg("--enter-world").arg(dir.join("entry.json")).arg("--watch-site").arg(panel.site.to_string());
            }
            child
                .arg("--trace")
                .arg(dir.join("world.json"))
                .arg("--capture")
                .arg(dir.join("scene.png"))
                .arg("--receipt")
                .arg(dir.join("receipt.json"))
                .spawn()
                .map_err(|e| format!("Saved {}. Could not enter: {e}", dir.display()))?;
        }
        Ok(())
    }
}
