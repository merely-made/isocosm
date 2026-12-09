// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The settle step budget within an act (destructible volumes brief §9,
//! §16; the hunks plan's H18): an act's hunks step at most the world's
//! budget, beside a budget too small to settle them. And the collapsing
//! wall the snap radius and the settle budget are measured on, a release
//! measurement left out of the default run.

use super::hunks::{heaped_with, played, rested};
use super::*;
use cosmograph::{hunks::Admitted, schema::EditBy};
use isometer_core::hunk::{MOTION_SCALE, Rest};
use isometer_space::{Atlas, Edit, Op, Shape, hunks::MatterTo};

#[test]
fn an_act_steps_its_hunks_within_the_worlds_settle_budget() {
    for seed in 30..33 {
        let (mut session, participant, site) = heaped_with(seed, |_| {});
        let out = crate::drive::hunk_act(&mut session, participant).unwrap();
        assert_eq!(out.len(), 1, "seed {seed}");
        rested(&session, site);
        // Control: one step is too few to settle anything.
        let (mut short, participant, site) = heaped_with(seed, |g| g.world.hunks.settle_steps = 1);
        crate::drive::hunk_act(&mut short, participant).unwrap();
        let (hunks, _) = short.sim.site_hunks(site).unwrap();
        assert!(
            hunks.iter().any(|(h, _)| h.rest == Rest::Moving),
            "seed {seed}: one step settled the heap"
        );
        assert_eq!(short.sim.moving_sites().unwrap(), vec![site]);
    }
}

/// A wall standing on the plane beside the played member, leaning over a
/// trench dug along its front and divided by full-height slots, then cut
/// free at its foot into rubble: its segments fall and topple into the
/// trench.
fn collapsing(seed: u64, radius: u32) -> (Session, Id, Id) {
    let (mut session, participant, site, top) =
        played(seed, |g| g.world.hunks.snap_radius = radius);
    let r = |domain: &str, n: u64| (cosmograph::draw(seed, domain, &[]) % n) as i64;
    let [long, tall, every] = [16 + r("long", 16), 12 + r("tall", 10), 2 + r("every", 3)];
    let [x, z] = [8 + r("x", 20), 12 + r("z", 12)];
    let thick = 2;
    let lean = (tall - 1) / every;
    let rock = session.sim.atlas().unwrap().materials().unwrap().rock;
    let mut edit = |edit: Edit, to: MatterTo| {
        session
            .command(Command::Edit {
                site,
                edit,
                by: EditBy::Dev,
                to,
            })
            .unwrap();
    };
    for k in 0..=lean {
        let rows = [k * every, ((k + 1) * every).min(tall)];
        edit(
            Edit {
                op: Op::Fill(rock),
                shape: Shape::Box {
                    min: [x, top + 1 + rows[0], z + k],
                    max: [x + long, top + 1 + rows[1], z + k + thick],
                },
            },
            MatterTo::Carver,
        );
    }
    let segments = 2 + r("segments", 3);
    for i in 1..segments {
        let at = x + long * i / segments;
        edit(
            Edit {
                op: Op::Carve,
                shape: Shape::Box {
                    min: [at, top + 2, z - 1],
                    max: [at + 1, top + 1 + tall, z + lean + thick + 1],
                },
            },
            MatterTo::Carver,
        );
    }
    let wide = 4 + r("trench", 4);
    edit(
        Edit {
            op: Op::Carve,
            shape: Shape::Box {
                min: [x - 2, top - 2, z + thick],
                max: [x + long + 2, top + 1, z + thick + wide],
            },
        },
        MatterTo::Carver,
    );
    edit(
        Edit {
            op: Op::Carve,
            shape: Shape::Box {
                min: [x - 1, top + 1, z - 1],
                max: [x + long + 1, top + 2, z + thick + 1],
            },
        },
        MatterTo::Heap,
    );
    (session, participant, site)
}

#[derive(Default)]
struct Measured {
    hunks: usize,
    rubble: usize,
    snaps: usize,
    refused: usize,
    moved: Vec<i64>,
    steps: Vec<u32>,
    boundaries: usize,
}

/// Admits the wall's fall boundary by boundary until nothing moves, and
/// measures each snap's distance from where the hunk was handed back, its
/// refusals, and the steps the site took to sleep.
fn measure(session: &mut Session, participant: Id, site: Id, into: &mut Measured) {
    let budget = crate::drive::hunk_steps(&session.sim);
    let (made, _) = session.sim.site_hunks(site).unwrap();
    let under = session.sim.genesis().world.hunks.rubble_under as usize;
    into.hunks += made.len();
    into.rubble += made
        .iter()
        .filter(|(_, c)| c.solid().count() < under)
        .count();
    for _ in 0..8 {
        if session.sim.moving_sites().unwrap().is_empty() {
            return;
        }
        into.boundaries += 1;
        let (moved, taken) = crate::drive::hunks::stepped(&session.sim, site, budget).unwrap();
        into.steps.push(taken);
        let out = session
            .command(Command::AdmitHunks {
                site,
                moved: moved.clone(),
            })
            .unwrap();
        let admitted: Vec<Admitted> = serde_json::from_str(&out).unwrap();
        let (now, _) = session.sim.site_hunks(site).unwrap();
        for (m, a) in moved.iter().zip(&admitted) {
            if !m.asleep {
                continue;
            }
            into.snaps += 1;
            if a.refused.is_some() {
                into.refused += 1;
                continue;
            }
            let h = now.iter().find(|(h, _)| h.id == m.id).unwrap();
            let d = (0..3)
                .map(|k| (h.0.placement.at[k] - m.placement.at[k]).abs())
                .max()
                .unwrap();
            into.moved.push((d + MOTION_SCALE - 1) / MOTION_SCALE);
        }
    }
    let _ = participant;
    panic!("the wall still moves after eight boundaries");
}

#[test]
#[ignore = "a release measurement: the snap radius and settle budget on collapsing walls"]
fn measure_snap_refusals_and_settle_steps_on_a_collapsing_wall() {
    for radius in [2, 4, 8, 16] {
        let mut m = Measured::default();
        for seed in 0..16 {
            let (mut session, participant, site) = collapsing(seed, radius);
            measure(&mut session, participant, site, &mut m);
            rested(&session, site);
        }
        m.moved.sort_unstable();
        m.steps.sort_unstable();
        let at = |v: &[i64], q: usize| v.get(v.len().saturating_sub(1) * q / 100).copied();
        let st = |q: usize| {
            m.steps
                .get(m.steps.len().saturating_sub(1) * q / 100)
                .copied()
        };
        eprintln!(
            "H18 wall, snap radius {radius}: {} hunks ({} rubble), {} snaps, {} refused; snap distance cells p50 {:?} p95 {:?} max {:?}; steps to sleep p50 {:?} p95 {:?} max {:?}; boundaries {}",
            m.hunks,
            m.rubble,
            m.snaps,
            m.refused,
            at(&m.moved, 50),
            at(&m.moved, 95),
            m.moved.last(),
            st(50),
            st(95),
            m.steps.last(),
            m.boundaries,
        );
    }
}
