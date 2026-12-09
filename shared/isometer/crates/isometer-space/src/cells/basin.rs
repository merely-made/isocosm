// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The basin solve (brief §11.5): past the world's cap on active cells a
//! fluid body settles at once. The open cells connected to it (six ways,
//! through cells empty or of the same fluid) fill from the lowest level up
//! (the highest down, for a gas) to the level that holds its amount, in
//! integers: the last level's remainder goes a unit each to its first cells
//! in window order. A body of the held fluid that touches held water fills
//! to the held level first, as connected vessels do and the per-cell rule
//! cannot, the ground giving what that takes (case 1316).

use super::{BRICK, CellRules, HELD, OPEN, Window, cell_of, step};
use std::collections::{BTreeMap, VecDeque};

/// Settles the body of fluid `f` that `from` belongs to, held water
/// standing below site height `level`. Returns the cells it reaches and
/// the amount held water gave it.
pub fn basin(w: &mut Window, r: &CellRules, f: u8, from: usize, level: i64) -> (Vec<usize>, u64) {
    let full = r.full(f);
    if full == 0 || w.ground[from] != OPEN {
        return (Vec::new(), 0);
    }
    let mut touches = false;
    let mut seen = vec![false; w.amount.len()];
    let mut reach = Vec::new();
    let mut queue = VecDeque::from([from]);
    seen[from] = true;
    while let Some(c) = queue.pop_front() {
        reach.push(c);
        for d in 0..6 {
            let Some(n) = step(w, c, d) else { continue };
            touches |= w.ground[n] == HELD && f == r.held && !r.rises(f);
            if seen[n] || w.ground[n] != OPEN || (w.amount[n] > 0 && w.fluid[n] != f) {
                continue;
            }
            seen[n] = true;
            queue.push_back(n);
        }
    }
    let held: u64 = reach
        .iter()
        .filter(|c| w.fluid[**c] == f)
        .map(|c| u64::from(w.amount[*c]))
        .sum();
    let y = |c: usize| cell_of(w.bricks[c / BRICK], c % BRICK)[1];
    let (low, high): (Vec<usize>, Vec<usize>) = reach
        .iter()
        .copied()
        .partition(|c| touches && y(*c) < level);
    let need = low.len() as u64 * u64::from(full);
    let given = need.saturating_sub(held);
    let mut total = held + given - need;
    for c in &low {
        w.amount[*c] = full;
        w.fluid[*c] = f;
    }
    // Levels by height, lowest first (highest first for a gas).
    let mut levels: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for c in &high {
        let y = cell_of(w.bricks[c / BRICK], c % BRICK)[1];
        levels
            .entry(if r.rises(f) { -y } else { y })
            .or_default()
            .push(*c);
    }
    for cells in levels.values_mut() {
        cells.sort_unstable();
        let n = cells.len() as u64;
        let take = total.min(n * u64::from(full));
        let (q, rem) = (take / n, take % n);
        for (k, c) in cells.iter().enumerate() {
            let a = u32::try_from(q + u64::from((k as u64) < rem)).unwrap_or(full);
            w.amount[*c] = a;
            w.fluid[*c] = if a > 0 { f } else { 0 };
        }
        total -= take;
    }
    (reach, given)
}
