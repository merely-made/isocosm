use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Travel {
    pub target: Id,
    pub at: [i64; 3],
    pub arrives: Tick,
}

impl Simulation {
    pub(crate) fn travels(&self) -> bool {
        self.genesis.rules.speed.is_some() && self.foraging_enabled()
    }

    pub(crate) fn travels_out_of_view(&self, id: Id) -> bool {
        self.travels() && self.state.spatial_poses.contains_key(&id) && !self.in_view().contains(&id)
    }

    pub(crate) fn in_view(&self) -> BTreeSet<Id> {
        self.state.attention.participants().into_iter().flat_map(|p| self.foreground(p)).collect()
    }

    pub(crate) fn travelling(&self, id: Id) -> bool {
        self.state.spatial_poses.get(&id).is_some_and(|r| r.travel.is_some())
    }

    fn place_route(&self, actor: Id, target: Id, walk: &str) -> Option<u64> {
        let from = self.spatial_pose_at_start(actor)?;
        let to = self.spatial_pose_at_start(target)?;
        if from.site != to.site {
            return None;
        }
        let t = self.genesis.rules.spatial_templates.as_ref()?;
        let profile = self.genesis.rules.step_profiles.get(walk)?;
        let terrain = self.site_geometry(from.site, &embodiment::site_window(t, from.pose.at), profile.places).ok()?;
        let places = &terrain.places;
        let start = self.body_at_start(actor)?.patch?;
        let end = places.place_at(to.pose.at)?;
        Some(places.route(start, end, &profile.body)?.0)
    }

    pub(super) fn travel_target(&self, actor: Id, walk: &str, f: &Foraging) -> Option<Id> {
        let feed = &self.genesis.rules.processes[&f.feed];
        let food = self.food_candidates(actor, feed, f);
        if food.iter().any(|(_, d)| *d <= f.reach) {
            return None;
        }
        food.into_iter()
            .filter(|(_, d)| *d <= f.search)
            .filter_map(|(id, d)| Some((self.place_route(actor, id, walk)?.max(d), id)))
            .min()
            .map(|(_, id)| id)
    }

    pub fn meal_target(&self, actor: Id, walk: &str) -> Option<Id> {
        let f = self.foraging_policy(walk)?;
        if self.food_need_score(actor, &self.genesis.rules.processes[&f.feed]) <= 0 {
            return None;
        }
        self.travel_target(actor, walk, f)
    }

    pub(crate) fn departure(&self, actor: Id, target: Id, walk: &str) -> Result<Travel> {
        let speed = self.genesis.rules.speed.ok_or("travel needs a world speed")?;
        let gap = self.food_gap(actor, target).ok_or("chosen meal is not posed")?;
        let cost = self.place_route(actor, target, walk).ok_or("no route to the chosen meal")?.max(gap);
        let doc = self.body_at_start(actor).and_then(|b| b.body.as_ref()).ok_or("traveller has no body")?;
        let tick = self.genesis.rules.tick_microseconds.unwrap_or(crate::rules::MINUTE_MICROSECONDS);
        let ticks = crate::speed::Speed::ticks(cost, speed.of(doc), tick).ok_or("the traveller cannot move")?;
        let at = self.spatial_pose_at_start(target).ok_or("chosen meal is not posed")?.pose.at;
        Ok(Travel { target, at, arrives: self.state.tick.saturating_add(ticks) })
    }

    pub(crate) fn commit_travel(&mut self, travel: Option<(Id, Travel)>) {
        let Some((id, travel)) = travel else { return };
        if let Some(frame) = &mut self.frame {
            frame.spatial_poses.entry(id).or_insert_with(|| self.state.spatial_poses.get(&id).cloned());
        }
        if let Some(r) = self.state.spatial_poses.get_mut(&id) {
            r.travel = Some(travel);
        }
    }

    pub(crate) fn arrive_travellers(&mut self) {
        let tick = self.state.tick;
        if !self.state.spatial_poses.values().any(|r| r.travel.as_ref().is_some_and(|v| v.arrives <= tick))
            || !self.travels() || !self.tiering() {
            return;
        }
        let Some(t) = self.genesis.rules.spatial_templates.clone() else { return };
        let due: Vec<(Id, Id, isometer_core::Yaw, Travel)> = self.state.spatial_poses.iter()
            .filter_map(|(&id, r)| Some((id, r.site, r.pose.yaw, r.travel.clone().filter(|v| v.arrives <= tick)?)))
            .collect();
        let reach = t.foraging.values().map(|f| f.reach).max().unwrap_or(0);
        for (id, site, yaw, travel) in due {
            if let Some(r) = self.state.spatial_poses.get_mut(&id) {
                r.travel = None;
            }
            let Some(e) = self.state.population.get(id) else { continue };
            if !e.alive || e.body.is_none() || e.resident_site() != Some(site) {
                continue;
            }
            let placed: BTreeMap<Id, Pose> = self.state.spatial_poses.iter()
                .filter(|(other, r)| **other != id && r.site == site).map(|(id, r)| (*id, r.pose.clone())).collect();
            let Ok(pose) = embodiment::arrive_near(self, &t, id, site, travel.target, travel.at, reach, yaw, &placed) else { continue };
            let Ok(terrain) = self.site_geometry(site, &embodiment::site_window(&t, pose.at), t.places) else { continue };
            let Some(patch) = terrain.places.place_at(pose.at) else { continue };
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
                    self.spatial_resolutions.order.push(Publication::Drawn { actor: id, site, pose, patch, arrived });
                }
            }
        }
    }
}
