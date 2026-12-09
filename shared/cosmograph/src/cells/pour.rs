// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Fluid in and out of the cells by hand (brief §11.2, §11.5), and what an
//! edit does to them. A pour fills open cells from where it lands, a cell
//! to full at a time, nearest first (up, down, then the four sideways),
//! the actor paying from its ledger, any other hand (an effect conjures
//! it) bringing it from outside the total. A drain takes a fluid's amounts in a shape, topmost
//! first, to the actor's ledger or out of the total; held water gives a
//! drain nothing. An edit that opens a cell beside held water, stored
//! fluid or a fluid cell opens its brick; one that fills a fluid cell
//! buries its amount.

use super::window::{FACES, Ground, ground};
use super::{CellBrick, Physics};
use crate::{Result, schema::*, simulation::Simulation};
use isometer_space::cells::{BRICK, brick_of};
use isometer_space::{Atlas, Shape, store};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Up, down, then the four sideways.
const POUR: [usize; 6] = [3, 2, 0, 1, 4, 5];

fn moved(c: [i64; 3], d: usize) -> [i64; 3] {
    [0, 1, 2].map(|k| c[k] + FACES[d][k])
}

impl Simulation {
    fn physics(&self) -> Result<Physics> {
        Physics::of(&self.genesis)?.ok_or_else(|| "this world runs no fluid or fire".into())
    }

    /// Whether a site cell is open to fluid `f`: open ground no resting
    /// hunk holds, empty or of `f`.
    fn open_to(&self, p: &Physics, site: Id, cell: [i64; 3], f: u8) -> Result<bool> {
        let view = self.atlas()?;
        let side = view.footprint().side as i64;
        if cell[0] < 0 || cell[2] < 0 || cell[0] >= side || cell[2] >= side {
            return Ok(false);
        }
        let baseline = store::Baseline::of(&view, site)?;
        let empty = store::empty(0);
        let stored = self.state.stores.get(&site).unwrap_or(&empty);
        if !matches!(ground(p, stored, &baseline, cell), Ground::Open) {
            return Ok(false);
        }
        let resting =
            isometer_space::hunks::resting_cells(&view, site, &self.state.hunks, None, |c| {
                c == cell
            })?;
        let here = self
            .state
            .cells
            .sites
            .get(&site)
            .and_then(|s| s.fluid_at(cell));
        Ok(resting.is_empty() && here.is_none_or(|(g, _)| g == f))
    }

    /// Pours `units` of `material` at `at` in `site` by `by`.
    pub(crate) fn pour(
        &mut self,
        site: Id,
        material: &str,
        at: [i64; 3],
        units: u64,
        by: EditBy,
    ) -> Result<()> {
        let p = self.physics()?;
        let f = super::rules_id(&self.genesis, material)?;
        let full = u64::from(p.full(f));
        if full == 0 || units == 0 {
            return Err("a pour of no fluid".into());
        }
        self.hand(site, by)?;
        let mut left = units;
        let mut fills: Vec<([i64; 3], u32)> = Vec::new();
        let mut seen = BTreeSet::from([at]);
        let mut queue = VecDeque::from([at]);
        while let Some(c) = queue.pop_front() {
            if left == 0 {
                break;
            }
            if !self.open_to(&p, site, c, f)? {
                continue;
            }
            let has = self
                .state
                .cells
                .sites
                .get(&site)
                .and_then(|s| s.fluid_at(c))
                .map_or(0, |(_, a)| u64::from(a));
            let put = left.min(full - has);
            if put > 0 {
                fills.push((c, u32::try_from(put).expect("within a cell")));
                left -= put;
            }
            for d in POUR {
                let n = moved(c, d);
                if seen.len() < 1 << 16 && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        if left > 0 {
            return Err("no room for the pour".into());
        }
        let account = p.account(f).ok_or("a fluid with no account")?.clone();
        let pays = matches!(by, EditBy::Actor(_));
        let ledger = match pays {
            true => self.hand_ledger(by, Ledger::new(), Ledger::from([(account, units)]))?,
            false => None,
        };
        self.cells_waking();
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        if let Some((body, ledger)) = ledger {
            self.state.population.lift(body)?.accounts = ledger;
        }
        self.site_fluid(&p, site, f, i128::from(units), !pays)?;
        let s = self.state.cells.sites.entry(site).or_default();
        for (c, put) in fills {
            let (b, i) = brick_of(c);
            let brick = s.bricks.entry(b).or_insert_with(CellBrick::default);
            brick.fluid[i] = f;
            brick.amount[i] += put;
            brick.still = 0;
        }
        s.revision += 1;
        self.held_g1(&p, site)
    }

    /// Drains up to `units` of `material` from the cells in `shape`.
    pub(crate) fn drain(
        &mut self,
        site: Id,
        material: &str,
        shape: &Shape,
        units: u64,
        by: EditBy,
    ) -> Result<()> {
        let p = self.physics()?;
        let f = super::rules_id(&self.genesis, material)?;
        self.hand(site, by)?;
        let view = self.atlas()?;
        let held = match shape {
            Shape::Content { content, .. } => view.content(*content),
            _ => None,
        };
        let mut found: Vec<([i64; 3], u32)> = Vec::new();
        if let Some(s) = self.state.cells.sites.get(&site) {
            for (b, brick) in &s.bricks {
                for i in 0..BRICK {
                    let c = isometer_space::cells::cell_of(*b, i);
                    if brick.fluid[i] == f && brick.amount[i] > 0 && shape.holds(held, c) {
                        found.push((c, brick.amount[i]));
                    }
                }
            }
        }
        found.sort_by_key(|(c, _)| (std::cmp::Reverse(c[1]), c[0], c[2]));
        let mut left = units;
        let mut takes = Vec::new();
        for (c, a) in found {
            let take = left.min(u64::from(a));
            if take > 0 {
                takes.push((c, take));
                left -= take;
            }
        }
        let taken = units - left;
        if taken == 0 {
            return Ok(());
        }
        let account = p.account(f).ok_or("a fluid with no account")?.clone();
        let gains = matches!(by, EditBy::Actor(_));
        let ledger = match gains {
            true => self.hand_ledger(by, Ledger::from([(account, taken)]), Ledger::new())?,
            false => None,
        };
        self.cells_waking();
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        if let Some((body, ledger)) = ledger {
            self.state.population.lift(body)?.accounts = ledger;
        }
        self.site_fluid(&p, site, f, -i128::from(taken), !gains)?;
        let s = self.state.cells.sites.get_mut(&site).expect("found cells");
        for (c, take) in takes {
            let (b, i) = brick_of(c);
            let brick = s.bricks.get_mut(&b).expect("found cells");
            brick.amount[i] -= u32::try_from(take).expect("within a cell");
            if brick.amount[i] == 0 {
                brick.fluid[i] = 0;
            }
            brick.still = 0;
        }
        s.revision += 1;
        self.held_g1(&p, site)
    }

    /// After an edit wrote `written`: wakes the bricks it touched, opens
    /// those where it opened a cell beside fluid, and buries what it filled.
    pub(crate) fn cells_touched(
        &mut self,
        written: &BTreeMap<Id, BTreeMap<[i64; 3], u8>>,
    ) -> Result<()> {
        let Some(p) = Physics::of(&self.genesis)? else {
            return Ok(());
        };
        let mut plans = Vec::new();
        let view = self.atlas()?;
        for (site, cells) in written {
            let baseline = store::Baseline::of(&view, *site)?;
            let empty = store::empty(0);
            let stored = self.state.stores.get(site).unwrap_or(&empty);
            let state = self.state.cells.sites.get(site);
            let mut open = BTreeSet::new();
            let mut buried: BTreeMap<u8, u64> = BTreeMap::new();
            let mut emptied = Vec::new();
            for (c, m) in cells {
                let mut near = vec![brick_of(*c).0];
                let mut wet = false;
                for d in 0..6 {
                    let n = moved(*c, d);
                    near.push(brick_of(n).0);
                    wet |= matches!(
                        ground(&p, stored, &baseline, n),
                        Ground::Held | Ground::Stored(_)
                    ) || state.and_then(|s| s.fluid_at(n)).is_some();
                }
                if *m == p.air && wet {
                    open.extend(near.iter().copied());
                } else if *m != p.air
                    && let Some((f, a)) = state.and_then(|s| s.fluid_at(*c))
                {
                    *buried.entry(f).or_default() += u64::from(a);
                    emptied.push(*c);
                }
                if let Some(s) = state {
                    open.extend(near.into_iter().filter(|b| s.bricks.contains_key(b)));
                }
            }
            if !open.is_empty() || !emptied.is_empty() {
                plans.push((*site, open, emptied, buried));
            }
        }
        for (site, open, emptied, buried) in plans {
            let site = &site;
            self.cells_waking();
            if let Some(j) = self.journal.as_mut() {
                j.space(&self.state);
            }
            let s = self.state.cells.sites.entry(*site).or_default();
            for b in open {
                s.bricks.entry(b).or_insert_with(CellBrick::default).still = 0;
            }
            for c in emptied {
                let (b, i) = brick_of(c);
                let brick = s.bricks.get_mut(&b).expect("a filled fluid cell's brick");
                brick.amount[i] = 0;
                brick.fluid[i] = 0;
            }
            s.revision += 1;
            for (f, n) in buried {
                self.site_fluid(&p, *site, f, -i128::from(n), true)?;
            }
        }
        Ok(())
    }
}
