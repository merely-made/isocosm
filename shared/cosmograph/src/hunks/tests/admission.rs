// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H7's admission in the sim, over drawn collapses: every resting admission
//! is a cube rotation on whole cells and the resting invariant holds after
//! each; a site that leaves view mid-collapse reaches the same admitted
//! state on every run; a stale or too-fast handback is refused and the
//! hunk stays where it was admitted; no admitted displacement exceeds the
//! bound. Each beside a control.

use super::*;
use crate::hunks::{Admitted, Moved};
use isometer_core::hunk::Quat;
use isometer_space::hunks::admit;

fn free(seed: u64, i: u64, at: [i64; 3]) -> Placement {
    let turn = CubeRotation::all()
        .nth(draw(seed ^ i, "turn", 24) as usize)
        .unwrap();
    let q = turn.quat().parts();
    let nudge = |k: u64| crate::draw(seed, "nudge", &[i, k]) as i64 % (1 << 23);
    let q = Quat::normalized([
        q[0] + nudge(0),
        q[1] + nudge(1),
        q[2] + nudge(2),
        q[3] + nudge(3),
    ])
    .unwrap()
    .canonical();
    let off = |k: u64| {
        (crate::draw(seed, "off", &[i, k]) % MOTION_SCALE as u64) as i64 - MOTION_SCALE / 2
    };
    Placement {
        at: [0, 1, 2].map(|k| at[k] * MOTION_SCALE + off(k as u64)),
        orientation: Orientation::Free(q),
    }
}

/// Moves hunk `id` to `placement`, moving, as the sim last admitted it.
fn place(f: &mut Fixture, id: HunkId, placement: Placement) {
    let mut table = f.table();
    let view = View::over(&f.sim.genesis, &f.sim.state.sites).unwrap();
    let mut hunk = table.get(&view, f.site, id).unwrap().unwrap();
    let content = table.content(&view, hunk.content).unwrap().clone();
    hunk.placement = placement;
    hunk.rest = Rest::Moving;
    table.put(&view, f.site, hunk, content).unwrap();
    f.sim.state.hunks.insert(f.site, table);
}

fn rested_on_the_grid(f: &Fixture) {
    let view = View::over(&f.sim.genesis, &f.sim.state.sites).unwrap();
    let table = f.table();
    for hunk in table.all(&view, f.site).unwrap().into_values() {
        assert!(matches!(hunk.rest, Rest::Resting { .. }), "{:?}", hunk.rest);
        assert!(hunk.keeps_rest() && hunk.placement.on_grid(hunk.pivot).is_some());
        let content = table.content(&view, hunk.content).unwrap();
        admit(
            &view,
            f.site,
            &f.sim.state.stores,
            &f.sim.state.hunks,
            &hunk,
            content,
        )
        .unwrap();
    }
}

#[test]
fn a_collapse_out_of_view_settles_on_the_grid_the_same_on_every_run() {
    for seed in 140..144 {
        let mut f = world(seed);
        let [x, z] = [
            24 + draw(seed, "x", 12) as i64,
            24 + draw(seed, "z", 12) as i64,
        ];
        for i in 0..6 {
            let size = [0, 1, 2].map(|k| 1 + (crate::draw(seed, "size", &[i, k]) % 3) as u32);
            let content = HunkContent::from_fn(size, |_| f.rock);
            let at = [
                x + (crate::draw(seed, "dx", &[i]) % 4) as i64,
                f.top + 4 + 4 * i as i64,
                z + (crate::draw(seed, "dz", &[i]) % 4) as i64,
            ];
            let id = f.put(&content, at, Rest::Moving, None);
            place(&mut f, id, free(seed, i, at));
        }
        let conserved = f.sim.conserved;
        let mut again = Fixture {
            sim: f.sim.clone(),
            ..world(seed)
        };
        let first = f.sim.settle_hunks(f.site).unwrap();
        let second = again.sim.settle_hunks(f.site).unwrap();
        assert_eq!(first, second, "seed {seed}");
        assert_eq!(
            f.sim.state.hunks, again.sim.state.hunks,
            "seed {seed}: the same admitted state"
        );
        assert!(
            first.iter().all(|a| a.refused.is_none()),
            "seed {seed}: {first:?}"
        );
        rested_on_the_grid(&f);
        f.holds();
        assert_eq!(f.sim.conserved, conserved, "a settle moves no matter");
        // Control: an empty site's settle admits nothing.
        let mut empty = world(seed);
        assert_eq!(
            empty.sim.settle_hunks(empty.site).unwrap(),
            Vec::<Admitted>::new()
        );
    }
}

#[test]
fn a_handback_is_checked_against_revision_bound_and_snap() {
    for seed in 150..153 {
        let mut f = world_with(seed, |g| g.rules.tick_microseconds = Some(16_667));
        // g t² / 2 over a sixtieth of a second is 1 362 µm.
        let unit = f.sim.genesis.world.base_unit_micrometres;
        assert_eq!(
            f.sim.speed_bound(),
            1_362 / unit + 2,
            "free fall over one tick, plus two cells"
        );
        assert!(
            f.sim.speed_bound() < 9,
            "the far handback below lies past it"
        );
        let content = HunkContent::from_fn([2, 1, 2], |_| f.rock);
        let at = [
            20 + draw(seed, "x", 20) as i64,
            f.top + 2,
            20 + draw(seed, "z", 20) as i64,
        ];
        let id = f.put(&content, at, Rest::Moving, None);
        let got = |f: &Fixture| {
            let view = View::over(&f.sim.genesis, &f.sim.state.sites).unwrap();
            f.table().get(&view, f.site, id).unwrap().unwrap()
        };
        let revision = got(&f).revision;
        let before = f.table();
        // Stale, then too far: refused, and the hunk stays.
        let stale = Moved {
            id,
            revision: revision + 7,
            placement: free(seed, 0, at),
            asleep: false,
        };
        let far = Moved {
            id,
            revision,
            placement: free(seed, 0, [at[0] + 9, at[1], at[2]]),
            asleep: false,
        };
        for m in [stale, far] {
            let out = f.sim.admit_hunks(f.site, &[m]).unwrap();
            assert!(
                out[0].refused.is_some() && out[0].rest.is_none(),
                "seed {seed}: {out:?}"
            );
            assert_eq!(f.table(), before);
        }
        // Moving: admitted where it is, out of the view.
        let near = free(seed, 1, [at[0], at[1], at[2]]);
        let out = f
            .sim
            .admit_hunks(
                f.site,
                &[Moved {
                    id,
                    revision,
                    placement: near,
                    asleep: false,
                }],
            )
            .unwrap();
        assert_eq!(out[0].rest, Some(Rest::Moving));
        let v = f
            .sim
            .volume(f.site, [at[0] - 2, at[2] - 2], [at[0] + 4, at[2] + 4], 4)
            .unwrap();
        assert!((0..2).all(|dx| v.material([at[0] + dx, f.top + 1, at[2]]) != Some(f.rock)));
        // Asleep just above the ground: it snaps onto it, within the bound.
        let h = got(&f);
        let low = free(seed, 2, [at[0], f.top + 1, at[2]]);
        let out = f
            .sim
            .admit_hunks(
                f.site,
                &[Moved {
                    id,
                    revision: h.revision,
                    placement: low,
                    asleep: true,
                }],
            )
            .unwrap();
        assert!(
            matches!(out[0].rest, Some(Rest::Resting { .. })),
            "seed {seed}: {out:?}"
        );
        let rested = got(&f);
        assert!(isometer_space::hunks::within(
            &h.placement,
            &rested.placement,
            f.sim.speed_bound()
        ));
        rested_on_the_grid(&f);
        f.holds();
    }
}

#[test]
fn a_dig_under_a_resting_hunk_releases_it_and_the_settle_finds_the_new_floor() {
    for seed in 160..163 {
        let mut f = world(seed);
        let content = HunkContent::from_fn([2, 1 + draw(seed, "tall", 3) as u32, 2], |_| f.rock);
        let at = [
            20 + draw(seed, "x", 20) as i64,
            f.top + 1,
            20 + draw(seed, "z", 20) as i64,
        ];
        let id = f.put(
            &content,
            at,
            Rest::Resting {
                on: Support::Ground,
            },
            None,
        );
        let rest = |f: &Fixture| {
            let view = View::over(&f.sim.genesis, &f.sim.state.sites).unwrap();
            f.table().get(&view, f.site, id).unwrap().unwrap()
        };
        let depth = 1 + draw(seed, "depth", 4) as i64;
        let dig = |x: i64| Edit {
            op: Op::Carve,
            shape: Shape::Box {
                min: [x, f.top + 1 - depth, at[2]],
                max: [x + 2, f.top + 1, at[2] + 2],
            },
        };
        // Control: a dig beside it leaves it resting.
        f.sim
            .edit_as(f.site, dig(at[0] + 6), EditBy::Dev, MatterTo::Carver)
            .unwrap();
        assert!(
            matches!(
                rest(&f).rest,
                Rest::Resting {
                    on: Support::Ground
                }
            ),
            "seed {seed}"
        );
        f.sim
            .edit_as(f.site, dig(at[0]), EditBy::Dev, MatterTo::Carver)
            .unwrap();
        let loose = rest(&f);
        assert_eq!(loose.rest, Rest::Moving, "seed {seed}");
        assert!(loose.cause.is_some(), "the dig is its cause");
        f.holds();
        let out = f.sim.settle_hunks(f.site).unwrap();
        assert!(
            out.iter().all(|a| a.refused.is_none()),
            "seed {seed}: {out:?}"
        );
        let fell = rest(&f);
        assert_eq!(
            fell.placement.at[1],
            (at[1] - depth) * MOTION_SCALE,
            "seed {seed}: on the dug floor"
        );
        rested_on_the_grid(&f);
        f.holds();
    }
}
