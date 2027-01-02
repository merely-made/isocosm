use super::*;

pub(super) struct Birth {
    offset: usize,
    parent: Ancestry,
    site: Option<Id>,
}

impl Stage {
    pub(super) fn born(&mut self, id: Id, child: Entity) {
        let parent = &self.bodies[&id];
        if child.alive
            && let Some(ancestry) = &parent.ancestry
        {
            self.family.push(Birth {
                offset: self.births.len(),
                parent: ancestry.clone(),
                site: parent.resident_site(),
            });
        }
        self.births.push(child);
        self.parents.push(id);
    }

    pub(super) fn made(&mut self, id: Id, output: Entity) {
        self.births.push(output);
        self.parents.push(id);
        self.made = true;
    }

    pub(super) fn paid_before(&self, id: Id) -> Option<&Arc<Entity>> {
        self.paid_base.as_ref().filter(|_| id == self.actor)
    }
}

impl Simulation {
    pub(super) fn work_fits(&self, stage: &Stage) -> bool {
        stage.paid_base.as_ref().is_none_or(|before| {
            self.state
                .population
                .get(stage.actor)
                .is_some_and(|live| live.work == before.work)
        })
    }

    pub(super) fn publish_births(&mut self, stage: &mut Stage) {
        let Some(depth) = self
            .genesis
            .rules
            .continuity
            .as_ref()
            .and_then(|r| r.isolation_depth)
        else {
            return;
        };
        for fact in &stage.family {
            let child = &mut stage.births[fact.offset];
            let line = self
                .state
                .lineages
                .get_mut(&child.lineage)
                .expect("registered parent lineage");
            if let Some(journal) = &mut self.journal {
                journal.lineage(&child.lineage, line);
            }
            let at = BirthEvent {
                tick: self.state.tick,
                order: self.state.population.next_id + fact.offset as u64,
            };
            crate::lineage::continuity::descend(line, &fact.parent, fact.site, child, at, depth);
        }
    }
}
