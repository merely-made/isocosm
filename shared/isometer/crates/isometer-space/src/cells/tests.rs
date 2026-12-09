// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The cell passes over drawn windows: fluids conserve to the unit, held
//! water fills a dug space to its level and stops, a gather does not care
//! how the window is laid out, heat catches only by its draw, and a basin
//! settles its amount from the bottom up.

use super::*;
use crate::draw;

const WATER: u8 = 1;
const SMOKE: u8 = 2;
const WOOD: u8 = 3;
const ROCK: u8 = 4;

fn rules() -> CellRules {
    let mut r = CellRules::inert(WATER);
    r.full[usize::from(WATER)] = 1_000;
    r.full[usize::from(SMOKE)] = 50;
    r.gas[usize::from(SMOKE)] = true;
    r.ignition[usize::from(WOOD)] = Some(60);
    r.burn_heat[usize::from(WOOD)] = 40;
    r
}

fn d(seed: u64, salt: &str, n: u64) -> u64 {
    draw(seed, salt, &[]) % n.max(1)
}

fn dn(seed: u64, salt: &str, k: u64, n: u64) -> u64 {
    draw(seed, salt, &[k]) % n.max(1)
}

/// A 2x2x2 brick window with drawn rock, water and smoke.
fn drawn(seed: u64) -> Window {
    let bricks: Vec<[i64; 3]> = (0..8).map(|k| [k & 1, (k >> 1) & 1, k >> 2]).collect();
    let mut w = Window::open(bricks);
    let r = rules();
    for c in 0..w.amount.len() {
        let k = c as u64;
        match dn(seed, "cell", k, 10) {
            0 | 1 => {
                w.ground[c] = SOLID;
                w.material[c] = ROCK;
            },
            2 | 3 => {
                w.fluid[c] = WATER;
                w.amount[c] = 1 + u32::try_from(dn(seed, "water", k, u64::from(r.full(WATER))))
                    .expect("small");
            },
            4 => {
                w.fluid[c] = SMOKE;
                w.amount[c] = 1 + u32::try_from(dn(seed, "smoke", k, 50)).expect("small");
            },
            _ => {},
        }
    }
    w
}

fn tick(w: &mut Window, r: &CellRules, t: u64) -> Moved {
    let mut m = fall(w, r, false);
    m.join(fall(w, r, true));
    m.join(level(w, r, t));
    m
}

#[test]
fn fluids_keep_every_unit() {
    let r = rules();
    for seed in 0..6 {
        let mut w = drawn(seed);
        let before = w.totals();
        for t in 0..40 {
            let m = tick(&mut w, &r, t);
            assert!(m.credited.is_empty(), "nothing is held");
            assert_eq!(w.totals(), before, "seed {seed} tick {t}");
            for c in 0..w.amount.len() {
                assert!(w.amount[c] <= r.full(w.fluid[c]).max(0) || w.amount[c] == 0);
                assert!(w.ground[c] == OPEN || w.amount[c] == 0, "fluid in a solid");
            }
        }
    }
    // Control: a fluid with no room moves nothing.
    let mut w = Window::open(vec![[0, 0, 0]]);
    w.ground.iter_mut().for_each(|g| *g = SOLID);
    let c = 100;
    w.ground[c] = OPEN;
    w.fluid[c] = WATER;
    w.amount[c] = 300;
    assert_eq!(tick(&mut w, &r, 0).bricks, vec![false]);
}

#[test]
fn a_space_dug_below_held_water_floods_to_its_level_and_stops() {
    let r = rules();
    for seed in 0..4 {
        // Two bricks side by side; held water fills the left one below
        // `level`; a pit is dug into solid ground in the right one.
        let mut w = Window::open(vec![[0, 0, 0], [1, 0, 0]]);
        let level = 3 + i64::try_from(d(seed, "level", 4)).expect("small");
        let pit = 1 + i64::try_from(d(seed, "pit", 3)).expect("small");
        for c in 0..w.amount.len() {
            let p = cell_of(w.bricks[c / BRICK], c % BRICK);
            if p[0] < 8 {
                if p[1] < level {
                    w.ground[c] = HELD;
                    w.material[c] = WATER;
                }
            } else if p[1] < level + 1 && !(p[0] <= 8 + pit && p[1] >= pit && p[2] >= 2 && p[2] < 6)
            {
                w.ground[c] = SOLID;
                w.material[c] = ROCK;
            }
        }
        let mut credited = 0;
        let mut still = 0;
        for t in 0..2_000 {
            let m = tick(&mut w, &r, t);
            credited += m.credited.get(&WATER).copied().unwrap_or(0);
            still = if m.bricks.iter().any(|b| *b) {
                0
            } else {
                still + 1
            };
            assert_eq!(
                w.totals().get(&WATER).copied().unwrap_or(0),
                credited,
                "the ground credits what the cells hold"
            );
            if still > 3 {
                break;
            }
        }
        assert!(still > 3, "seed {seed}: never settled");
        for c in 0..w.amount.len() {
            let p = cell_of(w.bricks[c / BRICK], c % BRICK);
            if w.ground[c] == OPEN && p[0] >= 8 {
                if p[1] < level {
                    // Full to within the leveling's last fifth.
                    assert!(
                        w.amount[c] + 5 * 4 >= r.full(WATER),
                        "seed {seed} {p:?} {}",
                        w.amount[c]
                    );
                } else {
                    assert!(
                        w.amount[c] < 5 * 4,
                        "seed {seed} {p:?} above the level holds {}",
                        w.amount[c]
                    );
                }
            }
        }
    }
}

/// The same cells laid out in another brick order.
fn shuffled(w: &Window, seed: u64) -> (Window, Vec<usize>) {
    let mut order: Vec<usize> = (0..w.bricks.len()).collect();
    order.sort_by_key(|b| dn(seed, "order", *b as u64, 1 << 20));
    let mut out = Window::open(order.iter().map(|b| w.bricks[*b]).collect());
    let mut map = vec![0; w.amount.len()];
    for (nb, ob) in order.iter().enumerate() {
        for i in 0..BRICK {
            let (o, n) = (ob * BRICK + i, nb * BRICK + i);
            map[o] = n;
            out.ground[n] = w.ground[o];
            out.material[n] = w.material[o];
            out.fluid[n] = w.fluid[o];
            out.amount[n] = w.amount[o];
            out.heat[n] = w.heat[o];
            out.burning[n] = w.burning[o];
        }
    }
    (out, map)
}

#[test]
fn a_gather_does_not_care_how_its_window_is_laid() {
    let r = rules();
    for seed in 0..4 {
        let mut a = drawn(seed);
        for c in 0..a.heat.len() {
            a.heat[c] = u8::try_from(dn(seed, "heat", c as u64, 120)).expect("byte");
            if a.ground[c] == SOLID && c % 3 == 0 {
                a.material[c] = WOOD;
            }
        }
        let (mut b, map) = shuffled(&a, seed);
        for t in 0..6 {
            tick(&mut a, &r, t);
            tick(&mut b, &r, t);
            spread(&mut a, &r, seed, t);
            spread(&mut b, &r, seed, t);
        }
        for o in 0..a.amount.len() {
            let n = map[o];
            assert_eq!(
                (a.amount[o], a.fluid[o], a.heat[o], a.burning[o]),
                (b.amount[n], b.fluid[n], b.heat[n], b.burning[n])
            );
        }
    }
}

#[test]
fn heat_catches_only_by_its_draw_and_fades_without_a_source() {
    let r = rules();
    for seed in 0..6 {
        let mut w = Window::open(vec![[0, 0, 0]]);
        for c in 0..BRICK {
            w.ground[c] = SOLID;
            w.material[c] = if c % 2 == 0 { WOOD } else { ROCK };
            w.heat[c] = u8::try_from(50 + dn(seed, "h", c as u64, 100)).expect("byte");
        }
        let before = w.clone();
        let t = d(seed, "t", 1_000);
        let caught = spread(&mut w, &r, seed, t);
        for c in 0..BRICK {
            let rock = before.material[c] == ROCK;
            let hot = w.heat[c] >= 60;
            let drawn_in = hot
                && u32::from(ignition_draw(seed, cell_of([0, 0, 0], c), t))
                    < heat::chance(w.heat[c] - 60);
            assert_eq!(w.burning[c] == 1, !rock && drawn_in, "cell {c}");
            assert_eq!(caught.contains(&c), !rock && drawn_in);
        }
        // With nothing burning and no emitter, heat only fades.
        let mut cold = before.clone();
        cold.material.iter_mut().for_each(|m| *m = ROCK);
        for k in 0..400 {
            spread(&mut cold, &r, seed, k);
        }
        assert!(cold.heat.iter().all(|h| *h == 0));
        assert!(cold.burning.iter().all(|b| *b == 0));
        // A snuff takes the heat, and what burns goes out below ignition.
        let mut out = before.clone();
        out.burning.iter_mut().for_each(|b| *b = 1);
        out.emit.iter_mut().for_each(|e| *e = 0);
        assert!(spread(&mut out, &r, seed, t).is_empty());
        assert!(out.heat.iter().all(|h| *h == 0));
        assert!(out.burning.iter().all(|b| *b == 0));
        // Burning wood held hot keeps burning.
        let mut lit = before.clone();
        lit.burning.iter_mut().for_each(|b| *b = 1);
        lit.emit.iter_mut().for_each(|e| *e = EMIT_ZERO + 100);
        spread(&mut lit, &r, seed, t);
        for c in 0..BRICK {
            assert_eq!(lit.burning[c] == 1, before.material[c] == WOOD, "cell {c}");
        }
    }
}

#[test]
fn a_basin_settles_its_amount_from_the_bottom() {
    let r = rules();
    for seed in 0..6 {
        let mut w = Window::open(vec![[0, 0, 0]]);
        // A walled box 4 wide with a floor at y = 0.
        for c in 0..BRICK {
            let p = cell_of([0, 0, 0], c);
            if p[1] == 0 || p[0] < 2 || p[0] > 5 || p[2] < 2 || p[2] > 5 {
                w.ground[c] = SOLID;
            }
        }
        let at = w.index([3, 6, 3]).expect("inside");
        let amount = 1 + d(seed, "amount", 16 * 1_000 * 3);
        // Spread the amount over a few cells high up.
        let mut left = amount;
        for (k, p) in [[3, 6, 3], [4, 6, 3], [3, 6, 4], [4, 7, 4]]
            .into_iter()
            .enumerate()
        {
            let c = w.index(p).expect("inside");
            let a = if k == 3 {
                left
            } else {
                left.min(1_000).min(amount / 4)
            };
            w.amount[c] = u32::try_from(a).expect("fits");
            w.fluid[c] = WATER;
            left -= a;
        }
        let (reach, given) = basin(&mut w, &r, WATER, at, i64::MIN);
        assert_eq!(given, 0);
        assert_eq!(reach.len(), 16 * 7);
        assert_eq!(w.totals().get(&WATER).copied().unwrap_or(0), amount);
        let full_levels = amount / 16_000;
        for c in reach {
            let y = cell_of([0, 0, 0], c)[1];
            let a = u64::from(w.amount[c]);
            if (y as u64) <= full_levels {
                assert_eq!(a, 1_000, "level {y} below the surface is full");
            } else if (y as u64) > full_levels + 1 {
                assert_eq!(a, 0);
            }
        }
    }
}

#[test]
fn a_basin_touching_held_water_fills_to_its_level_from_the_ground() {
    let r = rules();
    for seed in 0..6 {
        let mut w = Window::open(vec![[0, 0, 0]]);
        // Held water in x < 2 below y = 2; a walled pit x 3..6 opened down
        // to y = 1, joined to the water by a one-cell tunnel at y = 1.
        let level = 2;
        for c in 0..BRICK {
            let p = cell_of([0, 0, 0], c);
            w.ground[c] = if p[0] < 2 && p[1] < level {
                HELD
            } else if (3..6).contains(&p[0]) && (2..5).contains(&p[2]) && p[1] >= 1 {
                OPEN
            } else if p[0] == 2 && p[1] == 1 && p[2] == 3 {
                OPEN
            } else if p[0] < 2 {
                OPEN
            } else {
                SOLID
            };
        }
        let poured = d(seed, "poured", 3_000);
        let at = w.index([4, 5, 3]).expect("inside");
        w.amount[at] = u32::try_from(poured).expect("small");
        w.fluid[at] = WATER;
        let (reach, given) = basin(&mut w, &r, WATER, at, level);
        // Below the level: the tunnel and the pit's floor row, full.
        let low = reach
            .iter()
            .filter(|c| cell_of([0, 0, 0], **c)[1] < level)
            .count() as u64;
        assert_eq!(low, 1 + 9);
        assert_eq!(given, (low * 1_000).saturating_sub(poured));
        assert_eq!(w.totals()[&WATER], poured + given);
        for c in &reach {
            let y = cell_of([0, 0, 0], *c)[1];
            if y < level {
                assert_eq!(w.amount[*c], 1_000);
            }
        }
    }
}
