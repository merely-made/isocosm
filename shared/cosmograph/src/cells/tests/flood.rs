// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;

/// A 4 × 4 room at `(x0, z0)` walled in rock to two over `level`, its
/// held water carved out.
fn room(w: &mut World, x0: i64, z0: i64, level: i64) {
    let (t, rock) = (w.top, w.sim.atlas().unwrap().materials().unwrap().rock);
    for (min, max) in [
        ([x0, t + 1, z0], [x0 + 6, level + 3, z0 + 1]),
        ([x0, t + 1, z0 + 5], [x0 + 6, level + 3, z0 + 6]),
        ([x0, t + 1, z0 + 1], [x0 + 1, level + 3, z0 + 5]),
        ([x0 + 5, t + 1, z0 + 1], [x0 + 6, level + 3, z0 + 5]),
    ] {
        w.dev(Op::Fill(rock), min, max);
    }
    w.dev(
        Op::Carve,
        [x0 + 1, t + 1, z0 + 1],
        [x0 + 5, level + 1, z0 + 5],
    );
}

/// The room's west wall cut from its floor to two over the level.
fn slot(w: &mut World, x0: i64, z0: i64, level: i64) {
    w.dev(
        Op::Carve,
        [x0, w.top + 1, z0 + 2],
        [x0 + 1, level + 3, z0 + 3],
    );
}

fn spot(seed: u64) -> (i64, i64) {
    (
        8 + draw(seed, "x", 40) as i64,
        8 + draw(seed, "z", 40) as i64,
    )
}

#[test]
fn a_space_dug_below_the_water_level_floods_to_it_and_stops() {
    for seed in 40..42 {
        let mut w = world(seed);
        let level = w.flood_level(3);
        let (x0, z0) = spot(seed);
        room(&mut w, x0, z0, level);
        w.sim.advance(3).unwrap();
        w.holds();
        assert!(
            w.sim.state.cells.is_empty(),
            "seed {seed}: a dry room stirs nothing"
        );
        slot(&mut w, x0, z0, level);
        assert!(!w.idle());
        let took = w.run(3_000);
        assert!(w.idle(), "seed {seed}: the flood stops ({took} ticks)");
        let air = w.air();
        let wet = |w: &World, c: [i64; 3]| w.stored(c) == w.water || w.amount(c) > 0;
        for x in x0 + 1..x0 + 5 {
            for z in z0 + 1..z0 + 5 {
                for y in w.top + 1..=level {
                    assert!(
                        wet(&w, [x, y, z]),
                        "seed {seed}: {x} {y} {z} under the level"
                    );
                }
                for y in level + 1..level + 3 {
                    assert_eq!(w.stored([x, y, z]), air, "seed {seed}: {x} {y} {z} over it");
                    assert_eq!(w.amount([x, y, z]), 0);
                }
                assert_eq!(
                    w.stored([x, w.top + 1, z]),
                    w.water,
                    "seed {seed}: the floor settles full"
                );
            }
        }
        // Its settled water wakes when a cell opens beside it, and falls in.
        let below = [x0 + 2, w.top, z0 + 2];
        w.dev(Op::Carve, below, below.map(|c| c + 1));
        assert!(!w.idle());
        w.run(3_000);
        assert!(wet(&w, below), "seed {seed}: the hole beneath fills");
        assert!(
            wet(&w, [x0 + 2, w.top + 1, z0 + 2]),
            "seed {seed}: and the room refills over it"
        );
    }
}

#[test]
fn the_grain_is_the_same_however_an_advance_is_cut_and_whoever_watches() {
    for seed in 60..62 {
        let make = || {
            let mut w = world(seed);
            let level = w.flood_level(3);
            let (x0, z0) = spot(seed);
            room(&mut w, x0, z0, level);
            slot(&mut w, x0, z0, level);
            w
        };
        let mut a = make();
        a.sim.advance(40).unwrap();
        let mut b = make();
        for n in [13, 1, 26] {
            b.sim.advance(n).unwrap();
        }
        let mut c = make();
        c.sim.inspect(c.actor).unwrap();
        c.sim.advance(40).unwrap();
        for o in [&b, &c] {
            assert_eq!(a.sim.state.cells, o.sim.state.cells, "seed {seed}");
            assert_eq!(a.sim.state.stores, o.sim.state.stores, "seed {seed}");
            assert_eq!(a.sim.conserved, o.sim.conserved, "seed {seed}");
            assert_eq!(a.sim.state.edits, o.sim.state.edits, "seed {seed}");
        }
        assert!(!a.sim.state.cells.is_empty(), "seed {seed}: the grain ran");
    }
}

#[test]
fn pours_and_drains_keep_the_site_account_and_who_pays() {
    for seed in 70..73 {
        let mut w = world(seed);
        let (x, z) = spot(seed);
        let at = [x, w.top + 1, z];
        let units = 1 + draw(seed, "units", 5 * FULL);
        // An actor pays from its ledger; the total holds.
        let ledger = |w: &World| {
            w.sim
                .state
                .population
                .get(w.actor)
                .unwrap()
                .accounts
                .get(WATER)
                .copied()
                .unwrap_or(0)
        };
        let pour = WorldEffect::Pour {
            material: "world:water".into(),
            at,
            units,
        };
        assert!(
            w.sim
                .world_effect(w.site, &pour, EditBy::Actor(w.actor))
                .is_err(),
            "seed {seed}: it holds none"
        );
        w.sim
            .state
            .population
            .lift(w.actor)
            .unwrap()
            .accounts
            .insert(WATER.into(), units);
        w.sim.conserved += u128::from(units);
        let total = w.sim.conserved;
        w.sim
            .world_effect(w.site, &pour, EditBy::Actor(w.actor))
            .unwrap();
        w.holds();
        assert_eq!((ledger(&w), w.sim.conserved), (0, total), "seed {seed}");
        // An effect conjures from outside the total.
        let conjured = WorldEffect::Pour {
            material: "world:water".into(),
            at: [x + 3, w.top + 1, z],
            units: 400,
        };
        let by = EditBy::Effect {
            effect: 3,
            caster: w.actor,
        };
        w.sim.world_effect(w.site, &conjured, by).unwrap();
        assert_eq!(w.sim.conserved, total + 400);
        for _ in 0..30 {
            w.sim.advance(1).unwrap();
            w.holds();
        }
        // A drain to the actor, topmost first; then one out of the total.
        let all = boxed([0, w.top - 8, 0], [64, w.top + 8, 64]);
        let drain = WorldEffect::Drain {
            material: "world:water".into(),
            shape: all.clone(),
            units: 300,
        };
        w.sim
            .world_effect(w.site, &drain, EditBy::Actor(w.actor))
            .unwrap();
        w.holds();
        assert_eq!(ledger(&w), 300, "seed {seed}");
        let before = w.sim.conserved;
        let rest = WorldEffect::Drain {
            material: "world:water".into(),
            shape: all,
            units: u64::MAX,
        };
        w.sim.world_effect(w.site, &rest, EditBy::Dev).unwrap();
        w.holds();
        assert_eq!(
            before - w.sim.conserved,
            u128::from(units + 400 - 300),
            "seed {seed}"
        );
    }
}
