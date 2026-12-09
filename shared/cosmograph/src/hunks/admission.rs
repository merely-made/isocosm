// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Admission (destructible volumes brief §5, §9): at a tick boundary, or
//! when an act resolves in held turns, the host hands back each moved hunk
//! quantized. The sim checks it against its own state: the hunk's revision,
//! the speed bound, and at rest the snap with clearance and support. An
//! accepted placement is a fact; a refused one leaves the hunk at its last
//! admitted placement and the refusal is recorded, and a refused snap
//! settles from there in integers. A hunk still moving is admitted as
//! `Moving` and stays out of the view. Out of view nothing steps: a site's
//! moving hunks take the integer settle, in id order.

use super::work::Worked;
use crate::{Result, rules::MINUTE_MICROSECONDS, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::{CubeRotation, HunkId, Orientation, Placement, Rest};
use isometer_space::hunks::{self, HunkTable};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// One hunk's end of a physics step, quantized: the revision it moved
/// from, where it is, and whether conatus has it asleep.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moved {
    pub id: HunkId,
    pub revision: u64,
    pub placement: Placement,
    pub asleep: bool,
}

/// What admission made of one hunk: the rest it was admitted at, and the
/// refusal, if any, recorded beside it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Admitted {
    pub id: HunkId,
    pub rest: Option<Rest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
}

impl Simulation {
    /// The speed bound in whole cells: free fall over one tick, plus two
    /// cells of margin (brief §16).
    pub fn speed_bound(&self) -> u64 {
        let t = u128::from(
            self.genesis
                .rules
                .tick_microseconds
                .unwrap_or(MINUTE_MICROSECONDS),
        );
        let unit = u128::from(self.genesis.world.base_unit_micrometres.max(1));
        // g t² / 2 in micrometres, with g = 9.80665 m/s² and t in µs.
        let fall = 9_806_650u128.saturating_mul(t).saturating_mul(t) / 2_000_000_000_000;
        u64::try_from(fall / unit + 2).unwrap_or(u64::MAX)
    }

    /// Admits a step's moved hunks of `site`, in id order.
    pub fn admit_hunks(&mut self, site: Id, moved: &[Moved]) -> Result<Vec<Admitted>> {
        let mut seen = BTreeSet::new();
        if !moved.iter().all(|m| seen.insert(m.id)) {
            return Err("a hunk handed back twice".into());
        }
        let a = View::over(&self.genesis, &self.state.sites)?;
        let mut tables = self.state.hunks.clone();
        let mut ordered: Vec<&Moved> = moved.iter().collect();
        ordered.sort_by_key(|m| m.id);
        let mut out = Vec::new();
        for m in ordered {
            out.push(match self.admit_one(&a, &mut tables, site, m) {
                Ok(done) => done,
                Err(why) => Admitted {
                    id: m.id,
                    rest: None,
                    refused: Some(why),
                },
            });
        }
        self.keep_admitted(tables, site)?;
        Ok(out)
    }

    fn admit_one(
        &self,
        a: &View<'_>,
        tables: &mut BTreeMap<Id, HunkTable>,
        site: Id,
        m: &Moved,
    ) -> Result<Admitted> {
        let settings = &self.genesis.world.hunks;
        let table = tables.get(&site).ok_or("a site with no hunks")?;
        let hunk = table.get(a, site, m.id)?.ok_or("no such hunk")?;
        let content = table
            .content(a, hunk.content)
            .ok_or("a hunk with no content")?
            .clone();
        if hunk.revision != m.revision {
            return Err("a stale revision".into());
        }
        if matches!(hunk.rest, Rest::Held { .. }) {
            return Err("a held hunk moves with its holder".into());
        }
        let bound = self.speed_bound();
        if !hunks::within(&hunk.placement, &m.placement, bound) {
            return Err("past the speed bound".into());
        }
        let mut next = hunk.clone();
        next.placement = m.placement;
        next.revision += 1;
        if settings.cube_only {
            next.placement.orientation =
                Orientation::Cube(CubeRotation::nearest(m.placement.orientation.quat()));
        }
        let mut refused = None;
        if m.asleep {
            let snapped = hunks::snap(
                a,
                site,
                &self.state.stores,
                tables,
                &next,
                &content,
                settings,
                true,
            )?
            .filter(|h| hunks::within(&hunk.placement, &h.placement, bound));
            next = match snapped {
                Some(h) => h,
                None => {
                    refused = Some("no clear, supported place inside the snap radius".to_string());
                    let mut h = hunks::settle(
                        a,
                        site,
                        &self.state.stores,
                        tables,
                        &hunk,
                        &content,
                        settings,
                    )?
                    .ok_or("no clear, supported place inside the snap radius, nor a settle")?;
                    h.revision = hunk.revision + 1;
                    h
                },
            };
        } else {
            next.rest = Rest::Moving;
        }
        let rest = next.rest;
        tables
            .get_mut(&site)
            .expect("read above")
            .put(a, site, next, content)?;
        Ok(Admitted {
            id: m.id,
            rest: Some(rest),
            refused,
        })
    }

    /// Takes the integer settle for every moving hunk of `site`, in id
    /// order: what a site leaving view does (brief §9).
    pub fn settle_hunks(&mut self, site: Id) -> Result<Vec<Admitted>> {
        let a = View::over(&self.genesis, &self.state.sites)?;
        let settings = &self.genesis.world.hunks;
        let mut tables = self.state.hunks.clone();
        let Some(table) = tables.get(&site) else {
            return Ok(Vec::new());
        };
        let moving: Vec<HunkId> = table
            .all(&a, site)?
            .into_values()
            .filter(|h| h.rest == Rest::Moving)
            .map(|h| h.id)
            .collect();
        let mut out = Vec::new();
        for id in moving {
            let table = tables.get(&site).expect("read above");
            let hunk = table
                .get(&a, site, id)?
                .ok_or("a hunk its site does not hold")?;
            let content = table
                .content(&a, hunk.content)
                .ok_or("a hunk with no content")?
                .clone();
            match hunks::settle(
                &a,
                site,
                &self.state.stores,
                &tables,
                &hunk,
                &content,
                settings,
            )? {
                Some(mut h) => {
                    h.revision = hunk.revision + 1;
                    let rest = h.rest;
                    tables
                        .get_mut(&site)
                        .expect("read above")
                        .put(&a, site, h, content)?;
                    out.push(Admitted {
                        id,
                        rest: Some(rest),
                        refused: None,
                    });
                },
                None => out.push(Admitted {
                    id,
                    rest: None,
                    refused: Some("no clear place to settle".into()),
                }),
            }
        }
        self.keep_admitted(tables, site)?;
        Ok(out)
    }

    /// Keeps admitted tables, then holds `site` to its rubble cap, since
    /// rubble that came to rest may now weld.
    fn keep_admitted(&mut self, tables: BTreeMap<Id, HunkTable>, site: Id) -> Result<()> {
        let a = View::over(&self.genesis, &self.state.sites)?;
        let mut w = Worked::empty(self);
        w.tables = tables;
        self.rubble(&mut w, &a, site)?;
        self.keep(w, EditBy::Dev)?;
        // A host's step applied the site's waiting pushes, or the integer
        // settle passed them by.
        self.state.pushes.retain(|p| p.site != site);
        Ok(())
    }
}
