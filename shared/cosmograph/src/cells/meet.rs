// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Conversions (brief §11.5, Processes 15): where a full cell of a fluid
//! meets a cell of what the world converts it on, the met cell becomes what
//! the conversion makes and the fluid cell empties. A gather in two halves,
//! so the order cells are read in never matters: each met cell names the
//! first full fluid cell beside it (down, the four sideways in the tick's
//! order, up), and each fluid cell goes to the first met cell naming it in
//! that order. Held water never empties, so every cell naming it converts.
//! A resting hunk's cell converts nothing. Each emptied fluid leaves the
//! total into the ground with the solid it made.

use super::Physics;
use super::window::Laid;
use crate::{Result, schema::*, simulation::Simulation};
use isometer_space::cells::{HELD, OPEN, SOLID, order};
use std::collections::BTreeMap;

/// Down, the four sideways in tick `t`'s order, then up.
pub(super) fn around(t: Tick) -> [usize; 6] {
    let s = order(t);
    [2, s[0], s[1], s[2], s[3], 3]
}

impl Simulation {
    /// Runs the conversions of tick `t`. Returns the cells to stamp with
    /// what they became.
    pub(super) fn meet(
        &mut self,
        p: &Physics,
        site: Id,
        laid: &mut Laid,
        t: Tick,
    ) -> Result<BTreeMap<[i64; 3], u8>> {
        if p.meets.is_empty() {
            return Ok(BTreeMap::new());
        }
        let w = &laid.w;
        let dirs = around(t);
        // A full fluid cell: its fluid, held cells as the held fluid.
        let full = |c: usize| -> Option<u8> {
            match w.ground[c] {
                HELD if p.held => Some(p.cells.held),
                OPEN if w.amount[c] > 0 && w.amount[c] == p.full(w.fluid[c]) => Some(w.fluid[c]),
                _ => None,
            }
        };
        // What a cell is to a conversion as the met side.
        let met = |c: usize| -> Option<u8> {
            if laid.hunk.contains_key(&c) {
                return None;
            }
            match w.ground[c] {
                SOLID => Some(w.material[c]),
                HELD if p.held => Some(p.cells.held),
                OPEN if w.amount[c] > 0 && w.amount[c] == p.full(w.fluid[c]) => Some(w.fluid[c]),
                _ => None,
            }
        };
        let mut named: BTreeMap<usize, (usize, u8)> = BTreeMap::new();
        for c in 0..w.amount.len() {
            let Some(m) = met(c) else { continue };
            for d in dirs {
                let Some(n) = laid.step(c, d) else { continue };
                if let Some(makes) = full(n).and_then(|f| p.meets.get(&(f, m))) {
                    named.insert(c, (n, *makes));
                    break;
                }
            }
        }
        let mut stamps = BTreeMap::new();
        let mut emptied: Vec<usize> = Vec::new();
        for (c, (n, makes)) in &named {
            let first = dirs
                .iter()
                .filter_map(|d| laid.step(*n, *d))
                .find(|m| named.get(m).is_some_and(|(x, _)| x == n));
            if laid.w.ground[*n] != HELD && first != Some(*c) {
                continue;
            }
            stamps.insert(laid.cell(*c), *makes);
            if laid.w.ground[*n] != HELD {
                emptied.push(*n);
            }
            if laid.w.ground[*c] == OPEN {
                emptied.push(*c);
            }
        }
        for c in emptied {
            let (f, a) = (laid.w.fluid[c], laid.w.amount[c]);
            laid.w.amount[c] = 0;
            laid.w.fluid[c] = 0;
            self.site_fluid(p, site, f, -i128::from(a), true)?;
        }
        Ok(stamps)
    }
}
