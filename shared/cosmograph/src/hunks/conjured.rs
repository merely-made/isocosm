use super::work::Worked;
use crate::{Result, schema::*, simulation::Simulation, simulation::Work, terrain::View};
use isometer_core::{
    ground::AIR,
    hunk::{CubeRotation, HunkContent},
};
use isometer_space::{Edit, Op, Shape, hunks::MatterTo, store};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conjured {
    pub site: Id,
    pub effect: Id,
    pub caster: Id,
    pub content: HunkContent,
    pub at: [i64; 3],
    pub expires: Tick,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub opened: bool,
}

fn written(w: &Worked, air: u8) -> Vec<(Id, HunkContent, [i64; 3])> {
    let mut out = Vec::new();
    for (site, cells) in &w.written {
        let solid: BTreeMap<[i64; 3], u8> = cells
            .iter()
            .filter(|(_, m)| **m != air)
            .map(|(c, m)| (*c, *m))
            .collect();
        if solid.values().any(|m| *m == AIR) {
            continue;
        }
        if solid.is_empty() {
            continue;
        }
        let lo = [0, 1, 2].map(|k| solid.keys().map(|c| c[k]).min().unwrap_or(0));
        let hi = [0, 1, 2].map(|k| solid.keys().map(|c| c[k] + 1).max().unwrap_or(1));
        let size = [0, 1, 2].map(|k| (hi[k] - lo[k]) as u32);
        let content = HunkContent::from_fn(size, |v| {
            solid
                .get(&[0, 1, 2].map(|k| lo[k] + i64::from(v[k])))
                .copied()
                .unwrap_or(AIR)
        });
        out.push((*site, content, lo));
    }
    out
}

fn identity() -> CubeRotation {
    CubeRotation::all().next().expect("the cube has rotations")
}

impl Simulation {
    pub fn conjure(
        &mut self,
        site: Id,
        edit: Edit,
        effect: Id,
        caster: Id,
        lasts: Option<Tick>,
    ) -> Result<()> {
        self.admit(site, &edit)?;
        self.conjure_held(site, edit, None, effect, caster, lasts)
    }

    pub(super) fn conjure_held(
        &mut self,
        site: Id,
        edit: Edit,
        content: Option<HunkContent>,
        effect: Id,
        caster: Id,
        lasts: Option<Tick>,
    ) -> Result<()> {
        if edit.op == Op::Carve {
            return Err("a conjuration fills".into());
        }
        if lasts == Some(0) {
            return Err("a conjuration lasting no time".into());
        }
        let by = EditBy::Effect { effect, caster };
        self.hand(site, by)?;
        let w = self.work(site, &edit, by, MatterTo::Carver, false, content)?;
        let air =
            isometer_space::Atlas::materials(&View::over(&self.genesis, &self.state.sites)?)?.air;
        let kept = written(&w, air);
        self.keep(w, by)?;
        let Some(lasts) = lasts else { return Ok(()) };
        let expires = self
            .state
            .tick
            .checked_add(lasts)
            .ok_or("clock exhausted")?;
        for (site, content, at) in kept {
            self.state.conjured.push(Conjured {
                site,
                effect,
                caster,
                content,
                at,
                expires,
                opened: false,
            });
        }
        Ok(())
    }

    pub(crate) fn expire_conjured(&mut self) -> Result<()> {
        let now = self.state.tick;
        while let Some(i) = self.state.conjured.iter().position(|c| c.expires <= now) {
            if let Some(j) = self.journal.as_mut() {
                j.space(&self.state);
            }
            let was = self.state.conjured.clone();
            let c = self.state.conjured.remove(i);
            if let Err(why) = self.expire(&c) {
                self.state.conjured = was;
                return Err(why);
            }
        }
        Ok(())
    }

    fn expire(&mut self, c: &Conjured) -> Result<()> {
        let view = View::over(&self.genesis, &self.state.sites)?;
        let air = isometer_space::Atlas::materials(&view)?.air;
        let baseline = store::Baseline::of(&view, c.site)?;
        let empty = store::empty(0);
        let held = self.state.stores.get(&c.site).unwrap_or(&empty);
        let resting: std::collections::BTreeSet<[i64; 3]> = self
            .site_hunks(c.site)?
            .0
            .iter()
            .flat_map(|(h, content)| h.footprint(content).unwrap_or_default())
            .map(|(cell, _)| cell)
            .collect();
        let still = HunkContent::from_fn(c.content.size, |v| {
            let m = c.content.get(v);
            let at = [0, 1, 2].map(|k| c.at[k] + i64::from(v[k]));
            let now = store::material(held, &baseline, at);
            let keeps = match c.opened {
                true => now == air && !resting.contains(&at),
                false => now == m,
            };
            match m != AIR && m != air && keeps {
                true => m,
                false => AIR,
            }
        });
        if still.solid().next().is_none() {
            return Ok(());
        }
        let edit = Edit {
            op: if c.opened { Op::Stamp } else { Op::Carve },
            shape: Shape::Content {
                content: still.volume_ref(),
                at: c.at,
                rotation: identity(),
                flipped: false,
            },
        };
        let by = EditBy::Effect {
            effect: c.effect,
            caster: c.caster,
        };
        let w = self.work(c.site, &edit, by, MatterTo::Source, false, Some(still))?;
        self.keep(w, by)
    }

    pub(crate) fn advance_expiring(&mut self, end: Tick) -> Result<Work> {
        let mut work = Work::default();
        loop {
            let next = self
                .state
                .conjured
                .iter()
                .map(|c| c.expires)
                .filter(|t| *t > self.state.tick)
                .min();
            let stop = next.filter(|t| *t < end).unwrap_or(end);
            let done = self.advance_to(stop)?;
            self.cells_through(stop)?;
            work.evaluations += done.evaluations;
            work.represented += done.represented;
            work.accepted += done.accepted;
            work.blocked += done.blocked;
            work.arrivals += done.arrivals;
            self.expire_conjured()?;
            self.expire_emitters();
            self.unlay_parts()?;
            if stop == end {
                return Ok(work);
            }
        }
    }
}
