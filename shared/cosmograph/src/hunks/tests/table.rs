// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The table side in the sim (the hunks plan's H16), over seeded draws: the
//! same table acts with the sim off make the same volume and the same
//! receipts, while the sim books every hunk they make and keeps its total;
//! the undo of any drawn act restores the volume it found; and of two GMs'
//! commits previewed at one revision the later is refused as stale where
//! they meet, in log order.

use super::*;
use crate::{Command, Execution, Session};
use isometer_space::board::Board;
use isometer_space::table::{Receipt, TableAct};
use isometer_space::{hunks::MatterTo, volume::Volume};

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    crate::draw(seed, domain, values) % n
}

/// A drawn prefab of rock and soil, up to 4 a side.
fn prefab(seed: u64, i: u64, f: &Fixture) -> HunkContent {
    let size = [0, 1, 2].map(|k| 1 + r(seed, "size", &[i, k], 4) as u32);
    HunkContent::from_fn(size, |v| {
        match r(
            seed,
            "cell",
            &[i, u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
            4,
        ) {
            0 => 0,
            1 => f.soil,
            _ => f.rock,
        }
    })
}

fn turn(seed: u64, i: u64) -> CubeRotation {
    CubeRotation::all()
        .nth(r(seed, "turn", &[i], 24) as usize)
        .unwrap()
}

/// The `i`th drawn act: brushes that carve to the hand or a heap or fill,
/// lifts, prefabs, arrangements, welds and removals.
fn drawn(seed: u64, i: u64, f: &Fixture, hunks: &[(HunkId, bool)]) -> TableAct {
    let (x, z) = (
        8 + r(seed, "x", &[i], 48) as i64,
        8 + r(seed, "z", &[i], 48) as i64,
    );
    let y = f.top;
    let radius = 1 + r(seed, "radius", &[i], 3);
    let any =
        (!hunks.is_empty()).then(|| hunks[r(seed, "pick", &[i], hunks.len() as u64) as usize]);
    match r(seed, "kind", &[i], 7) {
        0 | 1 => TableAct::Brush {
            edit: Edit {
                op: Op::Carve,
                shape: Shape::Sphere {
                    centre: [x, y, z],
                    radius,
                },
            },
            content: None,
            to: if r(seed, "heap", &[i], 2) == 0 {
                MatterTo::Carver
            } else {
                MatterTo::Heap
            },
        },
        2 => TableAct::Brush {
            edit: Edit {
                op: Op::Fill(f.rock),
                shape: Shape::Box {
                    min: [x, y + 1, z],
                    max: [x + 3, y + 1 + radius as i64, z + 2],
                },
            },
            content: None,
            to: MatterTo::Carver,
        },
        3 => TableAct::Lift {
            shape: Shape::Box {
                min: [x, y - 1, z],
                max: [x + 2, y + 1, z + 3],
            },
        },
        4 => TableAct::Spawn {
            content: prefab(seed, i, f),
            rotation: turn(seed, i),
            at: [x, y + 4, z],
        },
        5 => match any {
            Some((hunk, _)) => TableAct::Arrange {
                hunk,
                rotation: turn(seed, i),
                at: [x, y + 6, z],
            },
            None => TableAct::Spawn {
                content: prefab(seed, i, f),
                rotation: turn(seed, i),
                at: [x, y + 4, z],
            },
        },
        _ => match any {
            Some((hunk, true)) if r(seed, "weld", &[i], 2) == 0 => TableAct::Weld { hunk },
            Some((hunk, _)) => TableAct::Remove { hunk },
            None => TableAct::Lift {
                shape: Shape::Sphere {
                    centre: [x, y, z],
                    radius,
                },
            },
        },
    }
}

fn hunks_of(sim: &Simulation, site: Id) -> Vec<(HunkId, bool)> {
    let view = View::over(&sim.genesis, &sim.state.sites).unwrap();
    sim.state
        .hunks
        .get(&site)
        .map(|t| {
            t.all(&view, site)
                .unwrap()
                .into_values()
                .map(|h| (h.id, matches!(h.rest, Rest::Resting { .. })))
                .collect()
        })
        .unwrap_or_default()
}

fn whole(sim: &Simulation, site: Id) -> Volume {
    sim.volume(site, [0; 2], [64; 2], 8).unwrap()
}

fn session(f: &Fixture) -> Session {
    Session::new((*f.sim.genesis).clone(), Execution::Individuals).unwrap()
}

fn holds(sim: &Simulation) {
    assert_eq!(matter(&sim.state, &sim.genesis.rules), sim.conserved);
}

#[test]
fn the_same_table_acts_with_the_sim_off_make_the_same_volume() {
    let mut kept = 0;
    for seed in 0..4 {
        let f = world(seed);
        let mut s = session(&f);
        let genesis = s.sim.genesis.clone();
        let sites = s.sim.state.sites.clone();
        let atlas = View::over(&genesis, &sites).unwrap();
        let settings = genesis.world.hunks;
        let weight = |m: u8| {
            genesis
                .world
                .materials
                .get(usize::from(m))
                .and_then(|x| x.density)
                .unwrap_or(1)
        };
        let mut board = Board::default();
        let by = EditBy::Seat(f.actor);
        for i in 0..18 {
            let act = drawn(seed, i, &f, &hunks_of(&s.sim, f.site));
            let on = s.command(Command::Table {
                site: f.site,
                act: act.clone(),
                by,
                seen: None,
            });
            let off = board.act(&atlas, f.site, &act, &settings, &weight, None);
            match (on, off) {
                (Ok(on), Ok(off)) => {
                    kept += 1;
                    let on: Receipt = serde_json::from_str(&on).unwrap();
                    assert_eq!(on, off, "seed {seed} act {i}: the receipts differ");
                },
                (Err(_), Err(_)) => {},
                (on, off) => panic!("seed {seed} act {i} {act:?}: sim {on:?}, board {off:?}"),
            }
            let off = board.volume(&atlas, f.site, [0; 2], [64; 2], 8).unwrap();
            assert!(
                whole(&s.sim, f.site).same_cells(&off),
                "seed {seed} act {i}: the volumes differ"
            );
            holds(&s.sim);
        }
        // The sim booked every hunk the acts made, and a board's hunks are
        // unbooked: switching on replays its acts, which books them.
        for (id, _) in hunks_of(&s.sim, f.site) {
            let content = {
                let t = &s.sim.state.hunks[&f.site];
                t.content(&atlas, t.get(&atlas, f.site, id).unwrap().unwrap().content)
                    .unwrap()
                    .clone()
            };
            let cells =
                books::of_cells(&books::counts(&content), &genesis.world.materials).unwrap();
            assert_eq!(
                super::super::held(&s.sim.state, f.site, id),
                cells,
                "seed {seed}: hunk {id:?}'s books"
            );
        }
    }
    assert!(kept >= 40, "only {kept} acts kept");
}

#[test]
fn undo_of_any_drawn_act_restores_the_prior_volume() {
    let mut undone = 0;
    for seed in 0..4 {
        let f = world(seed);
        let mut s = session(&f);
        let by = EditBy::Seat(f.actor);
        for i in 0..18 {
            let act = drawn(seed, i, &f, &hunks_of(&s.sim, f.site));
            let before = whole(&s.sim, f.site);
            if s.command(Command::Table {
                site: f.site,
                act,
                by,
                seen: None,
            })
            .is_err()
            {
                continue;
            }
            let entry = s.entries.last().unwrap().id.clone();
            let after = whole(&s.sim, f.site);
            let mut trial = s.clone();
            trial.command(Command::Undo { entry, by }).unwrap();
            assert!(
                whole(&trial.sim, f.site).same_cells(&before),
                "seed {seed} act {i}: undo"
            );
            holds(&trial.sim);
            let redo = trial.entries.last().unwrap().id.clone();
            trial.command(Command::Undo { entry: redo, by }).unwrap();
            assert!(
                whole(&trial.sim, f.site).same_cells(&after),
                "seed {seed} act {i}: redo"
            );
            holds(&trial.sim);
            undone += 1;
        }
        // An undo is refused once what its act changed has changed.
        let [x, z] = [20, 20];
        let carve = TableAct::Brush {
            edit: Edit {
                op: Op::Carve,
                shape: Shape::Sphere {
                    centre: [x, f.top, z],
                    radius: 2,
                },
            },
            content: None,
            to: MatterTo::Carver,
        };
        s.command(Command::Table {
            site: f.site,
            act: carve,
            by,
            seen: None,
        })
        .unwrap();
        let entry = s.entries.last().unwrap().id.clone();
        let fill = TableAct::Brush {
            edit: Edit {
                op: Op::Fill(f.rock),
                shape: Shape::Sphere {
                    centre: [x, f.top, z],
                    radius: 1,
                },
            },
            content: None,
            to: MatterTo::Carver,
        };
        s.command(Command::Table {
            site: f.site,
            act: fill,
            by,
            seen: None,
        })
        .unwrap();
        let err = s.command(Command::Undo { entry, by }).unwrap_err();
        assert!(err.starts_with("stale"), "seed {seed}: {err}");
    }
    assert!(undone >= 40, "only {undone} acts undone");
}

#[test]
fn two_gms_commits_from_one_revision_resolve_by_log_order() {
    for seed in 0..6 {
        let f = world(seed);
        let mut s = session(&f);
        let (a, b) = (EditBy::Seat(f.actor), EditBy::Seat(f.actor + 1));
        let (x, z) = (
            10 + r(seed, "x", &[], 30) as i64,
            10 + r(seed, "z", &[], 30) as i64,
        );
        let lift = |x: i64| TableAct::Lift {
            shape: Shape::Box {
                min: [x, f.top - 1, z],
                max: [x + 3, f.top + 1, z + 3],
            },
        };
        let fill = TableAct::Brush {
            edit: Edit {
                op: Op::Fill(f.soil),
                shape: Shape::Box {
                    min: [x, f.top - 1, z],
                    max: [x + 2, f.top + 2, z + 2],
                },
            },
            content: None,
            to: MatterTo::Carver,
        };
        let seen_a = s.sim.preview_table(f.site, &lift(x), a).unwrap();
        let seen_b = s.sim.preview_table(f.site, &fill, b).unwrap();
        let seen_c = s.sim.preview_table(f.site, &lift(x + 20), b).unwrap();
        s.command(Command::Table {
            site: f.site,
            act: lift(x),
            by: a,
            seen: Some(seen_a),
        })
        .unwrap();
        let before = s.sim.state.clone();
        let err = s
            .command(Command::Table {
                site: f.site,
                act: fill,
                by: b,
                seen: Some(seen_b),
            })
            .unwrap_err();
        assert!(err.starts_with("stale"), "seed {seed}: {err}");
        assert_eq!(
            s.sim.state, before,
            "seed {seed}: a stale commit changed the world"
        );
        s.command(Command::Table {
            site: f.site,
            act: lift(x + 20),
            by: b,
            seen: Some(seen_c),
        })
        .unwrap();
        holds(&s.sim);
    }
}
