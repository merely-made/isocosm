// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H14 over drawn worlds, each beside a control: a
//! section's damage moves and turns with its hunk and divides at a split;
//! emptying a section leaves its matter as hunks and rubble with the total
//! held; a fill takes only the cells its mode names; a shift moves the
//! ground cell for cell.

use super::*;
use crate::hunks::{FillMode, SectionGrid, SectionHit, SectionKey, WorldEffect};
use std::collections::BTreeMap;

const CPS: u32 = 4;

fn grid() -> SectionGrid {
    SectionGrid {
        origin: [0; 3],
        cells_per_square: CPS,
    }
}

fn resting() -> Rest {
    Rest::Resting {
        on: Support::Ground,
    }
}

/// A rock block two sections long along x, resting at a drawn place.
fn block(seed: u64, f: &mut Fixture) -> (HunkId, [i64; 3]) {
    let content = HunkContent::from_fn([8, 4, 4], |_| f.rock);
    let at = [
        16 + draw(seed, "x", 24) as i64,
        f.top + 1,
        16 + draw(seed, "z", 24) as i64,
    ];
    (f.put(&content, at, resting(), None), at)
}

fn over(min: [i64; 3], max: [i64; 3]) -> Shape {
    Shape::Box { min, max }
}

fn left(f: &Fixture) -> BTreeMap<SectionKey, u64> {
    f.sim
        .state
        .sections
        .get(&f.site)
        .map(|s| s.left.clone())
        .unwrap_or_default()
}

#[test]
fn a_sections_damage_moves_and_turns_with_its_hunk() {
    for seed in 200..206 {
        let mut f = world(seed);
        let (id, at) = block(seed, &mut f);
        let first = SectionKey::Hunk {
            hunk: id,
            section: [0, 0, 0],
        };
        let second = SectionKey::Hunk {
            hunk: id,
            section: [1, 0, 0],
        };
        let met = f
            .sim
            .sections_in(f.site, grid(), &over(at, [at[0] + 2, at[1] + 4, at[2] + 4]))
            .unwrap();
        assert_eq!(
            met.iter().map(|s| s.key).collect::<Vec<_>>(),
            vec![first],
            "seed {seed}"
        );
        assert_eq!(met[0].cells.len(), 64);
        let hit = |damage| SectionHit {
            key: first,
            hit_points: 18,
            damage,
        };
        let by = EditBy::Actor(f.actor);
        assert!(
            f.sim
                .strike(f.site, grid(), &[hit(5)], by)
                .unwrap()
                .is_empty()
        );
        assert_eq!(left(&f).get(&first), Some(&13));
        // Turned a drawn quarter about y and moved: its first section's
        // voxels lie elsewhere, and its damage is still theirs.
        let turns: Vec<CubeRotation> = CubeRotation::all().collect();
        let r = turns[draw(seed, "turn", turns.len() as u64) as usize];
        let mut table = f.table();
        let view = View::over(&f.sim.genesis, &f.sim.state.sites).unwrap();
        let mut hunk = table.get(&view, f.site, id).unwrap().unwrap();
        let content = table.content(&view, hunk.content).unwrap().clone();
        hunk.placement = Placement {
            at: [at[0] + 20, at[1] + 8, at[2] + 3].map(|v| v * MOTION_SCALE),
            orientation: Orientation::Cube(r),
        };
        table
            .put(&view, f.site, hunk.clone(), content.clone())
            .unwrap();
        f.sim.state.hunks.insert(f.site, table);
        let cells: Vec<[i64; 3]> = hunk
            .footprint(&content)
            .unwrap()
            .into_iter()
            .zip(content.solid())
            .filter(|(_, (v, _))| v[0] < 4)
            .map(|((c, _), _)| c)
            .collect();
        let lo = [0, 1, 2].map(|k| cells.iter().map(|c| c[k]).min().unwrap());
        let hi = [0, 1, 2].map(|k| cells.iter().map(|c| c[k] + 1).max().unwrap());
        let met: Vec<SectionKey> = f
            .sim
            .sections_in(f.site, grid(), &over(lo, hi))
            .unwrap()
            .into_iter()
            .map(|s| s.key)
            .filter(|k| matches!(k, SectionKey::Hunk { .. }))
            .collect();
        assert_eq!(
            met,
            vec![first],
            "seed {seed}: the same voxels, the same section"
        );
        f.sim.strike(f.site, grid(), &[hit(5)], by).unwrap();
        assert_eq!(
            left(&f).get(&first),
            Some(&8),
            "seed {seed}: the damage went with it"
        );
        // Control: the section never struck is whole.
        assert_eq!(left(&f).get(&second), None);
        f.holds();
    }
}

#[test]
fn a_split_gives_each_child_the_damage_of_the_sections_it_holds() {
    for seed in 210..218 {
        let mut f = world(seed);
        let (id, at) = block(seed, &mut f);
        let keys = [[0, 0, 0], [1, 0, 0]].map(|section| SectionKey::Hunk { hunk: id, section });
        let hits = [
            SectionHit {
                key: keys[0],
                hit_points: 18,
                damage: 5,
            },
            SectionHit {
                key: keys[1],
                hit_points: 18,
                damage: 10,
            },
        ];
        f.sim.strike(f.site, grid(), &hits, EditBy::Dev).unwrap();
        // A cut one cell wide at a drawn column parts the block in two.
        let cut = 1 + draw(seed, "cut", 6) as i64;
        let slit = Edit {
            op: Op::Carve,
            shape: over(
                [at[0] + cut, at[1], at[2]],
                [at[0] + cut + 1, at[1] + 4, at[2] + 4],
            ),
        };
        let total = f.sim.conserved;
        f.sim
            .edit_as(f.site, slit, EditBy::Dev, MatterTo::Carver)
            .unwrap();
        f.holds();
        let parent_left = |x: i64| if x < 4 { 13 } else { 8 };
        let (hunks, _) = f.sim.site_hunks(f.site).unwrap();
        assert_eq!(hunks.len(), 2, "seed {seed}");
        let mut expected = BTreeMap::new();
        for (hunk, content) in &hunks {
            // Children keep the parent's turn: a child's placement is the
            // parent's corner moved by its offset, at its own pivot.
            let dx = (hunk.placement.at[0] - hunk.pivot[0]) / MOTION_SCALE - at[0];
            for (v, _) in content.solid() {
                let key = SectionKey::Hunk {
                    hunk: hunk.id,
                    section: grid().of_voxel(v),
                };
                let was = parent_left(i64::from(v[0]) + dx);
                let slot = expected.entry(key).or_insert(was);
                *slot = (*slot).min(was);
            }
        }
        assert_eq!(left(&f), expected, "seed {seed} cut {cut}");
        // Control: the cut's voxels left the total through the dev source.
        assert!(f.sim.conserved < total);
    }
}

#[test]
fn emptying_a_section_leaves_its_matter_as_hunks_and_rubble() {
    for seed in 220..224 {
        let mut f = world(seed);
        let (id, _) = block(seed, &mut f);
        let key = SectionKey::Hunk {
            hunk: id,
            section: [1, 0, 0],
        };
        let before = f.books(id);
        let total = f.sim.conserved;
        let by = EditBy::Actor(f.actor);
        let ledger = f.ledger(f.actor);
        let emptied = f
            .sim
            .strike(
                f.site,
                grid(),
                &[SectionHit {
                    key,
                    hit_points: 18,
                    damage: 30,
                }],
                by,
            )
            .unwrap();
        assert_eq!(emptied, vec![key]);
        f.holds();
        assert_eq!(
            f.sim.conserved, total,
            "seed {seed}: the total is unchanged"
        );
        assert_eq!(
            f.ledger(f.actor),
            ledger,
            "seed {seed}: nothing goes to the striker"
        );
        let (hunks, _) = f.sim.site_hunks(f.site).unwrap();
        let books: u64 = hunks
            .iter()
            .map(|(h, _)| f.books(h.id).get(STONE).copied().unwrap_or(0))
            .sum();
        assert_eq!(
            books, before[STONE],
            "seed {seed}: the block's matter, in pieces"
        );
        assert!(
            hunks.len() > 1,
            "seed {seed}: the section lies as rubble beside the rest"
        );
        assert!(!left(&f).contains_key(&key));
        // The ground: a section of the surface emptied heaps its cells.
        let x = 4 * (1 + draw(seed, "gx", 4) as i64);
        let cell = [x, f.top, x];
        let ground = f
            .sim
            .sections_in(f.site, grid(), &over(cell, cell.map(|c| c + 1)))
            .unwrap();
        let section = ground
            .iter()
            .find(|s| matches!(s.key, SectionKey::Ground { .. }))
            .unwrap();
        let cells = section.cells.len();
        let hunks_before = f.sim.site_hunks(f.site).unwrap().0.len();
        f.sim
            .strike(
                f.site,
                grid(),
                &[SectionHit {
                    key: section.key,
                    hit_points: 27,
                    damage: 27,
                }],
                by,
            )
            .unwrap();
        f.holds();
        let after = f
            .sim
            .sections_in(f.site, grid(), &over(cell, cell.map(|c| c + 1)))
            .unwrap();
        assert!(
            after.iter().all(|s| s.key != section.key),
            "seed {seed}: the section is empty"
        );
        assert!(
            f.sim.site_hunks(f.site).unwrap().0.len() > hunks_before,
            "seed {seed}: {cells} cells heaped"
        );
        // Control: a strike short of its hit points carves nothing.
        let next = SectionKey::Hunk {
            hunk: id,
            section: [0, 0, 0],
        };
        let n = f.sim.site_hunks(f.site).unwrap().0.len();
        f.sim
            .strike(
                f.site,
                grid(),
                &[SectionHit {
                    key: next,
                    hit_points: 18,
                    damage: 17,
                }],
                by,
            )
            .unwrap();
        assert_eq!(f.sim.site_hunks(f.site).unwrap().0.len(), n);
        assert_eq!(left(&f).get(&next), Some(&1));
    }
}

#[test]
fn a_fill_takes_the_cells_its_mode_names_and_a_shift_moves_the_ground() {
    for seed in 230..234 {
        let mut f = world(seed);
        let (id, at) = block(seed, &mut f);
        let around = over(
            [at[0] - 2, at[1], at[2] - 2],
            [at[0] + 10, at[1] + 2, at[2] + 6],
        );
        let fill = WorldEffect::Edit {
            edit: Edit {
                op: Op::Fill(f.soil),
                shape: around.clone(),
            },
            matter: MatterTo::Carver,
            mode: FillMode::AirOnly,
            limit: None,
            expires: None,
        };
        f.sim.world_effect(f.site, &fill, EditBy::Dev).unwrap();
        f.holds();
        // The block stands where it stood, the air around it is soil.
        let (hunks, _) = f.sim.site_hunks(f.site).unwrap();
        assert!(
            hunks
                .iter()
                .any(|(h, _)| h.id == id && h.rest != Rest::Moving)
        );
        let v = f
            .sim
            .volume(f.site, [at[0] - 3, at[2] - 3], [at[0] + 11, at[2] + 7], 4)
            .unwrap();
        assert_eq!(v.material([at[0] - 1, at[1], at[2] - 1]), Some(f.soil));
        assert_eq!(v.material([at[0] + 1, at[1], at[2] + 1]), Some(f.rock));
        // A shift moves the surface's top layer under a drawn column up
        // into the air above, cell for cell.
        let c = [
            4 + draw(seed, "sx", 8) as i64,
            f.top,
            4 + draw(seed, "sz", 8) as i64,
        ];
        let count = |f: &Fixture| {
            let v = f.sim.volume(f.site, [0, 0], [16, 16], 8).unwrap();
            let mut n: BTreeMap<u8, u64> = BTreeMap::new();
            for x in 0..16 {
                for z in 0..16 {
                    for y in f.top - 6..f.top + 8 {
                        if let Some(m) = v.material([x, y, z]) {
                            *n.entry(m).or_default() += 1;
                        }
                    }
                }
            }
            n
        };
        let before = count(&f);
        let shift = WorldEffect::Shift {
            from: over([c[0], c[1] - 1, c[2]], [c[0] + 2, c[1] + 1, c[2] + 2]),
            to: over([c[0], c[1] + 3, c[2]], [c[0] + 2, c[1] + 5, c[2] + 2]),
        };
        f.sim.world_effect(f.site, &shift, EditBy::Dev).unwrap();
        f.holds();
        let v = f.sim.volume(f.site, [0, 0], [16, 16], 8).unwrap();
        let air = f.sim.atlas().unwrap().materials().unwrap().air;
        assert_ne!(v.material([c[0], c[1] + 3, c[2]]), Some(air), "seed {seed}");
        assert_eq!(
            count(&f),
            before,
            "seed {seed}: every material's cells are kept"
        );
        // Control: a pour is refused until the fluid rule runs.
        let pour = WorldEffect::Pour {
            material: "world:water".into(),
            at: c,
            units: 4,
        };
        assert!(f.sim.world_effect(f.site, &pour, EditBy::Dev).is_err());
    }
}

#[test]
fn an_opening_fills_back_at_expiry_where_still_open() {
    for seed in 240..243 {
        let mut f = world(seed);
        let c = [
            8 + draw(seed, "ox", 30) as i64,
            f.top - 2,
            8 + draw(seed, "oz", 30) as i64,
        ];
        let passage = over(c, [c[0] + 2, c[1] + 3, c[2] + 4]);
        let open = WorldEffect::Edit {
            edit: Edit {
                op: Op::Carve,
                shape: passage.clone(),
            },
            matter: MatterTo::Source,
            mode: FillMode::AirOnly,
            limit: None,
            expires: Some(f.sim.state.tick + 3),
        };
        let by = EditBy::Effect {
            effect: 9,
            caster: f.actor,
        };
        let total = f.sim.conserved;
        let ledger = f.ledger(f.actor);
        let window = |f: &Fixture| {
            f.sim
                .volume(f.site, [c[0] - 2, c[2] - 2], [c[0] + 4, c[2] + 6], 8)
                .unwrap()
        };
        let before = window(&f);
        f.sim.world_effect(f.site, &open, by).unwrap();
        f.holds();
        assert_eq!(
            f.sim.conserved, total,
            "seed {seed}: the ground's matter is outside the total"
        );
        let air = f.sim.atlas().unwrap().materials().unwrap().air;
        let v = window(&f);
        assert_eq!(v.material(c), Some(air), "seed {seed}: the passage is open");
        // A stone dropped into the passage keeps its cell at expiry.
        let fill = Edit {
            op: Op::Fill(f.rock),
            shape: over(c, [c[0] + 1, c[1] + 1, c[2] + 1]),
        };
        f.sim
            .edit_as(f.site, fill, EditBy::Dev, MatterTo::Carver)
            .unwrap();
        f.sim.advance(3).unwrap();
        f.holds();
        let after = window(&f);
        for x in c[0]..c[0] + 2 {
            for y in c[1]..c[1] + 3 {
                for z in c[2]..c[2] + 4 {
                    assert_eq!(
                        after.material([x, y, z]),
                        before.material([x, y, z]),
                        "seed {seed} at {x} {y} {z}"
                    );
                }
            }
        }
        assert!(f.sim.state.conjured.is_empty());
        let stone = |l: &Ledger| l.get(STONE).copied().unwrap_or(0);
        assert_eq!(
            stone(&f.ledger(f.actor)),
            stone(&ledger),
            "seed {seed}: nothing passed through the caster"
        );
        // Control: an actor's carve does not expire.
        let mut held = open.clone();
        if let WorldEffect::Edit { expires, .. } = &mut held {
            *expires = Some(f.sim.state.tick + 3);
        }
        assert!(
            f.sim
                .world_effect(f.site, &held, EditBy::Actor(f.actor))
                .is_err()
        );
    }
}

#[test]
fn emitters_and_section_damage_enter_both_witnesses() {
    for seed in 250..252 {
        let mut f = world(seed);
        let (id, at) = block(seed, &mut f);
        let (whole, each) = (f.sim.state_hash(), f.sim.entity_witness().digest());
        let emit = WorldEffect::Emit {
            channel: "fire".into(),
            shape: over(at, [at[0] + 2, at[1] + 2, at[2] + 2]),
            rate: 1,
            expires: Some(f.sim.state.tick + 2),
        };
        f.sim.world_effect(f.site, &emit, EditBy::Dev).unwrap();
        assert_ne!(f.sim.state_hash(), whole, "seed {seed}");
        assert_ne!(f.sim.entity_witness().digest(), each, "seed {seed}");
        let (whole, each) = (f.sim.state_hash(), f.sim.entity_witness().digest());
        let hit = SectionHit {
            key: SectionKey::Hunk {
                hunk: id,
                section: [0, 0, 0],
            },
            damage: 1,
            hit_points: 10,
        };
        f.sim.strike(f.site, grid(), &[hit], EditBy::Dev).unwrap();
        assert_ne!(f.sim.state_hash(), whole, "seed {seed}");
        assert_ne!(f.sim.entity_witness().digest(), each, "seed {seed}");
    }
}
