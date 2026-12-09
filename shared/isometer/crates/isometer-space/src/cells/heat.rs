// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Heat and ignition (brief §11.5): a cell's next heat is twice its own
//! and its six neighbours' over eight, plus what it burns and what
//! emitters add or take, held to a byte, less the world's cooling. A
//! flammable solid at or past its ignition heat catches when its keyed
//! draw passes a chance that grows with the heat past it; a burning cell
//! burns while it stays a solid that burns at or past its ignition heat.
//! Draws are SHA-256 keyed by the world seed, the cell and the tick.

use super::{BRICK, CellRules, SOLID, Window, cell_of, step};

/// The emit plane's zero: a cell's emitter heat is held offset by it, so
/// an emitter may take heat (a snuff) as well as add it.
pub const EMIT_ZERO: u16 = 255;

/// The domain an ignition draw is keyed under.
pub const IGNITE: &str = "ignite";

/// Cell `cell`'s ignition draw at `tick`, a byte.
pub fn ignition_draw(seed: u64, cell: [i64; 3], tick: u64) -> u8 {
    let v = crate::draw(
        seed,
        IGNITE,
        &[cell[0] as u64, cell[1] as u64, cell[2] as u64, tick],
    );
    (v & 0xff) as u8
}

/// The chance, of 256, that a cell `past` its ignition heat catches.
pub(crate) fn chance(past: u8) -> u32 {
    (32 + 32 * u32::from(past)).min(256)
}

/// Heat spreads a tick and flammable solids catch. Returns the cells that
/// caught.
pub fn spread(w: &mut Window, r: &CellRules, seed: u64, tick: u64) -> Vec<usize> {
    let n = w.heat.len();
    let mut heat = vec![0u8; n];
    let mut burning = vec![0u8; n];
    let mut caught = Vec::new();
    for c in 0..n {
        let around: u32 = (0..6)
            .map(|d| step(w, c, d).map_or(0, |m| u32::from(w.heat[m])))
            .sum();
        let mut h = (2 * u32::from(w.heat[c]) + around) / 8;
        let m = w.material[c];
        let solid = w.ground[c] == SOLID;
        let ignition = if solid {
            r.ignition.get(usize::from(m)).copied().flatten()
        } else {
            None
        };
        let lit = w.burning[c] != 0 && ignition.is_some();
        if lit {
            h += u32::from(r.burn_heat.get(usize::from(m)).copied().unwrap_or(0));
        }
        h += u32::from(w.emit[c]);
        let h = h
            .saturating_sub(u32::from(EMIT_ZERO))
            .min(255)
            .saturating_sub(u32::from(r.cooling)) as u8;
        heat[c] = h;
        let held = lit && ignition.is_some_and(|at| h >= at);
        let catches = !lit
            && ignition.is_some_and(|at| {
                h >= at
                    && u32::from(ignition_draw(
                        seed,
                        cell_of(w.bricks[c / BRICK], c % BRICK),
                        tick,
                    )) < chance(h - at)
            });
        if catches {
            caught.push(c);
        }
        burning[c] = u8::from(held || catches);
    }
    w.heat = heat;
    w.burning = burning;
    caught
}
