// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;

fn burning(w: &World) -> usize {
    w.sim
        .state
        .cells
        .sites
        .values()
        .flat_map(|s| s.bricks.values())
        .map(|b| b.burning.len())
        .sum()
}

#[test]
fn fire_burns_wood_to_smoke_and_ash_under_the_act_that_lit_it() {
    for seed in 50..52 {
        let mut w = world(seed);
        let (x, z) = (
            8 + draw(seed, "x", 30) as i64,
            8 + draw(seed, "z", 30) as i64,
        );
        let (lo, hi) = ([x, w.top + 1, z], [x + 2, w.top + 3, z + 2]);
        w.dev(Op::Fill(w.wood), lo, hi);
        let far = [x + 14, w.top + 1, z];
        w.dev(Op::Fill(w.wood), far, far.map(|c| c + 1));
        let total = w.sim.conserved;
        let by = EditBy::Effect {
            effect: 7,
            caster: w.actor,
        };
        let lit = WorldEffect::Emit {
            channel: "fire".into(),
            shape: boxed(lo, hi),
            rate: 255,
            expires: Some(w.sim.state.tick + 1),
        };
        w.sim.world_effect(w.site, &lit, by).unwrap();
        let mut seen = false;
        for _ in 0..2_000 {
            w.sim.advance(1).unwrap();
            w.holds();
            seen |= burning(&w) > 0;
            if seen && burning(&w) == 0 {
                break;
            }
        }
        assert!(
            seen && burning(&w) == 0,
            "seed {seed}: it caught and went out"
        );
        let mut ash = 0u64;
        for c in (lo[0]..hi[0])
            .flat_map(|x| (lo[1]..hi[1]).flat_map(move |y| (lo[2]..hi[2]).map(move |z| [x, y, z])))
        {
            let m = w.stored(c);
            assert!(
                m == w.ash || m == w.wood,
                "seed {seed}: {c:?} is ash or wood"
            );
            ash += u64::from(m == w.ash);
        }
        assert!(ash > 0, "seed {seed}: something burnt out");
        let smoke = w.sim.state.sites[&w.site]
            .accounts
            .get(SMOKE)
            .copied()
            .unwrap_or(0);
        assert!(
            smoke >= ash * 200,
            "seed {seed}: each ash gave its share as smoke"
        );
        assert_eq!(
            w.sim.conserved,
            total + u128::from(smoke),
            "seed {seed}: the smoke came from the ground"
        );
        assert!(
            w.sim.state.edits.iter().any(|e| e.by == by),
            "seed {seed}: the burn-outs are the lighting act's"
        );
        assert_eq!(
            w.stored(far),
            w.wood,
            "seed {seed}: wood out of reach stands"
        );
    }
}

#[test]
fn a_snuff_puts_it_out_and_a_smothered_cell_goes_out() {
    for seed in 54..56 {
        let mut w = world(seed);
        let (x, z) = (
            8 + draw(seed, "x", 30) as i64,
            8 + draw(seed, "z", 30) as i64,
        );
        let (lo, hi) = ([x, w.top + 1, z], [x + 3, w.top + 4, z + 3]);
        w.dev(Op::Fill(w.wood), lo, hi);
        let lit = WorldEffect::Emit {
            channel: "fire".into(),
            shape: boxed(lo, hi),
            rate: 255,
            expires: Some(w.sim.state.tick + 1),
        };
        w.sim.world_effect(w.site, &lit, EditBy::Dev).unwrap();
        w.sim.advance(1).unwrap();
        w.holds();
        assert!(burning(&w) > 0);
        // The middle cell has no open cell beside it: it is smothered.
        let mid = [x + 1, w.top + 2, z + 1];
        let s = &w.sim.state.cells.sites[&w.site];
        let (b, i) = isometer_space::cells::brick_of(mid);
        assert!(
            !s.bricks[&b].burning.contains_key(&(i as u16)),
            "seed {seed}: smothered"
        );
        let snuff = WorldEffect::Emit {
            channel: "fire".into(),
            shape: boxed(lo.map(|c| c - 2), hi.map(|c| c + 2)),
            rate: -255,
            expires: Some(w.sim.state.tick + 3),
        };
        w.sim.world_effect(w.site, &snuff, EditBy::Dev).unwrap();
        w.sim.advance(3).unwrap();
        w.holds();
        assert_eq!(burning(&w), 0, "seed {seed}: snuffed");
    }
}
