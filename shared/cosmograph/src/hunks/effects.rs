// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! World effects (destructible volumes brief §11.2): what edition
//! procedures emit beside their sheet deltas, admitted through the edit
//! path GM tools use, so a spell, an act and a brush land as one kind of
//! event with its source. A strike's sections are read by the edition
//! ([`Simulation::strike`]); a pour and a drain are the cell grain's.

use super::sections::{content_of, identity};
use crate::{Result, schema::*, simulation::Simulation, terrain::View};
use isometer_core::hunk::{HunkContent, HunkId, MOTION_SCALE, Rest};
use isometer_space::hunks::{MatterTo, is_rubble, voxels_inside};
use isometer_space::{Atlas, Edit, Op, Shape, store};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Which cells of its shape a fill takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FillMode {
    /// Air only: whatever stands in the shape stays.
    #[default]
    AirOnly,
    /// Air, and the cells of loose hunks (rubble and moving ones), which
    /// are lifted clear of the fill and set moving.
    DisplaceLoose,
    /// Air and fluid.
    ReplaceSoft,
}

/// An effect on the world an edition procedure emits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldEffect {
    /// An edit with where its matter goes. `limit` carves no more than that
    /// many cells, the topmost first; `expires` is an effect's fill's end.
    Edit {
        edit: Edit,
        #[serde(default)]
        matter: MatterTo,
        #[serde(default)]
        mode: FillMode,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expires: Option<Tick>,
    },
    /// Moves matter: a carve of `from`'s ground whose cells become the fill
    /// of `to`'s air, in order, as far as both reach. Nothing is conjured.
    Shift { from: Shape, to: Shape },
    /// A field emitter over `shape` for the effect's duration.
    Emit {
        channel: Key,
        shape: Shape,
        rate: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expires: Option<Tick>,
    },
    /// Fluid poured at a cell: an emitter of one tick.
    Pour {
        material: Key,
        at: [i64; 3],
        units: u64,
    },
    /// Fluid taken from a shape, up to `units`.
    Drain {
        material: Key,
        shape: Shape,
        units: u64,
    },
    /// Damage to the sections in a shape, rolled; the edition reads it into
    /// section hits.
    Strike {
        shape: Shape,
        damage: u64,
        kind: Key,
    },
    /// A change of velocity for every hunk in a shape, in 1/`MOTION_SCALE`
    /// cells a second.
    Push { shape: Shape, impulse: [i64; 3] },
}

/// A field emitter an effect keeps in a site.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Emitter {
    pub site: Id,
    pub channel: Key,
    pub shape: Shape,
    pub rate: i64,
    pub by: EditBy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<Tick>,
}

/// A push waiting for a host's step: the hunk and its change of velocity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pushed {
    pub site: Id,
    pub hunk: HunkId,
    pub impulse: [i64; 3],
}

impl Simulation {
    /// Admits `effect` in `site` by `by`.
    pub fn world_effect(&mut self, site: Id, effect: &WorldEffect, by: EditBy) -> Result<()> {
        if !self.state.sites.contains_key(&site) {
            return Err("unknown site".into());
        }
        match effect {
            WorldEffect::Edit {
                edit,
                matter,
                mode,
                limit,
                expires,
            } => self.effect_edit(site, edit, *matter, *mode, *limit, *expires, by),
            WorldEffect::Shift { from, to } => self.shift(site, from, to, by),
            WorldEffect::Emit {
                channel,
                shape,
                rate,
                expires,
            } => {
                if expires.is_some_and(|t| t <= self.state.tick) {
                    return Err("an emitter already expired".into());
                }
                self.hand(site, by)?;
                self.cells_waking();
                if let Some(j) = self.journal.as_mut() {
                    j.space(&self.state);
                }
                self.state.emitters.push(Emitter {
                    site,
                    channel: channel.clone(),
                    shape: shape.clone(),
                    rate: *rate,
                    by,
                    expires: *expires,
                });
                Ok(())
            },
            WorldEffect::Pour {
                material,
                at,
                units,
            } => self.pour(site, material, *at, *units, by),
            WorldEffect::Drain {
                material,
                shape,
                units,
            } => self.drain(site, material, shape, *units, by),
            WorldEffect::Strike { .. } => {
                Err("a strike is read into section hits by the edition".into())
            },
            WorldEffect::Push { shape, impulse } => self.push(site, shape, *impulse, by),
        }
    }

    /// The emitters standing in `site`.
    pub fn emitters(&self, site: Id) -> impl Iterator<Item = &Emitter> {
        self.state.emitters.iter().filter(move |e| e.site == site)
    }

    /// The pushes waiting in `site` for a host's step.
    pub fn pushes(&self, site: Id) -> impl Iterator<Item = &Pushed> {
        self.state.pushes.iter().filter(move |p| p.site == site)
    }

    /// Drops emitters due by now.
    pub(crate) fn expire_emitters(&mut self) {
        let now = self.state.tick;
        if self
            .state
            .emitters
            .iter()
            .any(|e| e.expires.is_some_and(|t| t <= now))
        {
            if let Some(j) = self.journal.as_mut() {
                j.space(&self.state);
            }
            self.state
                .emitters
                .retain(|e| !e.expires.is_some_and(|t| t <= now));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn effect_edit(
        &mut self,
        site: Id,
        edit: &Edit,
        matter: MatterTo,
        mode: FillMode,
        limit: Option<u64>,
        expires: Option<Tick>,
        by: EditBy,
    ) -> Result<()> {
        self.admit(site, edit)?;
        if edit.op == Op::Carve {
            if let Some(t) = expires {
                return self.open(site, &edit.shape, t, by);
            }
            let Some(limit) = limit else {
                return self.edit_as(site, edit.clone(), by, matter);
            };
            let mut cells: Vec<([i64; 3], u8)> =
                self.solid_in(site, &edit.shape)?.into_iter().collect();
            cells.sort_by_key(|(c, _)| (std::cmp::Reverse(c[1]), c[0], c[2]));
            cells.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
            if cells.is_empty() {
                return Ok(());
            }
            let cells: BTreeMap<[i64; 3], u8> = cells.into_iter().collect();
            let (content, at) = content_of(&cells);
            let cut = by_content(Op::Carve, &content, at);
            self.hand(site, by)?;
            let w = self.work(site, &cut, by, matter, false, Some(content))?;
            return self.keep(w, by);
        }
        if limit.is_some() || matter != MatterTo::Carver {
            return Err("a fill names no limit and no matter's end".into());
        }
        let lasts = match (expires, by) {
            (None, _) => None,
            (Some(t), EditBy::Effect { .. }) => Some(
                t.checked_sub(self.state.tick)
                    .filter(|n| *n > 0)
                    .ok_or("an effect's fill already expired")?,
            ),
            (Some(_), _) => return Err("only an effect's fill expires".into()),
        };
        let cells = self.fill_cells(site, edit, mode)?;
        if cells.is_empty() {
            return Ok(());
        }
        if mode == FillMode::DisplaceLoose {
            self.displace(site, &cells)?;
        }
        let (content, at) = content_of(&cells);
        let fill = by_content(Op::Stamp, &content, at);
        match by {
            EditBy::Effect { effect, caster } => {
                self.conjure_held(site, fill, Some(content), effect, caster, lasts)
            },
            _ => {
                self.hand(site, by)?;
                let w = self.work(site, &fill, by, MatterTo::Carver, false, Some(content))?;
                self.keep(w, by)
            },
        }
    }

    /// Holds `shape`'s ground open until `expires`: its cells carved to the
    /// effect's source, and filled back from it at expiry where still open.
    fn open(&mut self, site: Id, shape: &Shape, expires: Tick, by: EditBy) -> Result<()> {
        let EditBy::Effect { effect, caster } = by else {
            return Err("only an effect's opening expires".into());
        };
        if expires <= self.state.tick {
            return Err("an opening already expired".into());
        }
        let view = View::over(&self.genesis, &self.state.sites)?;
        let m = view.materials()?;
        let baseline = store::Baseline::of(&view, site)?;
        let empty = store::empty(0);
        let stored = self.state.stores.get(&site).unwrap_or(&empty);
        let [lo, hi] = shape.extent(&view)?;
        let ground: BTreeMap<[i64; 3], u8> = cells(lo, hi)
            .filter(|c| shape.holds(None, *c))
            .map(|c| (c, store::material(stored, &baseline, c)))
            .filter(|(_, mat)| *mat != m.air && *mat != m.water)
            .collect();
        if ground.is_empty() {
            return Ok(());
        }
        let (content, at) = content_of(&ground);
        self.hand(site, by)?;
        let w = self.work(
            site,
            &by_content(Op::Carve, &content, at),
            by,
            MatterTo::Source,
            false,
            Some(content.clone()),
        )?;
        self.keep(w, by)?;
        self.state.conjured.push(super::Conjured {
            site,
            effect,
            caster,
            content,
            at,
            expires,
            opened: true,
        });
        Ok(())
    }

    /// The solid cells in `shape`: the ground's and resting hunks'.
    fn solid_in(&self, site: Id, shape: &Shape) -> Result<BTreeMap<[i64; 3], u8>> {
        let view = View::over(&self.genesis, &self.state.sites)?;
        let m = view.materials()?;
        let baseline = store::Baseline::of(&view, site)?;
        let empty = store::empty(0);
        let stored = self.state.stores.get(&site).unwrap_or(&empty);
        let mut out = BTreeMap::new();
        let [lo, hi] = shape.extent(&view)?;
        for c in cells(lo, hi) {
            let mat = store::material(stored, &baseline, c);
            if mat != m.air && mat != m.water && shape.holds(None, c) {
                out.insert(c, mat);
            }
        }
        for (hunk, content) in self.site_hunks(site)?.0 {
            for (c, mat) in hunk.footprint(&content).unwrap_or_default() {
                if shape.holds(None, c) {
                    out.insert(c, mat);
                }
            }
        }
        Ok(out)
    }

    /// The cells a fill of `edit` takes under `mode`, each with its
    /// material: the fill's, or the stamped content's.
    fn fill_cells(&self, site: Id, edit: &Edit, mode: FillMode) -> Result<BTreeMap<[i64; 3], u8>> {
        let view = self.atlas()?;
        let m = view.materials()?;
        let baseline = store::Baseline::of(&view, site)?;
        let empty = store::empty(0);
        let stored = self.state.stores.get(&site).unwrap_or(&empty);
        let mut taken: BTreeMap<[i64; 3], bool> = BTreeMap::new();
        for (hunk, content) in self.site_hunks(site)?.0 {
            let loose = hunk.rest == Rest::Moving || is_rubble(&content, &self.genesis.world.hunks);
            for (c, _) in hunk.footprint(&content).unwrap_or_default() {
                taken.insert(c, loose);
            }
        }
        let cells = store::cells_holding(&view, site, edit, None)?;
        let mut out = BTreeMap::new();
        for (c, mat) in cells.get(&site).into_iter().flatten() {
            let ground = store::material(stored, &baseline, *c);
            let open = match mode {
                FillMode::AirOnly => ground == m.air,
                FillMode::DisplaceLoose => ground == m.air,
                FillMode::ReplaceSoft => ground == m.air || ground == m.water,
            };
            let free = match taken.get(c) {
                None => true,
                Some(loose) => mode == FillMode::DisplaceLoose && *loose,
            };
            if open && free && *mat != m.air {
                out.insert(*c, *mat);
            }
        }
        Ok(out)
    }

    /// Lifts each loose hunk meeting `cells` clear of their top and sets
    /// it moving, so it settles on what the fill leaves.
    fn displace(&mut self, site: Id, cells: &BTreeMap<[i64; 3], u8>) -> Result<()> {
        let top = cells.keys().map(|c| c[1]).max().unwrap_or(0);
        let a = View::over(&self.genesis, &self.state.sites)?;
        let mut table = self.state.hunks.get(&site).cloned().unwrap_or_default();
        let mut moved = false;
        for (hunk, content) in self.site_hunks(site)?.0 {
            let loose = hunk.rest == Rest::Moving || is_rubble(&content, &self.genesis.world.hunks);
            let Some(footprint) = hunk.footprint(&content) else {
                continue;
            };
            if !loose || !footprint.iter().any(|(c, _)| cells.contains_key(c)) {
                continue;
            }
            let low = footprint.iter().map(|(c, _)| c[1]).min().unwrap_or(top);
            let mut lifted = hunk.clone();
            lifted.placement.at[1] += (top + 1 - low) * MOTION_SCALE;
            lifted.rest = Rest::Moving;
            lifted.revision += 1;
            table.put(&a, site, lifted, content.clone())?;
            moved = true;
        }
        if moved {
            if let Some(j) = self.journal.as_mut() {
                j.space(&self.state);
            }
            self.state.hunks.insert(site, table);
        }
        Ok(())
    }

    /// Moves `from`'s ground into `to`'s air, cell for cell, the topmost
    /// of `from` and the lowest of `to` first, as far as both reach.
    fn shift(&mut self, site: Id, from: &Shape, to: &Shape, by: EditBy) -> Result<()> {
        let view = View::over(&self.genesis, &self.state.sites)?;
        let m = view.materials()?;
        let baseline = store::Baseline::of(&view, site)?;
        let empty = store::empty(0);
        let stored = self.state.stores.get(&site).unwrap_or(&empty);
        let [lo, hi] = from.extent(&view)?;
        let mut source: Vec<([i64; 3], u8)> = cells(lo, hi)
            .filter(|c| from.holds(None, *c))
            .map(|c| (c, store::material(stored, &baseline, c)))
            .filter(|(_, mat)| *mat != m.air && *mat != m.water)
            .collect();
        source.sort_by_key(|(c, _)| (std::cmp::Reverse(c[1]), c[0], c[2]));
        let taken: std::collections::BTreeSet<[i64; 3]> = self
            .site_hunks(site)?
            .0
            .iter()
            .flat_map(|(h, c)| h.footprint(c).unwrap_or_default())
            .map(|(c, _)| c)
            .collect();
        let [lo, hi] = to.extent(&view)?;
        let mut target: Vec<[i64; 3]> = cells(lo, hi)
            .filter(|c| to.holds(None, *c) && !from.holds(None, *c) && !taken.contains(c))
            .filter(|c| store::material(stored, &baseline, *c) == m.air)
            .collect();
        target.sort_by_key(|c| (c[1], c[0], c[2]));
        let n = source.len().min(target.len());
        if n == 0 {
            return Ok(());
        }
        let cut: BTreeMap<[i64; 3], u8> = source[..n].iter().copied().collect();
        let put: BTreeMap<[i64; 3], u8> = target[..n]
            .iter()
            .zip(&source[..n])
            .map(|(c, (_, mat))| (*c, *mat))
            .collect();
        self.hand(site, by)?;
        let (saved, conserved) = (self.state.clone(), self.conserved);
        let done = (|| {
            let (content, at) = content_of(&cut);
            let w = self.work(
                site,
                &by_content(Op::Carve, &content, at),
                by,
                MatterTo::Source,
                false,
                Some(content),
            )?;
            self.keep(w, by)?;
            let (content, at) = content_of(&put);
            let w = self.work(
                site,
                &by_content(Op::Stamp, &content, at),
                by,
                MatterTo::Source,
                false,
                Some(content),
            )?;
            self.keep(w, by)
        })();
        if done.is_err() {
            self.state = saved;
            self.conserved = conserved;
        }
        done
    }

    /// Sets every hunk with a voxel in `shape` moving, its push waiting for
    /// a host's step.
    fn push(&mut self, site: Id, shape: &Shape, impulse: [i64; 3], by: EditBy) -> Result<()> {
        self.hand(site, by)?;
        let a = View::over(&self.genesis, &self.state.sites)?;
        let probe = Edit {
            op: Op::Carve,
            shape: shape.clone(),
        };
        let mut table = self.state.hunks.get(&site).cloned().unwrap_or_default();
        let mut pushed = Vec::new();
        for (hunk, content) in self.site_hunks(site)?.0 {
            if matches!(hunk.rest, Rest::Held { .. })
                || voxels_inside(&hunk, &content, &probe, None).is_empty()
            {
                continue;
            }
            if hunk.rest != Rest::Moving {
                let mut moving = hunk.clone();
                moving.rest = Rest::Moving;
                moving.revision += 1;
                table.put(&a, site, moving, content.clone())?;
            }
            pushed.push(Pushed {
                site,
                hunk: hunk.id,
                impulse,
            });
        }
        if pushed.is_empty() {
            return Ok(());
        }
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        self.state.hunks.insert(site, table);
        self.state.pushes.extend(pushed);
        Ok(())
    }
}

/// An edit by `content` unturned at `at`.
pub(super) fn by_content(op: Op, content: &HunkContent, at: [i64; 3]) -> Edit {
    Edit {
        op,
        shape: Shape::Content {
            content: content.volume_ref(),
            at,
            rotation: identity(),
            flipped: false,
        },
    }
}

/// The cells from `lo` up to `hi`.
fn cells(lo: [i64; 3], hi: [i64; 3]) -> impl Iterator<Item = [i64; 3]> {
    (lo[0]..hi[0])
        .flat_map(move |x| (lo[1]..hi[1]).flat_map(move |y| (lo[2]..hi[2]).map(move |z| [x, y, z])))
}
