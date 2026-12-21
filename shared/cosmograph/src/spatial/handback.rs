use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handback {
    pub actor: Id,
    pub site: Id,
    pub body_revision: u64,
    pub terrain_revision: Key,
    pub geometry: ArrivalGeometry,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contacts: Vec<Id>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandbackReport {
    pub actor: Id,
    pub patch: std::result::Result<PlaceId, String>,
}

impl Simulation {
    pub(crate) fn hand_back(&mut self, inputs: &[Handback]) -> Result<()> {
        let mut seen = BTreeSet::new();
        if !inputs.iter().all(|h| seen.insert(h.actor)) {
            return Err("duplicate foreground handback".into());
        }
        let matter = self.matter();
        let mut ordered: Vec<&Handback> = inputs.iter().collect();
        ordered.sort_by_key(|h| h.actor);
        for h in ordered {
            let patch = self.check_handback(h);
            if let Ok(patch) = &patch {
                self.publish_handback(h, *patch)?;
            }
            self.spatial_resolutions.handbacks.push(HandbackReport { actor: h.actor, patch });
        }
        if self.matter() != matter {
            return Err("a foreground handback moved matter".into());
        }
        Ok(())
    }

    fn check_handback(&self, h: &Handback) -> Result<PlaceId> {
        let e = self.state.population.get(h.actor).ok_or("handback actor absent")?;
        let posed = match self.state.spatial_poses.get(&h.actor) {
            Some(held) => held.site == h.site,
            None => e.patch.is_some_and(|p| p.site == h.site),
        };
        if !posed {
            return Err("handback actor has no pose or patch at its site".into());
        }
        if !e.alive || e.body.is_none() || e.resident_site() != Some(h.site)
            || e.body_revision != h.body_revision || self.terrain_revision() != h.terrain_revision {
            return Err("handback source changed".into());
        }
        let g = &h.geometry;
        self.within_reach(e, h)?;
        let patch = geometry::check_pose(self, e, h.site, g)?;
        let t = self.genesis.rules.spatial_templates.as_ref().ok_or("handback needs templates")?;
        let reach = t.foraging.values().map(|f| f.reach).max().unwrap_or(0);
        if !embodiment::enabled(self) {
            for &c in &h.contacts {
                let r = self.state.spatial_poses.get(&c).filter(|r| r.site == h.site)
                    .ok_or("handback contact is not posed at its site")?;
                let d = (0..3).map(|k| g.pose.at[k].abs_diff(r.pose.at[k])).max().unwrap_or(0);
                if d > reach.saturating_add(1) {
                    return Err("handback contact is beyond feeding reach".into());
                }
            }
            return Ok(patch);
        }
        let doc = e.body.as_ref().ok_or("handback body absent")?;
        let own = embodiment::boxes(doc, &g.pose)?;
        for (&other, r) in &self.state.spatial_poses {
            if other == h.actor || r.site != h.site {
                continue;
            }
            let Some(body) = self.state.population.get(other).and_then(|o| o.body.as_ref()) else { continue };
            if embodiment::intersects(&own, &embodiment::boxes(body, &r.pose)?) {
                return Err("handback pose intersects another resident".into());
            }
        }
        for &c in &h.contacts {
            let r = self.state.spatial_poses.get(&c).filter(|r| r.site == h.site)
                .ok_or("handback contact is not posed at its site")?;
            let body = self.state.population.get(c).and_then(|o| o.body.as_ref())
                .ok_or("handback contact has no body")?;
            if foraging::gap(&own, &embodiment::boxes(body, &r.pose)?) > reach {
                return Err("handback contact is beyond feeding reach".into());
            }
        }
        Ok(patch)
    }

    fn within_reach(&self, e: &crate::schema::Entity, h: &Handback) -> Result<()> {
        let (Some(speed), Some(held)) = (self.genesis.rules.speed, self.state.spatial_poses.get(&h.actor)) else {
            return Ok(());
        };
        let doc = e.body.as_ref().ok_or("handback body absent")?;
        let reach = (u128::from(speed.of(doc)) * u128::from(self.genesis.rules.tick_microseconds()))
            .div_ceil(1_000_000_000).saturating_add(1);
        let (to, from) = (h.geometry.pose.at, held.pose.at);
        let [dx, dz] = [0, 2].map(|k| u128::from(to[k].abs_diff(from[k])));
        if dx * dx + dz * dz > reach.saturating_mul(reach) {
            return Err("handback pose is beyond the body's reach in a tick".into());
        }
        Ok(())
    }

    fn publish_handback(&mut self, h: &Handback, patch: PlaceId) -> Result<()> {
        let arrived = self.publish_pose(h.actor, h.site, h.geometry.pose.clone(), patch)?;
        self.spatial_resolutions.order.push(Publication::Drawn {
            actor: h.actor, site: h.site, pose: h.geometry.pose.clone(), patch, arrived });
        Ok(())
    }

    pub(crate) fn publish_pose(&mut self, actor: Id, site: Id, pose: Pose, patch: PlaceId) -> Result<Tick> {
        if let Some(j) = &mut self.journal {
            let population = &self.state.population;
            if let Some((&first, _)) = population.groups.range(..=actor).next_back() {
                for key in [first, actor, actor.saturating_add(1)] {
                    j.group(key, population.groups.get(&key));
                }
            }
        }
        let e = self.state.population.lift(actor)?;
        e.patch = Some(patch);
        let arrived = e.arrived;
        self.keep_spatial_pose(actor, site, pose);
        Ok(arrived)
    }

    pub fn spatial_handbacks(&self) -> &[HandbackReport] {
        &self.spatial_resolutions.handbacks
    }
}
