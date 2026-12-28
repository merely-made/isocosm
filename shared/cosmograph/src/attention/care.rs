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
            "vtt" => {
                for (first, group) in &self.state.population.groups {
                    if group.entity.authored.is_some() {
                        care.extend((*first..first + group.count).map(Target::Entity));
                    }
                }
                care.extend(self.state.sites.iter().filter(|(_, s)| s.authored.is_some())
                    .map(|(id, _)| Target::Site(*id)));
                care.extend(self.state.polities.iter().filter(|(_, p)| p.authored.is_some())
                    .map(|(id, _)| Target::Faction(*id)));
                care.extend(self.state.events.iter().filter(|(_, e)| e.authored.is_some())
                    .map(|(key, _)| Target::Event(key.clone())));
                for map in self.state.asserted.maps.values() {
                    let drawn = map.place.strip_prefix("site:").and_then(|s| s.parse().ok())
                        .filter(|id| self.state.sites.contains_key(id));
                    if let Some(site) = drawn.or_else(|| self.authored_site(&map.place).map(|(id, _)| id)) {
                        care.insert(Target::Site(site));
                    }
                }
                for note in self.state.notes.iter().filter(|n| n.core.cause.starts_with("assert:")) {
                    if let Some(id) = note.core.subject.strip_prefix("entity:").and_then(|s| s.parse().ok()) {
                        if self.state.population.get(id).is_some() { care.insert(Target::Entity(id)); }
                    }
                    if let Some(id) = self.authored_id(&note.core.subject) {
                        if self.state.population.get(id).is_some() { care.insert(Target::Entity(id)); }
                        else if self.state.sites.contains_key(&id) { care.insert(Target::Site(id)); }
                        else if self.state.polities.contains_key(&id) { care.insert(Target::Faction(id)); }
                    }
                    if let Some(id) = note.core.subject.strip_prefix("site:").and_then(|s| s.parse().ok()) {
                        if self.state.sites.contains_key(&id) { care.insert(Target::Site(id)); }
                    }
                }
            },
            _ => return Err("unregistered native attention profile".into()),
        }
        Ok(care)
    }

    pub(crate) fn attention_roots(&self) -> BTreeSet<Id> {
        let mut roots = BTreeSet::new();
        for participant in self.state.attention.active.values().map(|c| c.participant)
            .collect::<BTreeSet<_>>() {
            let Ok(attention) = self.player_attention(participant) else { continue; };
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

    pub(crate) fn protect_attention(&mut self) {
        if self.state.attention.is_empty() { return; }
        let roots = self.kept();
        let population = &mut self.state.population;
        match &mut self.journal {
            Some(j) => population.restrict_logged(&roots, &mut |first, was| j.group(first, was)),
            None => population.restrict(&roots),
        }
    }
}
