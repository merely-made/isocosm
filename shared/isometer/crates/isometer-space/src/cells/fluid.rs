// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The fluid passes (brief §11.5): a fall (liquids down, or gases up) into
//! open cells or the same fluid, then a level across the four sideways
//! neighbours, each flow a fifth of the difference, so four outflows never
//! empty a cell and four inflows never overfill one. A held cell (baseline
//! water) reads full, gives without emptying and takes nothing: what it
//! gives the ground credits. An empty cell takes only the fluid of the
//! first neighbour holding one, in an order that turns with the tick.

use super::{BRICK, CellRules, HELD, Moved, OPEN, Window, step};

/// A cell's fluid and amount, held cells full of the held fluid.
fn held_or(w: &Window, r: &CellRules, c: usize) -> (u8, u32) {
    if w.ground[c] == HELD {
        (r.held, r.full(r.held))
    } else {
        (w.fluid[c], w.amount[c])
    }
}

/// What open cell `c` can take of fluid `f`.
fn room(w: &Window, r: &CellRules, c: Option<usize>, f: u8) -> u32 {
    let Some(c) = c else { return 0 };
    if w.ground[c] != OPEN {
        0
    } else if w.amount[c] == 0 {
        r.full(f)
    } else if w.fluid[c] == f {
        r.full(f).saturating_sub(w.amount[c])
    } else {
        0
    }
}

/// What `c` sends across direction `d` in a fall.
fn falls(w: &Window, r: &CellRules, c: usize, d: usize, rises: bool) -> u32 {
    let (f, a) = held_or(w, r, c);
    if a == 0 || r.full(f) == 0 || r.rises(f) != rises {
        return 0;
    }
    a.min(room(w, r, step(w, c, d), f))
}

/// Liquids fall a cell, or with `rises` gases rise one.
pub fn fall(w: &mut Window, r: &CellRules, rises: bool) -> Moved {
    let d = if rises { 3 } else { 2 };
    let mut moved = Moved::new(w.bricks.len());
    let n = w.amount.len();
    let (mut amount, mut fluid) = (w.amount.clone(), w.fluid.clone());
    for c in 0..n {
        let out = falls(w, r, c, d, rises);
        let from = step(w, c, d ^ 1);
        let inflow = from.map_or(0, |p| falls(w, r, p, d, rises));
        if out == 0 && inflow == 0 {
            continue;
        }
        moved.bricks[c / BRICK] = true;
        if w.ground[c] == HELD {
            *moved.credited.entry(r.held).or_default() += u64::from(out);
            continue;
        }
        let a = w.amount[c] - out + inflow;
        amount[c] = a;
        fluid[c] = match (inflow, from) {
            (1.., Some(p)) => held_or(w, r, p).0,
            _ if a == 0 => 0,
            _ => w.fluid[c],
        };
    }
    w.amount = amount;
    w.fluid = fluid;
    moved
}

/// The sideways directions in the order tick `t` turns them to.
pub fn order(t: u64) -> [usize; 4] {
    let base = [0, 4, 1, 5];
    let k = (t % 4) as usize;
    [
        base[k],
        base[(k + 1) % 4],
        base[(k + 2) % 4],
        base[(k + 3) % 4],
    ]
}

/// The fluid an empty open cell takes: its first neighbour's in `order`.
fn owner(w: &Window, r: &CellRules, c: usize, order: [usize; 4]) -> Option<u8> {
    order.into_iter().find_map(|d| {
        let m = step(w, c, d)?;
        let (f, a) = held_or(w, r, m);
        (a > 0 && r.full(f) > 0).then_some(f)
    })
}

/// What `c` sends sideways across `d`.
fn spreads(w: &Window, r: &CellRules, c: usize, d: usize, order: [usize; 4]) -> u32 {
    let (f, a) = held_or(w, r, c);
    if a == 0 || r.full(f) == 0 {
        return 0;
    }
    let Some(n) = step(w, c, d) else { return 0 };
    if w.ground[n] != OPEN {
        return 0;
    }
    let an = w.amount[n];
    let same = if an == 0 {
        owner(w, r, n, order) == Some(f)
    } else {
        w.fluid[n] == f
    };
    if !same || a <= an { 0 } else { (a - an) / 5 }
}

/// Fluids level a step sideways.
pub fn level(w: &mut Window, r: &CellRules, tick: u64) -> Moved {
    let order = order(tick);
    let mut moved = Moved::new(w.bricks.len());
    let (mut amount, mut fluid) = (w.amount.clone(), w.fluid.clone());
    for c in 0..w.amount.len() {
        let out: u32 = order.iter().map(|d| spreads(w, r, c, *d, order)).sum();
        let inflow: u32 = order
            .iter()
            .filter_map(|d| step(w, c, *d).map(|m| spreads(w, r, m, d ^ 1, order)))
            .sum();
        if out == 0 && inflow == 0 {
            continue;
        }
        moved.bricks[c / BRICK] = true;
        if w.ground[c] == HELD {
            *moved.credited.entry(r.held).or_default() += u64::from(out);
            continue;
        }
        let a = w.amount[c] - out + inflow;
        amount[c] = a;
        fluid[c] = if a == 0 {
            0
        } else if w.amount[c] == 0 {
            owner(w, r, c, order).unwrap_or(0)
        } else {
            w.fluid[c]
        };
    }
    w.amount = amount;
    w.fluid = fluid;
    moved
}
