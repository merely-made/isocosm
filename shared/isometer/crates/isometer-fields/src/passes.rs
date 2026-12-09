// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The passes as CubeCL kernels, a thread a cell, each the reference's own
//! integer steps (`isometer_space::cells`): a gather from the planes as
//! they stood into fresh ones.

use cubecl::prelude::*;

/// A cell's ground codes, as the reference's.
const OPEN: u32 = 0;
const SOLID: u32 = 1;
const HELD: u32 = 2;

/// No cell: past the window.
const NONE: u32 = 0xffff_ffff;

/// The cell across direction `d` (−x, +x, −y, +y, −z, +z), or [`NONE`]
/// past the window.
#[cube]
pub(crate) fn neighbour(neighbours: &[i32], c: u32, d: u32) -> u32 {
    let b = c / 512u32;
    let i = c % 512u32;
    let k = d / 2u32;
    let mut stride = 1u32;
    if k == 1u32 {
        stride = 8u32;
    }
    if k == 2u32 {
        stride = 64u32;
    }
    let l = (i / stride) % 8u32;
    let mut out = 0xffff_ffffu32;
    if d % 2u32 == 1u32 {
        if l == 7u32 {
            let nb = neighbours[(b * 6u32 + d) as usize];
            if nb >= 0i32 {
                out = u32::cast_from(nb) * 512u32 + i - 7u32 * stride;
            }
        } else {
            out = c + stride;
        }
    } else if l == 0u32 {
        let nb = neighbours[(b * 6u32 + d) as usize];
        if nb >= 0i32 {
            out = u32::cast_from(nb) * 512u32 + i + 7u32 * stride;
        }
    } else {
        out = c - stride;
    }
    out
}

/// A cell's fluid, a held cell's the held fluid.
#[cube]
fn fluid_of(ground: &[u32], fluid: &[u32], held: u32, c: u32) -> u32 {
    let mut f = fluid[c as usize];
    if ground[c as usize] == HELD {
        f = held;
    }
    f
}

/// A cell's amount, a held cell full.
#[cube]
fn amount_of(ground: &[u32], amount: &[u32], full: &[u32], held: u32, c: u32) -> u32 {
    let mut a = amount[c as usize];
    if ground[c as usize] == HELD {
        a = full[held as usize];
    }
    a
}

/// What open cell `c` can take of fluid `f`; nothing past the window.
#[cube]
fn room(ground: &[u32], fluid: &[u32], amount: &[u32], full: &[u32], c: u32, f: u32) -> u32 {
    let mut out = 0u32;
    if c != NONE {
        let at = c as usize;
        if ground[at] == OPEN {
            if amount[at] == 0u32 {
                out = full[f as usize];
            } else if fluid[at] == f {
                if full[f as usize] > amount[at] {
                    out = full[f as usize] - amount[at];
                }
            }
        }
    }
    out
}

/// What `c` sends across `d` in a fall.
#[cube]
fn falls(
    ground: &[u32],
    fluid: &[u32],
    amount: &[u32],
    neighbours: &[i32],
    full: &[u32],
    gas: &[u32],
    held: u32,
    c: u32,
    d: u32,
    rises: u32,
) -> u32 {
    let f = fluid_of(ground, fluid, held, c);
    let a = amount_of(ground, amount, full, held, c);
    let mut out = 0u32;
    if a > 0u32 && full[f as usize] > 0u32 && gas[f as usize] == rises {
        let r = room(ground, fluid, amount, full, neighbour(neighbours, c, d), f);
        out = a;
        if r < a {
            out = r;
        }
    }
    out
}

/// The reference's `fall`: `moved` and `credit` per cell for the host to
/// sum.
#[cube(launch_unchecked)]
pub(crate) fn fall_kernel(
    ground: &[u32],
    fluid: &[u32],
    amount: &[u32],
    neighbours: &[i32],
    full: &[u32],
    gas: &[u32],
    out_fluid: &mut [u32],
    out_amount: &mut [u32],
    moved: &mut [u32],
    credit: &mut [u32],
    held: u32,
    rises: u32,
    cells: u32,
) {
    let c = ABSOLUTE_POS as u32;
    if c < cells {
        let mut d = 2u32;
        if rises == 1u32 {
            d = 3u32;
        }
        let out = falls(
            ground, fluid, amount, neighbours, full, gas, held, c, d, rises,
        );
        let p = neighbour(neighbours, c, d ^ 1u32);
        let mut inflow = 0u32;
        if p != NONE {
            inflow = falls(
                ground, fluid, amount, neighbours, full, gas, held, p, d, rises,
            );
        }
        let at = c as usize;
        out_fluid[at] = fluid[at];
        out_amount[at] = amount[at];
        moved[at] = 0u32;
        credit[at] = 0u32;
        if out > 0u32 || inflow > 0u32 {
            moved[at] = 1u32;
            if ground[at] == HELD {
                credit[at] = out;
            } else {
                let a = amount[at] - out + inflow;
                out_amount[at] = a;
                if inflow > 0u32 {
                    out_fluid[at] = fluid_of(ground, fluid, held, p);
                } else if a == 0u32 {
                    out_fluid[at] = 0u32;
                }
            }
        }
    }
}

/// The fluid an empty open cell takes: its first neighbour's in the turned
/// order, as `found << 8 | fluid`.
#[cube]
fn owner(
    ground: &[u32],
    fluid: &[u32],
    amount: &[u32],
    neighbours: &[i32],
    full: &[u32],
    held: u32,
    c: u32,
    order: u32,
) -> u32 {
    let mut out = 0u32;
    for k in 0..4u32 {
        let d = (order >> (k * 8u32)) & 255u32;
        let m = neighbour(neighbours, c, d);
        if out == 0u32 && m != NONE {
            let f = fluid_of(ground, fluid, held, m);
            let a = amount_of(ground, amount, full, held, m);
            if a > 0u32 && full[f as usize] > 0u32 {
                out = 256u32 | f;
            }
        }
    }
    out
}

/// What `c` sends sideways across `d`.
#[cube]
fn spreads(
    ground: &[u32],
    fluid: &[u32],
    amount: &[u32],
    neighbours: &[i32],
    full: &[u32],
    held: u32,
    c: u32,
    d: u32,
    order: u32,
) -> u32 {
    let f = fluid_of(ground, fluid, held, c);
    let a = amount_of(ground, amount, full, held, c);
    let mut out = 0u32;
    let n = neighbour(neighbours, c, d);
    if a > 0u32 && full[f as usize] > 0u32 && n != NONE {
        let at = n as usize;
        if ground[at] == OPEN {
            let an = amount[at];
            let mut same = fluid[at] == f;
            if an == 0u32 {
                same =
                    owner(ground, fluid, amount, neighbours, full, held, n, order) == (256u32 | f);
            }
            if same && a > an {
                out = (a - an) / 5u32;
            }
        }
    }
    out
}

/// The reference's `level`; `order` holds the four directions a byte each.
#[cube(launch_unchecked)]
pub(crate) fn level_kernel(
    ground: &[u32],
    fluid: &[u32],
    amount: &[u32],
    neighbours: &[i32],
    full: &[u32],
    out_fluid: &mut [u32],
    out_amount: &mut [u32],
    moved: &mut [u32],
    credit: &mut [u32],
    held: u32,
    order: u32,
    cells: u32,
) {
    let c = ABSOLUTE_POS as u32;
    if c < cells {
        let mut out = 0u32;
        let mut inflow = 0u32;
        for k in 0..4u32 {
            let d = (order >> (k * 8u32)) & 255u32;
            out += spreads(ground, fluid, amount, neighbours, full, held, c, d, order);
            let m = neighbour(neighbours, c, d);
            if m != NONE {
                inflow += spreads(
                    ground,
                    fluid,
                    amount,
                    neighbours,
                    full,
                    held,
                    m,
                    d ^ 1u32,
                    order,
                );
            }
        }
        let at = c as usize;
        out_fluid[at] = fluid[at];
        out_amount[at] = amount[at];
        moved[at] = 0u32;
        credit[at] = 0u32;
        if out > 0u32 || inflow > 0u32 {
            moved[at] = 1u32;
            if ground[at] == HELD {
                credit[at] = out;
            } else {
                let a = amount[at] - out + inflow;
                out_amount[at] = a;
                if a == 0u32 {
                    out_fluid[at] = 0u32;
                } else if amount[at] == 0u32 {
                    out_fluid[at] =
                        owner(ground, fluid, amount, neighbours, full, held, c, order) & 255u32;
                }
            }
        }
    }
}

/// The reference's `spread`: heat, and the cells that caught (`caught`).
#[cube(launch_unchecked)]
pub(crate) fn spread_kernel(
    bricks: &[i32],
    ground: &[u32],
    material: &[u32],
    heat: &[u32],
    burning: &[u32],
    emit: &[u32],
    neighbours: &[i32],
    ignition: &[u32],
    burn_heat: &[u32],
    k: &[u32],
    out_heat: &mut [u32],
    out_burning: &mut [u32],
    caught: &mut [u32],
    cooling: u32,
    seed_lo: u32,
    seed_hi: u32,
    tick_lo: u32,
    tick_hi: u32,
    cells: u32,
) {
    let c = ABSOLUTE_POS as u32;
    if c < cells {
        let at = c as usize;
        let mut around = 0u32;
        for d in 0..6u32 {
            let m = neighbour(neighbours, c, d);
            if m != NONE {
                around += heat[m as usize];
            }
        }
        let mut h = (2u32 * heat[at] + around) / 8u32;
        let m = material[at] as usize;
        let mut ign = 256u32;
        if ground[at] == SOLID {
            ign = ignition[m];
        }
        let flammable = ign < 256u32;
        let lit = burning[at] != 0u32 && flammable;
        if lit {
            h += burn_heat[m];
        }
        h += emit[at];
        if h > 255u32 {
            h -= 255u32;
        } else {
            h = 0u32;
        }
        if h > 255u32 {
            h = 255u32;
        }
        if h > cooling {
            h -= cooling;
        } else {
            h = 0u32;
        }
        out_heat[at] = h;
        let mut catches = false;
        if !lit && flammable && h >= ign {
            let b = (c / 512u32) as usize;
            let i = c % 512u32;
            let x = bricks[b * 3] * 8i32 + i32::cast_from(i & 7u32);
            let y = bricks[b * 3 + 1] * 8i32 + i32::cast_from((i >> 3u32) & 7u32);
            let z = bricks[b * 3 + 2] * 8i32 + i32::cast_from(i >> 6u32);
            let byte = crate::sha::ignition_byte(k, seed_lo, seed_hi, x, y, z, tick_lo, tick_hi);
            let mut chance = 32u32 + 32u32 * (h - ign);
            if chance > 256u32 {
                chance = 256u32;
            }
            catches = byte < chance;
        }
        caught[at] = 0u32;
        if catches {
            caught[at] = 1u32;
        }
        out_burning[at] = 0u32;
        if (lit && h >= ign) || catches {
            out_burning[at] = 1u32;
        }
    }
}
