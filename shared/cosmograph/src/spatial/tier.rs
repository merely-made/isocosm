use crate::{Simulation, attention::Region, operations::Window, schema::*, spatial::{Pose, embodiment}};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type FarFood = BTreeMap<(Id, Key), u64>;

impl Simulation {
    pub(crate) fn spatial_boundary(&self, end: Tick, settle_next: bool, due: Option<Tick>) -> Tick {
        let now = self.state.tick;
        if end <= now.saturating_add(1) {
            return end;
        }
        let attention = &self.state.attention;
        let poses = &self.state.spatial_poses;
        if attention.is_empty() && (self.genesis.rules.spatial_templates.is_none()
            || !(self.travels() || embodiment::walking_rules(self).is_some_and(|w| w.balance)))
        {
            return end;
        }
        if settle_next || due == Some(now + 1) {
            return now + 1;
        }
        due.into_iter()
            .chain(attention.next_release())
            .chain(poses.values().filter_map(|r| r.travel.as_ref().map(|t| t.arrives)))
            .chain(self.journeys.as_ref().and_then(crate::journey::Journeys::next))
            .chain(self.state.spreads.transit.iter().map(|t| t.arrives))
            .chain(self.next_turn())
            .filter(|&tick| tick > now)
            .min().unwrap_or(end).min(end)
    }

    pub fn near(&self, id: Id) -> bool {
        let w = &self.state.attention;
        w.is_empty() || w.foreground(id, 1) || w.buffered(self.state.tick).contains(&id)
    }

    pub fn foreground(&self, participant: Id) -> Vec<Id> {
        let played: BTreeSet<Id> = self.played(participant).into_iter().collect();
        let frames = self.state.attention.frames_of(participant);
        let centre = |r: &Region| match r {
            Region::Frame { site, min, max } => Some((*site, [(min[0] + max[0]) / 2, (min[1] + max[1]) / 2])),
            _ => None,
        };
        let centres: Vec<(Id, [i64; 2])> = frames.iter().filter_map(centre).collect();
        let mut chosen: Vec<(bool, u64, Id)> = Vec::new();
        for (&id, r) in &self.state.spatial_poses {
            let Some(e) = self.state.population.get(id) else { continue };
            if !e.alive || e.resident_site() != Some(r.site) || !self.near(id) {
                continue;
            }
            let framed = frames.iter().any(|f| f.frames(r.site, r.pose.at));
            if !played.contains(&id) && !framed {
                continue;
            }
            let distance = centres.iter().filter(|(site, _)| *site == r.site)
                .map(|(_, c)| r.pose.at[0].abs_diff(c[0]).max(r.pose.at[2].abs_diff(c[1])))
                .min().unwrap_or(u64::MAX);
            chosen.push((!played.contains(&id), distance, id));
        }
        chosen.sort();
        let cap = self.genesis.rules.limits.foreground() as usize;
        chosen.into_iter().take(cap).map(|(_, _, id)| id).collect()
    }

    pub(super) fn tiering(&self) -> bool {
        !self.spatial_resolutions.enabled || self.spatial_resolutions.birth_enabled
    }

    pub(crate) fn unplace_far(&mut self) {
        let windows = &self.state.attention;
        if windows.is_empty() || !self.tiering() {
            return;
        }
        let buffered = windows.buffered(self.state.tick);
        let far: Vec<Id> = self
            .state
            .spatial_poses
            .keys()
            .copied()
            .filter(|id| !windows.foreground(*id, 1) && !buffered.contains(id))
            .filter(|id| !self.state.population.get(*id).is_some_and(|e| e.alive && self.genesis.rules.soil_beds.get(&e.place).is_some_and(|bed| bed.rooted(e))))
            .collect();
        for id in far {
            if let Some(j) = &mut self.journal {
                let population = &self.state.population;
                if let Some((&first, _)) = population.groups.range(..=id).next_back() {
                    for key in [first, id, id.saturating_add(1)] {
                        j.group(key, population.groups.get(&key));
                    }
                }
            }
            self.state.spatial_poses.remove(&id);
            if let Ok(e) = self.state.population.lift(id) {
                e.patch = None;
            }
            if self.spatial_resolutions.enabled {
                self.spatial_resolutions.order.push(super::Publication::Unplaced(id));
            }
        }
    }

    pub(crate) fn draw_into_frames(&mut self) -> bool {
        let Some(t) = self.genesis.rules.spatial_templates.clone() else {
            return false;
        };
        if !self.tiering() {
            return false;
        }
        let mut retry = false;
        for frame in self.state.attention.frames() {
            let Region::Frame { site, min, max } = frame else { continue };
            let area = |a: [i64; 2], b: [i64; 2]| ((b[0] - a[0]).max(0) * (b[1] - a[1]).max(0)) as u128;
            let (whole, seen) = (area(t.window.min, t.window.max), area(min, max));
            if whole == 0 {
                continue;
            }
            let s = &self.state;
            let mut members: Vec<Id> = Vec::new();
            for (&first, g) in &s.population.groups {
                let e = &g.entity;
                if e.alive && e.body.is_some() && e.journey.is_none() && e.resident_site() == Some(site)
                    && !crate::directing::is_participant(e) {
                    let bed = self.genesis.rules.soil_beds.get(&site);
                    members.extend((first..first + g.count).filter(|id| bed.is_none_or(|b| !b.colonies.contains_key(id) && (!b.rooted(e) || s.spatial_poses.contains_key(id)))));
                }
            }
            let inside = members.iter().filter(|id| s.spatial_poses.get(id)
                .is_some_and(|r| frame.frames(r.site, r.pose.at))).count() as u128;
            let share = (members.len() as u128 * seen + whole / 2) / whole;
            let want = share.saturating_sub(inside) as usize;
            if want == 0 {
                continue;
            }
            let (seed, tick) = (self.genesis.seed, s.tick);
            let mut far: Vec<Id> = members.into_iter().filter(|id| !s.spatial_poses.contains_key(id)).collect();
            retry |= !far.is_empty();
            far.sort_by_key(|id| (crate::draw(seed, "frame-draw", &[*id, tick]), *id));
            let mut placed: BTreeMap<Id, Pose> = s.spatial_poses.iter()
                .filter(|(_, r)| r.site == site).map(|(id, r)| (*id, r.pose.clone())).collect();
            let within = Window { min, max, depth: t.window.depth };
            let mut drawn = Vec::new();
            let mut crowded = BTreeSet::new();
            for id in far {
                if drawn.len() == want {
                    break;
                }
                let stance = embodiment::draw_within(self, &t, id, site, &within, &placed, &mut crowded).ok()
                    .filter(|pose| frame.frames(site, pose.at))
                    .and_then(|pose| {
                        let terrain = self.site_geometry(site, &embodiment::site_window(&t, pose.at), t.places).ok()?;
                        Some((terrain.places.place_at(pose.at)?, pose))
                    });
                let Some((patch, pose)) = stance else { break };
                placed.insert(id, pose.clone());
                drawn.push((id, pose, patch));
            }
            for (id, pose, patch) in drawn {
                if let Some(j) = &mut self.journal {
                    let population = &self.state.population;
                    if let Some((&first, _)) = population.groups.range(..=id).next_back() {
                        for key in [first, id, id.saturating_add(1)] {
                            j.group(key, population.groups.get(&key));
                        }
                    }
                }
                if let Ok(e) = self.state.population.lift(id) {
                    e.patch = Some(patch);
                    let arrived = e.arrived;
                    self.keep_spatial_pose(id, site, pose.clone());
                    if self.spatial_resolutions.enabled {
                        self.spatial_resolutions.order.push(super::Publication::Drawn { actor: id, site, pose, patch, arrived });
                    }
                }
            }
        }
        retry
    }

    pub(crate) fn far_food_table(&self) -> Option<FarFood> {
        let t = self.genesis.rules.spatial_templates.as_ref()?;
        if self.state.attention.is_empty() || t.foraging.is_empty() {
            return None;
        }
        let rules = &self.genesis.rules;
        let mut table = FarFood::new();
        for f in t.foraging.values() {
            let Some(p) = rules.processes.get(&f.feed) else { continue };
            let needs: Vec<&Key> = p.requires.iter().filter_map(|q| match q {
                crate::rules::Query::Trait { who: crate::rules::Binding::Actor, key } => Some(key),
                _ => None,
            }).collect();
            for g in self.state.population.groups.values() {
                let e = &g.entity;
                let Some(site) = e.resident_site() else { continue };
                if e.alive && needs.iter().all(|k| e.traits.contains(*k)) {
                    *table.entry((site, f.feed.clone())).or_default() += g.count;
                }
            }
        }
        Some(table)
    }

    pub(crate) fn far_meal(&self, actor: Id, feed: &str) -> bool {
        let Some(table) = &self.far_food else { return true };
        let Some(e) = self.state.population.get(actor) else { return false };
        let Some(site) = e.resident_site() else { return false };
        let rules = &self.genesis.rules;
        let Some(p) = rules.processes.get(feed) else { return false };
        let prey = self.prey_matter(actor, p);
        if prey == 0 {
            return false;
        }
        let foragers = table.get(&(site, feed.to_string())).copied().unwrap_or(0);
        let meal = p.effects.iter().find_map(|x| match x {
            crate::rules::Effect::Eat { amount: crate::rules::Amount::Fixed(n), .. } => Some(*n),
            _ => None,
        }).unwrap_or(1);
        let period = self.state.lineages.get(&e.lineage).and_then(|l| l.decides).unwrap_or(1);
        let half = rules.spatial_templates.as_ref().and_then(|t| t.foraging.values().find(|f| f.feed == feed))
            .map_or(1, |f| f.far_half);
        let k = u128::from(meal.max(1) * period * half.max(1));
        let draw = crate::draw(self.genesis.seed, "far-meal", &[actor, self.state.tick]) % 1_000_000;
        u128::from(draw) < encounter(prey / u128::from(foragers.max(1)), k)
    }
}

pub(crate) fn encounter(share: u128, k: u128) -> u128 {
    share * 1_000_000 / (share + k.max(1))
}
