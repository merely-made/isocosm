// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H5's checks over seeded draws (the hunks plan): the point test agrees
//! with the cell test at cell centres; splits are the same whatever order
//! bricks are visited in and on every run; islands are the store's and not
//! a window's; a flood at its budget anchors; a child over the cap divides
//! into joined pieces; weld then lift returns the content; and voxels are
//! conserved by material across every operation. Each beside a control.

use super::split::components_visiting;
use super::*;
use crate::draw;
use crate::edit::{SiteRule, inside, written};
use crate::fixture::Grid;
use crate::store::{self, Baseline, SiteStore};
use isometer_core::hunk::{
    CubeRotation, JointKind, MOTION_SCALE, Orientation, Placement, Rest, Settings, Support,
};

const SIDE: u64 = 64;
const RETAIN: usize = 64;
const ROCK: u8 = 3;

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    draw(seed, domain, values) % n
}

fn weight(m: u8) -> u64 {
    u64::from(m) + 1
}

/// Drawn content up to `most` a side, about two thirds solid.
fn holed(seed: u64, i: u64, most: u64) -> HunkContent {
    let size = [0, 1, 2].map(|k| 1 + r(seed, "size", &[i, k], most) as u32);
    HunkContent::from_fn(size, |v| {
        match r(
            seed,
            "cell",
            &[i, u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
            6,
        ) {
            0 | 1 => 0,
            d => 1 + d as u8,
        }
    })
}

fn turn(seed: u64, i: u64) -> CubeRotation {
    CubeRotation::all()
        .nth(r(seed, "turn", &[i], 24) as usize)
        .unwrap()
}

/// A hunk's world cells, from its placement whatever its rest.
fn world(hunk: &Hunk, content: &HunkContent) -> BTreeSet<[i64; 3]> {
    let (r, origin) = hunk.placement.on_grid(hunk.pivot).unwrap();
    content
        .solid()
        .map(|(v, _)| {
            let c = r.cell(v.map(i64::from));
            [0, 1, 2].map(|k| origin[k] + c[k])
        })
        .collect()
}

fn resting(id: HunkId, content: &HunkContent, rotation: CubeRotation, origin: [i64; 3]) -> Hunk {
    Hunk {
        id,
        content: content.volume_ref(),
        pivot: [0; 3],
        placement: Placement {
            at: origin.map(|c| c * MOTION_SCALE),
            orientation: Orientation::Cube(rotation),
        },
        rest: Rest::Resting {
            on: Support::Ground,
        },
        cause: None,
        origin: None,
        revision: 0,
    }
}

/// Per material: solid store cells in the box `lo..hi` of `site`, and every
/// hunk voxel of every table.
fn tally(
    grid: &Grid,
    stores: &BTreeMap<SiteId, SiteStore<u8>>,
    tables: &BTreeMap<SiteId, HunkTable>,
    site: SiteId,
    lo: [i64; 3],
    hi: [i64; 3],
) -> BTreeMap<u8, u64> {
    let mut out = BTreeMap::new();
    let baseline = Baseline::of(grid, site).unwrap();
    let empty = store::empty(0);
    let held = stores.get(&site).unwrap_or(&empty);
    for x in lo[0]..hi[0] {
        for y in lo[1]..hi[1] {
            for z in lo[2]..hi[2] {
                let m = store::material(held, &baseline, [x, y, z]);
                if m > 1 {
                    *out.entry(m).or_insert(0) += 1;
                }
            }
        }
    }
    for (s, table) in tables {
        for hunk in table.all(grid, *s).unwrap().into_values() {
            for (_, m) in table.content(grid, hunk.content).unwrap().solid() {
                *out.entry(m).or_insert(0) += 1;
            }
        }
    }
    out
}

#[test]
fn the_point_test_at_cell_centres_is_the_cell_test() {
    let mut checked = 0;
    for seed in 0..4 {
        let mut grid = Grid::drawn(seed, 2, 2, SIDE, false);
        let mut shapes: Vec<Edit> = crate::edit::tests::edits(seed, &grid, 12)
            .into_iter()
            .map(|(_, e)| e)
            .collect();
        let content = holed(seed, 0, 6);
        grid.contents.insert(content.volume_ref(), content.clone());
        shapes.push(Edit {
            op: Op::Carve,
            shape: Shape::Content {
                content: content.volume_ref(),
                at: [20, 30, 20],
                rotation: turn(seed, 0),
                flipped: seed % 2 == 0,
            },
        });
        shapes.push(Edit {
            op: Op::Carve,
            shape: Shape::OrientedBox {
                centre: [41, 61, 43],
                half: [3, 5, 2],
                orientation: isometer_core::hunk::Quat::normalized([5, 1, -2, 3])
                    .unwrap()
                    .canonical(),
            },
        });
        shapes.push(Edit {
            op: Op::Carve,
            shape: Shape::Wall {
                points: vec![[10, 30, 10], [16, 32, 13], [18, 29, 20]],
                thickness: 3,
                height: 4,
            },
        });
        let m = grid.materials().unwrap();
        for e in &shapes {
            let carve = Edit {
                op: if matches!(e.shape, Shape::Content { .. }) {
                    Op::Stamp
                } else {
                    Op::Carve
                },
                shape: e.shape.clone(),
            };
            let held = carve.shape.held(&grid).unwrap();
            let [lo, hi] = carve.shape.extent(&grid).unwrap();
            for x in lo[0] - 1..hi[0] + 1 {
                for z in lo[2] - 1..hi[2] + 1 {
                    let runs = written(&carve, held, m, x, z);
                    for y in lo[1] - 1..hi[1] + 1 {
                        let cell = runs.iter().any(|(run, _)| (run[0]..run[1]).contains(&y));
                        let p = [x, y, z].map(|c| 2 * i128::from(c) + 1);
                        assert_eq!(
                            inside(&carve.shape, held, p, 1),
                            cell,
                            "{:?} at {x},{y},{z}",
                            carve.shape
                        );
                        let fine = p.map(|c| c * i128::from(MOTION_SCALE));
                        assert_eq!(
                            inside(&carve.shape, held, fine, i128::from(MOTION_SCALE)),
                            cell
                        );
                        checked += u32::from(cell);
                    }
                }
            }
        }
    }
    assert!(checked > 0, "no cell was inside any drawn shape");
}

#[test]
fn a_split_is_the_same_whatever_order_bricks_are_visited_and_on_every_run() {
    let settings = Settings::default();
    let mut splits = 0;
    for seed in 10..16 {
        let content = holed(seed, 1, 20);
        let g = content.grid();
        let n = (g[0] * g[1] * g[2]) as u64;
        let mut order: Vec<usize> = (0..n as usize).collect();
        let reference = components(&content, settings.connectivity);
        for round in 0..4 {
            order.sort_by_key(|i| draw(seed, "order", &[round, *i as u64]));
            assert_eq!(
                components_visiting(&content, settings.connectivity, &order),
                reference
            );
        }
        splits += u32::from(reference.len() > 1);
        // The same carve on the same table twice gives the same table.
        let grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let run = || {
            let mut grid = grid.clone();
            grid.contents.insert(content.volume_ref(), content.clone());
            let mut tables = BTreeMap::new();
            let table: &mut HunkTable = tables.entry(0).or_default();
            let id = table.allocate().unwrap();
            let hunk = resting(id, &content, turn(seed, 1), [20, 40, 20]);
            table.put(&grid, 0, hunk, content.clone()).unwrap();
            let cut = Edit {
                op: Op::Carve,
                shape: Shape::Sphere {
                    centre: [26, 46, 26],
                    radius: 2 + r(seed, "radius", &[], 4),
                },
            };
            carve(
                &grid,
                0,
                &cut,
                None,
                &BTreeMap::new(),
                &mut tables,
                &settings,
                &weight,
                None,
                MatterTo::Heap,
            )
            .unwrap();
            tables
        };
        assert_eq!(run(), run());
    }
    assert!(splits > 0, "no drawn content had two components");
}

/// A 3 by 3 pillar of rock filled up from the ground at `[x, z]`, `tall`
/// cells over the highest soil around it, with a gap carved `gap` cells
/// over that soil: the part above the gap is an island.
fn pillar(
    grid: &Grid,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    x: i64,
    z: i64,
    tall: i64,
    gap: i64,
) -> (Vec<[i64; 3]>, BTreeSet<[i64; 3]>) {
    let rule = SiteRule::of(grid, 0).unwrap();
    let tops = |lo: i64, hi: i64| {
        (lo..hi)
            .flat_map(move |dx| (lo..hi).map(move |dz| (dx, dz)))
            .map(|(dx, dz)| rule.top(x + dx, z + dz))
    };
    let low = tops(0, 3).min().unwrap();
    let top = tops(-2, 5).max().unwrap();
    let fill = Edit {
        op: Op::Fill(ROCK),
        shape: Shape::Box {
            min: [x, low + 1, z],
            max: [x + 3, top + 1 + tall, z + 3],
        },
    };
    store::write(grid, stores, 0, &fill, RETAIN).unwrap();
    let cut = Edit {
        op: Op::Carve,
        shape: Shape::Box {
            min: [x - 1, top + gap, z - 1],
            max: [x + 4, top + gap + 1, z + 4],
        },
    };
    let patches = store::write(grid, stores, 0, &cut, RETAIN).unwrap();
    let opened = opened(grid, &patches).unwrap();
    let cells: Vec<[i64; 3]> = opened[&0].iter().map(|(c, _)| *c).collect();
    let mut island = BTreeSet::new();
    for y in top + gap + 1..top + 1 + tall {
        for dx in 0..3 {
            for dz in 0..3 {
                island.insert([x + dx, y, z + dz]);
            }
        }
    }
    (cells, island)
}

#[test]
fn an_island_is_the_stores_and_a_flood_at_its_budget_anchors() {
    for seed in 20..26 {
        let grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let mut stores = BTreeMap::new();
        let [x, z] = [0, 1].map(|k| 10 + r(seed, "at", &[k], 40) as i64);
        let tall = 6 + r(seed, "tall", &[], 6) as i64;
        let (cut, expected) = pillar(&grid, &mut stores, x, z, tall, 2);
        let settings = Settings::default();
        let found = islands(
            &grid,
            0,
            &stores[&0],
            &cut,
            settings.connectivity,
            settings.flood_budget,
        )
        .unwrap();
        assert_eq!(found.len(), 1, "seed {seed}");
        let cells: BTreeSet<[i64; 3]> = found[0].iter().map(|(c, _)| *c).collect();
        assert_eq!(cells, expected);
        // The seeds' order changes nothing.
        let mut shuffled = cut.clone();
        shuffled.sort_by_key(|c| draw(seed, "seed", &[c[0] as u64, c[1] as u64, c[2] as u64]));
        assert_eq!(
            islands(
                &grid,
                0,
                &stores[&0],
                &shuffled,
                settings.connectivity,
                settings.flood_budget
            )
            .unwrap(),
            found
        );
        // At a budget below the island's size, it holds.
        let small = expected.len() as u64 - 1;
        assert!(
            islands(&grid, 0, &stores[&0], &cut, settings.connectivity, small)
                .unwrap()
                .is_empty()
        );
        // Lifted, it reads the same through any window over it.
        let mut tables = BTreeMap::new();
        let opened = BTreeMap::from([(0, cut.iter().map(|c| (*c, 0)).collect::<Vec<_>>())]);
        let lifted = lift_islands(
            &grid,
            &opened,
            &mut stores,
            &mut tables,
            &settings,
            &weight,
            None,
            RETAIN,
        )
        .unwrap();
        assert_eq!(lifted.islands.len(), 1);
        for (min, max) in [
            ([x - 4, z - 4], [x + 8, z + 8]),
            ([x, z], [x + 3, z + 3]),
            ([0, 0], [SIDE as i64; 2]),
        ] {
            let v = crate::volume::Volume::stored(&grid, 0, min, max, 16, &stores[&0]).unwrap();
            assert!(expected.iter().all(|c| v.material(*c) == Some(0)));
        }
        // Control: with no gap carved the pillar is anchored.
        let mut whole = BTreeMap::new();
        let rule = SiteRule::of(&grid, 0).unwrap();
        let (low, top) = (rule.top(x, z).min(rule.top(x + 2, z + 2)), rule.top(x, z));
        let fill = Edit {
            op: Op::Fill(ROCK),
            shape: Shape::Box {
                min: [x, low - 2, z],
                max: [x + 3, top + 1 + tall, z + 3],
            },
        };
        store::write(&grid, &mut whole, 0, &fill, RETAIN).unwrap();
        let nick = Edit {
            op: Op::Carve,
            shape: Shape::Box {
                min: [x, top + 4, z],
                max: [x + 1, top + 5, z + 1],
            },
        };
        let p = store::write(&grid, &mut whole, 0, &nick, RETAIN).unwrap();
        let nicked: Vec<[i64; 3]> = super::opened(&grid, &p).unwrap()[&0]
            .iter()
            .map(|(c, _)| *c)
            .collect();
        assert!(
            islands(
                &grid,
                0,
                &whole[&0],
                &nicked,
                settings.connectivity,
                settings.flood_budget
            )
            .unwrap()
            .is_empty()
        );
    }
}

#[test]
fn a_child_over_the_cap_divides_into_pieces_joined_fixed() {
    let settings = Settings {
        size_cap: 8,
        ..Settings::default()
    };
    for seed in 30..34 {
        let size = [0, 1, 2].map(|k| 9 + r(seed, "big", &[k], 14) as u32);
        let content = HunkContent::from_fn(size, |_| ROCK);
        let mut table = HunkTable::default();
        let id = table.allocate().unwrap();
        let hunk = resting(id, &content, turn(seed, 2), [20, 40, 20]);
        let child = Child {
            hunk: hunk.clone(),
            content: content.clone(),
            offset: [0; 3],
        };
        let done = divide(&mut table, child, &settings, &weight).unwrap();
        let pieces = size.iter().map(|s| s.div_ceil(8)).product::<u32>() as usize;
        assert_eq!(done.children.len(), pieces, "seed {seed}");
        assert!(
            done.children
                .iter()
                .all(|c| c.content.size.iter().all(|s| *s <= 8))
        );
        let voxels: usize = done
            .children
            .iter()
            .map(|c| c.content.solid().count())
            .sum();
        assert_eq!(voxels, content.solid().count());
        assert!(done.joints.iter().all(|j| j.kind == JointKind::Fixed));
        // The joints connect every piece.
        let mut reached = BTreeSet::from([done.children[0].hunk.id]);
        loop {
            let before = reached.len();
            for j in &done.joints {
                let (Anchor::Hunk(a, _), Anchor::Hunk(b, _)) = (j.a, j.b) else {
                    continue;
                };
                if reached.contains(&a) || reached.contains(&b) {
                    reached.extend([a, b]);
                }
            }
            if reached.len() == before {
                break;
            }
        }
        assert_eq!(reached.len(), pieces);
        // Every voxel keeps its world cell.
        let mut cells: BTreeSet<[i64; 3]> = BTreeSet::new();
        for c in &done.children {
            cells.extend(world(&c.hunk, &c.content));
        }
        assert_eq!(cells, world(&hunk, &content));
        // Control: within the cap it stays whole.
        let wide = Settings {
            size_cap: 64,
            ..settings
        };
        let child = Child {
            hunk,
            content,
            offset: [0; 3],
        };
        assert_eq!(
            divide(&mut table, child, &wide, &weight)
                .unwrap()
                .children
                .len(),
            1
        );
    }
}

use isometer_core::hunk::Anchor;

#[test]
fn weld_then_lift_returns_the_same_content_and_matter_is_conserved() {
    let settings = Settings::default();
    for seed in 40..46 {
        let mut grid = Grid::drawn(seed, 1, 1, SIDE, false);
        let size = [0, 1, 2].map(|k| 2 + r(seed, "size", &[k], 4) as u32);
        let content = HunkContent::from_fn(size, |v| 2 + ((v[0] + v[1] + v[2]) % 2) as u8);
        grid.contents.insert(content.volume_ref(), content.clone());
        let rotation = turn(seed, 3);
        let [x, z] = [0, 1].map(|k| 16 + r(seed, "spot", &[k], 30) as i64);
        let high = SiteRule::of(&grid, 0).unwrap().top(x, z) + 12;
        let (lo, hi) = ([x - 12, high - 30, z - 12], [x + 14, high + 14, z + 14]);
        let mut stores: BTreeMap<SiteId, SiteStore<u8>> = BTreeMap::new();
        let mut tables: BTreeMap<SiteId, HunkTable> = BTreeMap::new();
        let id = tables.entry(0).or_default().allocate().unwrap();
        let hunk = resting(id, &content, rotation, [x, high, z]);
        tables
            .get_mut(&0)
            .unwrap()
            .put(&grid, 0, hunk, content.clone())
            .unwrap();
        let start = tally(&grid, &stores, &tables, 0, lo, hi);
        let (stamp, _) = weld(&grid, 0, id, &mut stores, &mut tables, RETAIN).unwrap();
        assert!(tables[&0].all(&grid, 0).unwrap().is_empty());
        assert_eq!(
            tally(&grid, &stores, &tables, 0, lo, hi),
            start,
            "seed {seed}: weld"
        );
        let lifted = lift(
            &grid,
            0,
            &stamp,
            Some(&content),
            &mut stores,
            &mut tables,
            &settings,
            &weight,
            None,
            RETAIN,
        )
        .unwrap();
        assert_eq!(
            tally(&grid, &stores, &tables, 0, lo, hi),
            start,
            "seed {seed}: lift"
        );
        assert_eq!(lifted.made.len(), 1);
        let back = tables[&0].get(&grid, 0, lifted.made[0].1).unwrap().unwrap();
        assert_eq!(back.content, content.volume_ref(), "seed {seed}");
        // A carve with heap conserves too; with the carver's share counted.
        let target = *world(&back, &content).iter().next().unwrap();
        let cut = Edit {
            op: Op::Carve,
            shape: Shape::Sphere {
                centre: target,
                radius: 1 + r(seed, "r", &[], 2),
            },
        };
        let mut moved = BTreeMap::new();
        for (to, tag) in [(MatterTo::Heap, 0), (MatterTo::Carver, 1)] {
            let (mut s, mut t) = (stores.clone(), tables.clone());
            let held = t.clone();
            let done = carve(
                &grid, 0, &cut, None, &s, &mut t, &settings, &weight, None, to,
            )
            .unwrap();
            let patches = store::write(&grid, &mut s, 0, &cut, RETAIN).unwrap();
            let open = opened(&grid, &patches).unwrap();
            let heaped = if to == MatterTo::Heap {
                heap(&grid, &open, &mut t, &settings, &weight, None).unwrap()
            } else {
                Carved::default()
            };
            let mut now = tally(&grid, &s, &t, 0, lo, hi);
            if tag == 1 {
                for counts in done.cut.values() {
                    for (m, n) in counts {
                        *now.entry(*m).or_insert(0) += n;
                    }
                }
                for (_, cells) in &open {
                    for (_, m) in cells {
                        *now.entry(*m).or_insert(0) += 1;
                    }
                }
            }
            assert_eq!(now, start, "seed {seed} {to:?}");
            moved.insert(tag, (done, heaped, held));
        }
        // Control: the carve cut something.
        assert!(
            !moved[&1].0.cut.is_empty(),
            "seed {seed}: the carve missed the hunk"
        );
    }
}
