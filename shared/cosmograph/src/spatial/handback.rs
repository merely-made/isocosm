use super::*;
use std::sync::Arc;

pub const MAX_SLIP_WORK: u16 = 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandbackExertion {
    pub attempted_milli: u32,
    pub slip_work: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effectors: Vec<isometer_core::PartId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExertionSettlement {
    pub attempted_milli: u32,
    pub slip_work: u16,
    pub spent_mg: u64,
}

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exertion: Option<HandbackExertion>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandbackReport {
    pub actor: Id,
    pub patch: std::result::Result<PlaceId, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exertion: Option<ExertionSettlement>,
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
            let index = self.spatial_resolutions.handbacks.len();
            if let Ok(patch) = &patch {
                self.publish_handback(h, *patch)?;
                if let Some(ex) = &h.exertion {
                    self.spatial_resolutions
                        .pending_exertions
                        .push((index, h.actor, h.site, ex.clone()));
                }
            }
            self.spatial_resolutions.handbacks.push(HandbackReport {
                actor: h.actor,
                patch,
                exertion: None,
            });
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
        if !e.alive
            || e.body.is_none()
            || e.resident_site() != Some(h.site)
            || e.body_revision != h.body_revision
            || self.terrain_revision() != h.terrain_revision
        {
            return Err("handback source changed".into());
        }
        self.check_exertion(e, h)?;
        let g = &h.geometry;
        self.within_reach(e, h)?;
        let patch = geometry::check_pose(self, e, h.site, g)?;
        let t = self
            .genesis
            .rules
            .spatial_templates
            .as_ref()
            .ok_or("handback needs templates")?;
        let reach = t.foraging.values().map(|f| f.reach).max().unwrap_or(0);
        if !embodiment::enabled(self) {
            for &c in &h.contacts {
                let r = self
                    .state
                    .spatial_poses
                    .get(&c)
                    .filter(|r| r.site == h.site)
                    .ok_or("handback contact is not posed at its site")?;
                let d = (0..3)
                    .map(|k| g.pose.at[k].abs_diff(r.pose.at[k]))
                    .max()
                    .unwrap_or(0);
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
            let Some(body) = self.state.population.get(other).and_then(|o| o.body.as_ref()) else {
                continue;
            };
            if embodiment::intersects(&own, &embodiment::boxes(body, &r.pose)?) {
                return Err("handback pose intersects another resident".into());
            }
        }
        for &c in &h.contacts {
            let r = self
                .state
                .spatial_poses
                .get(&c)
                .filter(|r| r.site == h.site)
                .ok_or("handback contact is not posed at its site")?;
            let body = self
                .state
                .population
                .get(c)
                .and_then(|o| o.body.as_ref())
                .ok_or("handback contact has no body")?;
            if foraging::gap(&own, &embodiment::boxes(body, &r.pose)?) > reach {
                return Err("handback contact is beyond feeding reach".into());
            }
        }
        Ok(patch)
    }

    fn max_tick_reach(&self, e: &crate::schema::Entity) -> Result<Option<u128>> {
        let Some(speed) = self.genesis.rules.speed else {
            return Ok(None);
        };
        let doc = e.body.as_ref().ok_or("handback body absent")?;
        Ok(Some(
            (u128::from(speed.of(doc)) * u128::from(self.genesis.rules.tick_microseconds()))
                .div_ceil(1_000_000_000)
                .saturating_add(1),
        ))
    }

    fn check_exertion(&self, e: &crate::schema::Entity, h: &Handback) -> Result<()> {
        let Some(ex) = &h.exertion else {
            return Ok(());
        };
        if ex.slip_work > MAX_SLIP_WORK {
            return Err("handback slip work exceeds 1024".into());
        }
        let mut unique = BTreeSet::new();
        for &part in &ex.effectors {
            if !unique.insert(part) || !e.lives(part) {
                return Err("handback exertion names a dead or duplicate effector".into());
            }
        }
        if let Some(reach) = self.max_tick_reach(e)?
            && u128::from(ex.attempted_milli) > reach.saturating_mul(1000)
        {
            return Err("handback attempted exertion exceeds single-tick reach".into());
        }
        Ok(())
    }

    fn within_reach(&self, e: &crate::schema::Entity, h: &Handback) -> Result<()> {
        let (Some(reach), Some(held)) = (
            self.max_tick_reach(e)?,
            self.state.spatial_poses.get(&h.actor),
        ) else {
            return Ok(());
        };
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
            actor: h.actor,
            site: h.site,
            pose: h.geometry.pose.clone(),
            patch,
            arrived,
        });
        Ok(())
    }

    pub(crate) fn settle_handback_exertions(&mut self) -> Result<()> {
        let pending = std::mem::take(&mut self.spatial_resolutions.pending_exertions);
        if pending.is_empty() {
            return Ok(());
        }
        let matter = self.matter();
        for (index, actor, site, ex) in pending {
            let spent_mg = self.settle_one_exertion(actor, site, &ex)?;
            if let Some(report) = self.spatial_resolutions.handbacks.get_mut(index) {
                report.exertion = Some(ExertionSettlement {
                    attempted_milli: ex.attempted_milli,
                    slip_work: ex.slip_work,
                    spent_mg,
                });
            }
        }
        if self.matter() != matter {
            return Err("foreground exertion settlement did not conserve matter".into());
        }
        Ok(())
    }

    fn settle_one_exertion(
        &mut self,
        actor: Id,
        site: Id,
        ex: &HandbackExertion,
    ) -> Result<u64> {
        if ex.attempted_milli == 0 && ex.slip_work == 0 {
            return Ok(0);
        }
        let Some(live) = self.state.population.get(actor) else {
            return Ok(0);
        };
        if !live.alive || live.resident_site() != Some(site) {
            return Ok(0);
        }
        let genesis = Arc::clone(&self.genesis);
        let rules = &genesis.rules;
        let rule = rules.exertion.clone().unwrap_or_default();
        let span = self.state.tick / rule.span.max(1);
        let pulses = 1u32.saturating_add(u32::from(ex.slip_work >= 512));
        let made = live
            .spent
            .filter(|(was, _)| *was == span)
            .map_or(0, |(_, n)| n)
            .saturating_add(pulses);
        let past_ease = made > crate::exertion::easy_with(&rule, live);
        let plan = crate::exertion::upkeep_plan(rules, live).map(|(id, from, into, cap)| {
            (id.to_string(), from, into, cap)
        });
        let act = self.state.next_action;
        let mut stage = self.stage((actor, None), site, ex.effectors.first().copied(), 1, act)?;
        if let Some((upkeep_id, from, into, upkeep_cap)) = plan {
            let cap = if rules.exertion.is_some() {
                rule.cost.min(upkeep_cap)
            } else {
                upkeep_cap
            };
            let charge = if cap == 0 || (!past_ease && ex.slip_work == 0) {
                0
            } else if past_ease {
                cap
            } else {
                u64::try_from(
                    (u128::from(cap) * u128::from(ex.slip_work))
                        .div_ceil(u128::from(MAX_SLIP_WORK)),
                )
                .unwrap_or(cap)
                .min(cap)
            };
            let spent_mg = {
                let mut staged = crate::stage::Staged {
                    sim: self,
                    stage: &mut stage,
                };
                staged.exert_handback(
                    actor,
                    site,
                    (span, made),
                    charge,
                    Some((from, into, &upkeep_id)),
                )
            };
            self.commit(stage, act.saturating_add(1), &upkeep_id);
            Ok(spent_mg)
        } else {
            {
                let mut staged = crate::stage::Staged {
                    sim: self,
                    stage: &mut stage,
                };
                let _ = staged.exert_handback(actor, site, (span, made), 0, None);
            }
            self.commit(stage, act.saturating_add(1), "handback:exertion");
            Ok(0)
        }
    }

    pub(crate) fn publish_pose(
        &mut self,
        actor: Id,
        site: Id,
        pose: Pose,
        patch: PlaceId,
    ) -> Result<Tick> {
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
