// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Burning (brief §11.5): what the heat pass left burning spends its
//! density, less its ash's, at its rate as its smoke, put into the first
//! open cell beside it with room (up, the four sideways in the tick's
//! order, down). With no such cell it is smothered and goes out. Ground
//! burning gives its smoke from the ground into the total; a resting
//! hunk's cell spends its hunk's books in its account. A cell that has
//! spent its share burns out: carved, or stamped with its ash, with
//! `MatterTo::Products`, under the act its region was lit by. A cell that
//! catches takes the act of the first burning cell beside it, else of the
//! first heat emitter over it, else the dev source's.

use super::meet::around;
use super::window::Laid;
use super::{Burning, Physics};
use crate::{Result, meaning::debit, schema::*, simulation::Simulation};
use isometer_core::hunk::HunkId;
use isometer_space::cells::{BRICK, OPEN};
use isometer_space::{Atlas, Op};
use std::collections::BTreeMap;

/// A burnt-out cell: where, by whom, what it was and what it leaves.
pub(super) struct Burnt {
    pub cell: [i64; 3],
    pub by: EditBy,
    pub material: u8,
    pub ash: Option<u8>,
    pub hunk: Option<HunkId>,
}

impl Simulation {
    /// Spends what burns at tick `t`. Returns the cells burning after it,
    /// and those that burnt out.
    pub(super) fn burn(
        &mut self,
        p: &Physics,
        site: Id,
        laid: &mut Laid,
        caught: &[usize],
        t: Tick,
    ) -> Result<(BTreeMap<usize, Burning>, Vec<Burnt>)> {
        let held = self.state.cells.sites.get(&site);
        let mut was: BTreeMap<usize, Burning> = BTreeMap::new();
        for (k, b) in laid.w.bricks.iter().enumerate() {
            if let Some(brick) = held.and_then(|s| s.bricks.get(b)) {
                was.extend(
                    brick
                        .burning
                        .iter()
                        .map(|(i, x)| (k * BRICK + usize::from(*i), *x)),
                );
            }
        }
        let mut lit = BTreeMap::new();
        for c in caught {
            let by = self.lighter(p, site, laid, &was, *c, t)?;
            lit.insert(*c, Burning { by, spent: 0 });
        }
        let mut burning = BTreeMap::new();
        let mut burnt = Vec::new();
        let dirs = around(t);
        let up = [dirs[5], dirs[1], dirs[2], dirs[3], dirs[4], dirs[0]];
        for c in 0..laid.w.burning.len() {
            if laid.w.burning[c] == 0 {
                continue;
            }
            let Some(mut b) = was.get(&c).or_else(|| lit.get(&c)).copied() else {
                continue;
            };
            let m = laid.w.material[c];
            let Some(burns) = p.burns.get(usize::from(m)).copied().flatten() else {
                continue;
            };
            let hunk = laid.hunk.get(&c).copied();
            let mut r = burns.rate.min(burns.share.saturating_sub(b.spent));
            if let Some(id) = hunk {
                let account = p.account(m).ok_or("a burning material with no account")?;
                let books = crate::hunks::held(&self.state, site, id);
                r = r.min(books.get(account).copied().unwrap_or(0));
            }
            if r > 0 {
                let smoke = burns.smoke.ok_or("a burn with no smoke to spend")?;
                let room = |n: usize| {
                    let w = &laid.w;
                    let free = w.ground[n] == OPEN && (w.amount[n] == 0 || w.fluid[n] == smoke);
                    if free {
                        p.full(smoke).saturating_sub(w.amount[n])
                    } else {
                        0
                    }
                };
                let Some(n) = up
                    .iter()
                    .filter_map(|d| laid.step(c, *d))
                    .find(|n| room(*n) > 0)
                else {
                    laid.w.burning[c] = 0;
                    continue;
                };
                let put = r.min(u64::from(room(n)));
                laid.w.amount[n] += u32::try_from(put).expect("within a cell's room");
                laid.w.fluid[n] = smoke;
                b.spent += put;
                self.site_fluid(p, site, smoke, i128::from(put), hunk.is_none())?;
                if let Some(id) = hunk {
                    self.spend_books(p, site, id, m, put)?;
                }
            }
            if b.spent >= burns.share {
                laid.w.burning[c] = 0;
                burnt.push(Burnt {
                    cell: laid.cell(c),
                    by: b.by,
                    material: m,
                    ash: burns.ash,
                    hunk,
                });
            } else {
                burning.insert(c, b);
            }
        }
        Ok((burning, burnt))
    }

    /// The act a cell catching at `t` takes.
    fn lighter(
        &self,
        p: &Physics,
        site: Id,
        laid: &Laid,
        was: &BTreeMap<usize, Burning>,
        c: usize,
        t: Tick,
    ) -> Result<EditBy> {
        if let Some(b) = around(t)
            .iter()
            .filter_map(|d| laid.step(c, *d))
            .find_map(|n| was.get(&n))
        {
            return Ok(b.by);
        }
        let view = self.atlas()?;
        let cell = laid.cell(c);
        let by = self.state.emitters.iter().find(|e| {
            e.site == site
                && p.heat.as_ref() == Some(&e.channel)
                && e.rate > 0
                && e.expires.is_none_or(|x| x >= t)
                && e.shape.holds(
                    match &e.shape {
                        isometer_space::Shape::Content { content, .. } => view.content(*content),
                        _ => None,
                    },
                    cell,
                )
        });
        Ok(by.map_or(EditBy::Dev, |e| e.by))
    }

    /// Spends `n` of a burning hunk's books in material `m`'s account.
    fn spend_books(&mut self, p: &Physics, site: Id, id: HunkId, m: u8, n: u64) -> Result<()> {
        let account = p
            .account(m)
            .ok_or("a burning material with no account")?
            .clone();
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        if let Some(link) = self
            .state
            .parts
            .get(&site)
            .and_then(|l| l.get(&id))
            .copied()
        {
            let e = self.state.population.lift(link.0)?;
            let part = e
                .part_mut(&link.1)
                .ok_or("a severed part its fragment lacks")?;
            return debit(&mut part.matter, &account, n);
        }
        let books = self
            .state
            .books
            .get_mut(&site)
            .and_then(|b| b.get_mut(&id))
            .ok_or("a burning hunk with no books")?;
        debit(books, &account, n)?;
        books.retain(|_, v| *v > 0);
        Ok(())
    }

    /// Burns out `burnt`, by each act: the cells with no ash carved, those
    /// with ash stamped with it, a hunk's cell carved from it first.
    pub(super) fn burn_out(&mut self, site: Id, burnt: Vec<Burnt>) -> Result<()> {
        let mut by: BTreeMap<EditBy, (BTreeMap<[i64; 3], u8>, BTreeMap<[i64; 3], u8>)> =
            BTreeMap::new();
        for b in burnt {
            let (carve, stamp) = by.entry(b.by).or_default();
            if b.hunk.is_some() || b.ash.is_none() {
                carve.insert(b.cell, b.material);
            }
            if let Some(ash) = b.ash {
                stamp.insert(b.cell, ash);
            }
        }
        for (by, (carve, stamp)) in by {
            if !carve.is_empty() {
                self.products(site, carve, Op::Carve, by)?;
            }
            if !stamp.is_empty() {
                self.products(site, stamp, Op::Stamp, by)?;
            }
        }
        Ok(())
    }

    /// Stamps what conversions made, under the dev source: no hand moves
    /// it, and the fluid it took already left the total.
    pub(super) fn stamp(&mut self, site: Id, stamps: BTreeMap<[i64; 3], u8>) -> Result<()> {
        if stamps.is_empty() {
            return Ok(());
        }
        self.products(site, stamps, Op::Stamp, EditBy::Dev)
    }
}
