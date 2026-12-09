// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What peers draw over drawn collapses (the hunks plan's H17). A host's
//! log of admissions, built as the host builds it (each tick's bodies from
//! rest at their admitted placements, sleepers snapped and admitted
//! resting), is fed to several peers: every peer holds the same admitted
//! placements while a simulating peer's shown poses differ from a peer's
//! with its simulation off; two peers alike draw alike; a peer with its
//! simulation off shows only admitted placements and the ease between
//! them; a late joiner holds the admitted state from its first entry and
//! draws as the others do once a hunk rests and its ease ends. And neither
//! `cosmograph` nor `isometer-space` reaches this crate.

use super::*;
use crate::tactile::hunk_tests::{STEP, drops, site};
use crate::tactile::mass;
use isometer_core::hunk::Settings;
use isometer_space::SiteId;
use isometer_space::fixture::Grid;
use isometer_space::hunks::snap;
use isometer_space::store::SiteStore;
use std::collections::BTreeMap;

/// Physics steps in one tick of the host's foreground.
const TICK_STEPS: usize = 60;

type Entry = Vec<(Hunk, HunkContent)>;

fn weigh(h: &Hunk, c: &HunkContent) -> MassProperties {
    mass(c, h.pivot, |_| 1, c.solid().count() as f32).unwrap()
}

/// The host's log for a drawn drop: the drop, then each tick's admissions
/// until every hunk rests.
fn log(seed: u64) -> (Grid, Vec<Entry>) {
    let (grid, _) = site(seed);
    let (mut table, mut now) = drops(seed, &grid, 4);
    let stores: BTreeMap<SiteId, SiteStore<u8>> = BTreeMap::new();
    let settings = Settings::default();
    let mut entries = vec![now.clone()];
    for _ in 0..40 {
        let (_, mut world) = site(seed);
        for (h, c) in &now {
            world.set_hunk(h, c, weigh(h, c), None).unwrap();
        }
        for _ in 0..TICK_STEPS {
            world.step(STEP).unwrap();
        }
        let moved = world.moved();
        if moved.is_empty() {
            break;
        }
        for (id, _, placement, asleep) in moved {
            let i = now.iter().position(|(h, _)| h.id == id).unwrap();
            let (mut h, c) = now[i].clone();
            h.placement = placement;
            if asleep {
                let tables = BTreeMap::from([(0, table.clone())]);
                if let Some(rested) =
                    snap(&grid, 0, &stores, &tables, &h, &c, &settings, true).unwrap()
                {
                    h = rested;
                }
            }
            h.revision += 1;
            table.put(&grid, 0, h.clone(), c.clone()).unwrap();
            now[i] = (h, c);
        }
        entries.push(now.clone());
    }
    assert!(
        now.iter()
            .all(|(h, _)| matches!(h.rest, Rest::Resting { .. })),
        "seed {seed}: the drop comes to rest"
    );
    (grid, entries)
}

fn peer(seed: u64, settings: PeerSettings) -> Shown {
    let (_, world) = site(seed);
    Shown::new(settings, world, 1.0, (1.0 / STEP).round() as u32)
}

fn feed(peer: &mut Shown, entry: &Entry) {
    let admitted: Vec<Admitted<'_>> = entry
        .iter()
        .map(|(h, c)| Admitted {
            hunk: h,
            content: c,
            mass: weigh(h, c),
            from: None,
        })
        .collect();
    peer.admit(&admitted, &[]).unwrap();
}

fn distance(a: &ShownPose, b: &ShownPose) -> f32 {
    (0..3)
        .map(|k| (a.at[k] - b.at[k]).powi(2))
        .sum::<f32>()
        .sqrt()
}

#[test]
fn peers_hold_one_admitted_state_and_draw_their_own_poses_between() {
    let off = PeerSettings {
        simulate: false,
        ..PeerSettings::default()
    };
    let ease = PeerSettings::default().ease_ms as f32 / 1000.0;
    for seed in 0..3 {
        let (_, entries) = log(seed);
        assert!(
            entries.len() >= 3,
            "seed {seed}: the drop takes more than one tick"
        );
        let late = entries.len() / 2;
        let mut a = peer(seed, PeerSettings::default());
        let mut twin = peer(seed, PeerSettings::default());
        let mut b = peer(seed, off);
        let mut c: Option<Shown> = None;
        let (mut apart, mut flown) = (0.0f32, 0.0f32);
        for (e, entry) in entries.iter().enumerate() {
            let before: BTreeMap<HunkId, ShownPose> = entry
                .iter()
                .filter_map(|(h, _)| Some((h.id, b.pose(h.id)?)))
                .collect();
            for p in [&mut a, &mut twin, &mut b] {
                feed(p, entry);
            }
            if e == late {
                let mut joiner = peer(seed, PeerSettings::default());
                feed(&mut joiner, entry);
                c = Some(joiner);
            } else if let Some(joiner) = c.as_mut() {
                feed(joiner, entry);
            }
            // One admitted state on every peer.
            for (h, _) in entry {
                let want = Some((h.placement, h.revision));
                assert_eq!(a.admitted(h.id), want, "seed {seed} entry {e}");
                assert_eq!(b.admitted(h.id), want, "seed {seed} entry {e}");
                if let Some(joiner) = &c {
                    assert_eq!(
                        joiner.admitted(h.id),
                        want,
                        "seed {seed} entry {e}: the late joiner"
                    );
                }
            }
            for frame in 0..TICK_STEPS {
                for p in [&mut a, &mut twin, &mut b] {
                    p.advance(STEP).unwrap();
                }
                if let Some(joiner) = c.as_mut() {
                    joiner.advance(STEP).unwrap();
                }
                let t = (frame + 1) as f32 * STEP;
                for (h, _) in entry {
                    let (pa, pb) = (a.pose(h.id).unwrap(), b.pose(h.id).unwrap());
                    // Alike peers draw alike.
                    assert_eq!(
                        twin.pose(h.id),
                        Some(pa),
                        "seed {seed} entry {e} frame {frame}"
                    );
                    apart = apart.max(distance(&pa, &pb));
                    flown = flown.max(distance(&pa, &ShownPose::of(&h.placement)));
                    // With the simulation off: the admitted placement, or on
                    // the ease toward it from where the admission found it.
                    let target = ShownPose::of(&h.placement);
                    if t >= ease {
                        assert_eq!(
                            pb, target,
                            "seed {seed} entry {e} frame {frame}: eased home"
                        );
                    } else if let Some(from) = before.get(&h.id) {
                        let path =
                            distance(from, &pb) + distance(&pb, &target) - distance(from, &target);
                        assert!(
                            path.abs() < 1e-3,
                            "seed {seed} entry {e} frame {frame}: off the ease by {path}"
                        );
                    }
                    // A resting hunk draws the same on every peer once eased.
                    if t >= ease && matches!(h.rest, Rest::Resting { .. }) {
                        assert_eq!(pa, target, "seed {seed} entry {e} frame {frame}");
                        if let Some(joiner) = &c {
                            assert_eq!(
                                joiner.pose(h.id),
                                Some(pa),
                                "seed {seed} entry {e}: the late joiner"
                            );
                        }
                    }
                }
            }
        }
        // Control: simulating, a peer drew its own fall between admissions.
        assert!(
            apart > 0.5 && flown > 0.5,
            "seed {seed}: apart {apart}, flown {flown}"
        );
        assert!(!a.easing() && !b.easing());
    }
}

#[test]
fn a_late_joiner_starts_a_moving_hunk_at_its_admitted_placement() {
    for seed in 5..8 {
        let (_, entries) = log(seed);
        let entry = &entries[1];
        let mut joiner = peer(seed, PeerSettings::default());
        feed(&mut joiner, entry);
        // A body's pose reads back through conatus's f32 transform.
        for (h, _) in entry {
            let (got, want) = (joiner.pose(h.id).unwrap(), ShownPose::of(&h.placement));
            let turn: f32 = (0..4)
                .map(|k| (got.rotation[k] - want.rotation[k]).abs())
                .sum();
            assert!(
                distance(&got, &want) < 1e-4 && turn < 1e-5,
                "seed {seed}: {got:?} {want:?}"
            );
        }
        // From rest, with no velocity from the log: gravity moves only what
        // is moving, and a few steps move it little.
        joiner.advance(STEP * 6.0).unwrap();
        for (h, _) in entry {
            let moved = distance(&joiner.pose(h.id).unwrap(), &ShownPose::of(&h.placement));
            match h.rest {
                Rest::Moving => assert!(moved > 1e-3 && moved < 0.5, "seed {seed}: {moved}"),
                _ => assert!(moved < 1e-4, "seed {seed}: {moved}"),
            }
        }
    }
}

/// The path dependencies a manifest's build reaches, by manifest
/// directory, dev-dependencies left out.
fn reached(dir: &std::path::Path, out: &mut BTreeSet<std::path::PathBuf>) {
    let Ok(dir) = dir.canonicalize() else { return };
    if !out.insert(dir.clone()) {
        return;
    }
    let text = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    let mut building = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            let section = line.trim_matches(|c| c == '[' || c == ']');
            building = section == "dependencies"
                || section == "build-dependencies"
                || section.starts_with("dependencies.")
                || (section.starts_with("target.") && section.ends_with(".dependencies"));
            continue;
        }
        if !building || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.split("path = \"").nth(1) {
            let path = rest.split('"').next().unwrap();
            reached(&dir.join(path), out);
        }
    }
}

#[test]
fn neither_the_sim_nor_the_space_reaches_the_shown_pose() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let me = here.canonicalize().unwrap();
    for root in [
        "../../../cosmograph",
        "../isometer-space",
        "../isometer-core",
    ] {
        let mut out = BTreeSet::new();
        reached(&here.join(root), &mut out);
        assert!(
            out.len() > 1 || root == "../isometer-core",
            "{root} names its path dependencies"
        );
        assert!(!out.contains(&me), "{root} reaches isometer-tactile");
    }
    // Control: a crate that does reach it is seen to.
    let mut out = BTreeSet::new();
    reached(&here.join("../../../../cosmograph-host"), &mut out);
    assert!(out.contains(&me));
}

#[test]
fn a_waiting_push_wakes_a_resting_hunk_once_on_a_simulating_peer() {
    for seed in 10..12 {
        let (_, entries) = log(seed);
        let rest = entries.last().unwrap();
        // The topmost, with nothing resting on it.
        let (h, c) = rest.iter().max_by_key(|(h, _)| h.placement.at[1]).unwrap();
        let books = c.solid().count() as f32;
        let push = (h.id, [3.0 * books, 4.0 * books, 0.0]);
        let admitted: Vec<Admitted<'_>> = rest
            .iter()
            .map(|(h, c)| Admitted {
                hunk: h,
                content: c,
                mass: weigh(h, c),
                from: None,
            })
            .collect();
        let run = |settings: PeerSettings, waits: [&[(HunkId, [f32; 3])]; 2]| {
            let mut p = peer(seed, settings);
            p.admit(&admitted, &[]).unwrap();
            for waiting in waits {
                p.admit(&admitted, waiting).unwrap();
                for _ in 0..10 {
                    p.advance(STEP).unwrap();
                }
            }
            p.pose(h.id).unwrap()
        };
        let still = ShownPose::of(&h.placement);
        // Still waiting in the next entry: applied once.
        let once = run(PeerSettings::default(), [&[push], &[push]]);
        let emptied = run(PeerSettings::default(), [&[push], &[]]);
        assert_eq!(once, emptied, "seed {seed}");
        assert!(
            distance(&once, &still) > 0.2,
            "seed {seed}: the push moved it"
        );
        // Controls: a second push applies, and with the simulation off
        // nothing moves before an admission.
        let twice = run(PeerSettings::default(), [&[push], &[push, push]]);
        assert!(distance(&twice, &once) > 0.05, "seed {seed}");
        let off = PeerSettings {
            simulate: false,
            ..PeerSettings::default()
        };
        assert_eq!(run(off, [&[push], &[push]]), still, "seed {seed}");
    }
}
