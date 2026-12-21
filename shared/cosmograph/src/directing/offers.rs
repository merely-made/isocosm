use super::choice::{destinations, moves, serves_need};
use crate::{rules::*, schema::*, simulation::Simulation};
use std::collections::BTreeMap;

pub(super) type Elsewhere = BTreeMap<Id, Vec<usize>>;

pub(super) fn served(p: &Process, pressing: &[&Need], elsewhere: &Elsewhere, here: Option<&Site>) -> Vec<usize> {
    let mut by: Vec<usize> = (0..pressing.len()).filter(|&k| serves_need(p, pressing[k])).collect();
    for k in here.into_iter().flat_map(|s| destinations(p, s)).flat_map(|to| elsewhere.get(&to).into_iter().flatten()) {
        if !by.contains(k) {
            by.push(*k);
        }
    }
    by
}

impl Simulation {
    pub(super) fn elsewhere(&self, actor: Id, place: Id, pressing: &[&Need]) -> Elsewhere {
        let mut out = Elsewhere::new();
        if pressing.is_empty() || self.sense_reach(actor) == 0 {
            return out;
        }
        let (Some(body), Some(here)) = (self.body_at_start(actor), self.site_at_start(place)) else {
            return out;
        };
        if body.resident_site() != Some(place) {
            return out;
        }
        let of_place = |q: &Query| {
            matches!(
                q,
                Query::Account { who: Binding::Place, .. }
                    | Query::Condition { .. }
                    | Query::Sensed { .. }
                    | Query::Members { .. }
                    | Query::MembersBelow { .. }
                    | Query::MembersPer { .. }
                    | Query::MembersPerHead { .. }
                    | Query::FoodPerHead { .. }
                    | Query::EdiblePerHead { .. }
                    | Query::SoilContact(_)
                    | Query::MigrationMotive { .. }
            )
        };
        let own = |p: &&Process| {
            p.causation != Causation::Agentless
                && !moves(p)
                && pressing.iter().any(|n| serves_need(p, n))
                && p.requires.iter().all(|q| match q {
                    Query::Trait { who: Binding::Actor, key } => body.traits.contains(key),
                    _ => true,
                })
                && p.requires.iter().filter(|q| !of_place(q) && !crate::targets::reads_prey(q)).all(|q| {
                    self.process_query(actor, None, place, self.bind_part(actor, p), p, q).is_ok()
                })
        };
        let acts: Vec<&Process> = self.genesis.rules.processes.values().filter(own).collect();
        for (k, need) in pressing.iter().enumerate() {
            let serving: Vec<&Process> = acts.iter().copied().filter(|p| serves_need(p, need)).collect();
            if serving.is_empty() || serving.iter().any(|p| self.works_at(actor, p, place)) {
                continue;
            }
            for route in &here.routes {
                if serving.iter().any(|p| self.works_at(actor, p, route.to)) {
                    out.entry(route.to).or_default().push(k);
                }
            }
        }
        out
    }
}
