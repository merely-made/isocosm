use super::*;
use crate::{Result, simulation::Simulation, directing::readings::{self, Mode}};

impl Simulation {
    pub fn deployment(&self, participant: Id) -> BTreeSet<Id> {
        self.window_for(participant, DEPLOYMENT)
            .and_then(|window| self.attention_window(participant, window.id()).ok())
            .into_iter().flat_map(|(_, _, value)| value.pinned).filter_map(|target| match target {
                Target::Entity(id) => Some(id),
                _ => None,
            }).collect()
    }

    pub fn profile_care(&self, participant: Id, profile: &str) -> Result<BTreeSet<Target>> {
        self.attention_participant(participant)?;
        let mut care = BTreeSet::new();
        match profile {
            DEPLOYMENT => {},
            "mesocosm" => {
                if let Some(e) = self.plays(participant).and_then(|id| self.state.population.get(id)) {
                    care.insert(Target::Lineage(e.lineage.clone()));
                }
            },
            "eponym" => {
                if let Some(subject) = self.plays(participant) {
                    care.insert(Target::Entity(subject));
                    for (first, count) in readings::view(self, subject, Mode::Survival).things {
                        if count == 1 {
                            care.insert(Target::Entity(first));
                        } else if let Some(e) = self.state.population.get(first) {
                            care.insert(Target::Lineage(e.lineage.clone()));
                            care.extend(self.state.spatial_poses.range(first..first + count)
                                .map(|(&id, _)| Target::Entity(id)));
                        }
                    }
                }
            },
            "vtt" => self.table_care(false, |target| { care.insert(target); }),
            _ => return Err("unregistered native attention profile".into()),
        }
        Ok(care)
    }

    fn table_care(&self, entities_only: bool, mut add: impl FnMut(Target)) {
        for (first, group) in &self.state.population.groups {
            if group.entity.authored.is_some() {
                for id in *first..first + group.count { add(Target::Entity(id)); }
            }
        }
        if !entities_only {
            for (id, s) in &self.state.sites { if s.authored.is_some() { add(Target::Site(*id)); } }
            for (id, p) in &self.state.polities { if p.authored.is_some() { add(Target::Faction(*id)); } }
            for (key, e) in &self.state.events { if e.authored.is_some() { add(Target::Event(key.clone())); } }
            for map in self.state.asserted.maps.values() {
                let drawn = map.place.strip_prefix("site:").and_then(|s| s.parse().ok())
                    .filter(|id| self.state.sites.contains_key(id));
                if let Some(site) = drawn.or_else(|| self.authored_site(&map.place).map(|(id, _)| id)) {
                    add(Target::Site(site));
                }
            }
        }
        for note in self.state.notes.iter().filter(|n| n.core.cause.starts_with("assert:")) {
            if let Some(id) = note.core.subject.strip_prefix("entity:").and_then(|s| s.parse().ok()) {
                if self.state.population.get(id).is_some() { add(Target::Entity(id)); }
            }
            if let Some(id) = self.authored_id(&note.core.subject) {
                if self.state.population.get(id).is_some() { add(Target::Entity(id)); }
                else if !entities_only && self.state.sites.contains_key(&id) { add(Target::Site(id)); }
                else if !entities_only && self.state.polities.contains_key(&id) { add(Target::Faction(id)); }
            }
            if !entities_only && let Some(id) = note.core.subject.strip_prefix("site:").and_then(|s| s.parse().ok()) {
                if self.state.sites.contains_key(&id) { add(Target::Site(id)); }
            }
        }
    }

    pub(crate) fn attention_roots(&self) -> BTreeSet<Id> {
        let mut roots = BTreeSet::new();
        let windows = &self.state.attention;
        let table_only = windows.active.values().all(|c| c.profile == "vtt");
        let mut table_read = false;
        for participant in windows.active.values().map(|c| c.participant)
            .collect::<BTreeSet<_>>() {
            let attention = if table_only {
                if self.attention_participant(participant).is_err() { continue; }
                if !table_read {
                    self.table_care(true, |target| {
                        if let Target::Entity(id) = target { roots.insert(id); }
                    });
                    table_read = true;
                }
                windows.for_player(participant, self.played(participant), |_| BTreeSet::new())
            } else {
                let Ok(attention) = self.player_attention(participant) else { continue; };
                attention
            };
            roots.extend(attention.played);
            for target in attention.pinned.into_iter().chain(attention.care) {
                if let Target::Entity(id) = target { roots.insert(id); }
            }
            for region in attention.examined {
                for (&id, resident) in &self.state.spatial_poses {
                    let watched = match &region {
                        Region::Frame { .. } => region.frames(resident.site, resident.pose.at),
                        Region::Site(site) => resident.site == *site,
                        Region::Location(id) => self.state.locations.get(id)
                            .is_some_and(|l| l.sites.contains(&resident.site)),
                    };
                    if watched { roots.insert(id); }
                }
            }
        }
        roots
    }

    pub(crate) fn refresh_attention(&mut self) {
        if self.state.attention.is_empty() { return; }
        let roots = self.attention_roots();
        let windows = &mut self.state.attention;
        for id in windows.root_cache.difference(&roots) {
            windows.released.insert(*id, self.state.tick.saturating_add(self.genesis.rules.collection_buffer));
        }
        windows.released.retain(|id, until| *until > self.state.tick && !roots.contains(id));
        windows.root_cache = roots;
    }

    pub(crate) fn kept_after_refresh(&self) -> BTreeSet<Id> {
        self.kept_with_attention(&self.state.attention.root_cache)
    }

    pub(crate) fn protect_attention(&mut self) {
        if self.state.attention.is_empty() { return; }
        self.join_alike();
    }

    pub(crate) fn join_alike(&mut self) {
        let roots = self.kept_after_refresh();
        let population = &mut self.state.population;
        match &mut self.journal {
            Some(j) => population.restrict_logged(&roots, &mut |first, was| j.group(first, was)),
            None => population.restrict(&roots),
        }
    }
}
