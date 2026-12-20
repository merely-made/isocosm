use super::{
    super::aggregate::{self, Pending},
    Crowd, Who,
};
use crate::{
    Result,
    rules::{Process, Query, Target},
    schema::*,
};
use std::collections::BTreeMap;

const CHILD: &str = "sim:child";
const PARENT: &str = "sim:parent";

pub(super) fn relational(p: &Process) -> bool {
    p.requires
        .iter()
        .any(|q| matches!(q, Query::Related { .. }))
}

fn accepts(selector: &Target, actor: &Entity, e: &Entity) -> bool {
    (!selector.same_place || actor.resident_site().is_some_and(|site| e.resident_site() == Some(site)))
        && selector.alive.is_none_or(|alive| alive == e.alive)
        && selector.lineage.as_ref().is_none_or(|l| *l == e.lineage)
        && (selector.among.is_empty() || selector.among.contains(&e.lineage))
}

impl Crowd<'_> {
    pub(super) fn lift(&mut self, e: &Entity) -> Id {
        let slot = self.bins.get_mut(e).expect("a lifted member's bin exists");
        *slot -= 1;
        if *slot == 0 {
            self.bins.remove(e);
            self.remove_bin_index(e);
        }
        self.adopt(e.clone())
    }

    fn adopt(&mut self, e: Entity) -> Id {
        let id = self.next_kin;
        self.next_kin += 1;
        self.insert_kin(id, e);
        id
    }

    pub(super) fn bond(&mut self, parent: (&Who, &Entity), young: &Key, children: Vec<Entity>) {
        let p = match parent.0 {
            Who::Kin(id) => *id,
            Who::Bin => self.lift(parent.1),
        };
        for child in children {
            let c = self.adopt(child);
            self.relations.insert((p, CHILD.into(), c));
            self.relations.insert((c, PARENT.into(), p));
            self.young.insert(c, young.clone());
        }
    }

    pub(super) fn bonding(born: &Pending, after: &Entity) -> Option<Key> {
        match born {
            Pending::Hatch {
                young: Some(key), ..
            } if after.alive => Some(key.clone()),
            _ => None,
        }
    }

    fn bonded(&self, id: Id) -> bool {
        let Some(e) = self.kin.get(&id).filter(|e| e.alive) else {
            return false;
        };
        let unweaned = |c: &Id| {
            let weans = self.young.get(c);
            self.kin
                .get(c)
                .is_some_and(|y| y.alive && weans.is_some_and(|k| y.traits.contains(k)))
        };
        let living = |p: &Id| self.kin.get(p).is_some_and(|p| p.alive);
        self.relations.iter().any(|(s, kind, o)| {
            *s == id
                && ((kind == CHILD && unweaned(o))
                    || (kind == PARENT && unweaned(&id) && living(o)))
        }) && e.alive
    }

    pub(super) fn release(&mut self) {
        let loose: Vec<Id> = self
            .kin
            .keys()
            .copied()
            .filter(|id| !self.bonded(*id))
            .collect();
        for id in loose {
            let e = self.remove_kin(id).expect("listed above");
            self.insert_bin(e, 1);
            self.relations.retain(|(s, _, o)| *s != id && *o != id);
            self.young.remove(&id);
        }
    }

    pub(super) fn related(&mut self, p: &Process, acting: Vec<(Entity, u64, Who)>) -> Result<()> {
        let selector = p
            .target
            .as_ref()
            .ok_or(format!("{} relates to no target", p.id))?;
        let rules = &self.world.genesis.rules;
        let start = self.sites.clone();
        let draws = BTreeMap::new();
        for (e, n, who) in acting {
            self.work.evaluations += 1;
            self.work.represented += n;
            let Who::Kin(id) = who else {
                self.work.blocked += n;
                continue;
            };
            let a = aggregate::Act {
                start: &start[&e.place],
                count: 1,
                tick: self.tick,
                rules,
                lineages: Some(&self.lineages),
                draws: &draws,
                seed: Some(self.world.genesis.seed),
                meal: None,
            };
            let chosen = self.kin.iter().find(|(c, t)| {
                let related = |kind: &Key| Ok(self.relations.contains(&(id, kind.clone(), **c)));
                **c != id
                    && accepts(selector, &e, t)
                    && aggregate::holds_on(p, (&e, t), &related, &a)
            });
            let Some((c, target)) = chosen.map(|(c, t)| (*c, t.clone())) else {
                self.work.blocked += 1;
                continue;
            };
            let related = |kind: &Key| Ok(self.relations.contains(&(id, kind.clone(), c)));
            let mut site = self.sites[&e.place].clone();
            let done = aggregate::act_on(p, (&e, &target), &related, &mut site, a)?;
            let Some((acted, target)) = done else {
                self.work.blocked += 1;
                continue;
            };
            if !acted.born.is_empty() {
                return Err(format!("{}: a related act's births run individually", p.id));
            }
            self.sites.insert(e.place, site);
            self.learn(&acted.lessons);
            self.insert_kin(id, acted.member);
            self.insert_kin(c, target);
            self.work.accepted += 1;
        }
        Ok(())
    }
}
