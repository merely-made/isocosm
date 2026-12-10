// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H6 in the sim, over drawn worlds, each beside a
//! control: the conserved total holds across carve, split, heap, islands,
//! weld, rubble pooling and conjuration with expiry; a split's books sum to
//! its parent's; an owned lot carved yields one deed per owner, none with
//! consent and none by a table hand; a held hunk is in no footprint while
//! its bounds ride on its holder.

use super::books;
use crate::{Simulation, rules::AccountKind, schema::*, simulation::matter, terrain::View};
use isometer_core::hunk::{
    CubeRotation, Hunk, HunkContent, HunkId, MOTION_SCALE, Orientation, Placement, Rest, Support,
};
use isometer_space::hunks::{HunkTable, MatterTo};
use isometer_space::{Atlas, Edit, Op, Shape};

mod admission;
mod deeds;
mod parts;
mod sections;
mod table;

pub(super) const STONE: &str = "test:stone";

pub(super) struct Fixture {
    pub sim: Simulation,
    pub site: Id,
    pub actor: Id,
    pub top: i64,
    pub rock: u8,
    pub soil: u8,
}

pub(super) fn world_with(seed: u64, edit: impl FnOnce(&mut crate::simulation::Genesis)) -> Fixture {
    founded_with(seed, |_| {}, edit)
}

/// A drawn world founded with `found`'s changes, then `edit`'s.
pub(super) fn founded_with(
    seed: u64,
    found: impl FnOnce(&mut crate::Founding),
    edit: impl FnOnce(&mut crate::simulation::Genesis),
) -> Fixture {
    let mut founding = crate::Founding {
        seed,
        sites: 4,
        population: 12,
        map: Some(crate::map::Layout::Grid(crate::map::Grid {
            shape: "shape:plane".into(),
            width: 2,
            height: 2,
            side: 64,
            elevation: [16, 16],
            relief: [0, 0],
            sea_per_mille: 0,
        })),
        ..Default::default()
    };
    found(&mut founding);
    let mut g = founding.generate().unwrap();
    g.rules.accounts.insert(
        STONE.into(),
        AccountKind::Matter {
            lineage: "world:ground".into(),
            reserve: false,
            provision: false,
        },
    );
    for m in &mut g.world.materials {
        match m.key.as_str() {
            "world:rock" => (m.density, m.account) = (Some(5), Some(STONE.into())),
            "world:soil" => (m.density, m.account) = (Some(2), Some("world:soil".into())),
            _ => {},
        }
    }
    edit(&mut g);
    let sim = Simulation::new(g, crate::Execution::Individuals).unwrap();
    let actor = sim
        .state
        .population
        .groups
        .iter()
        .find(|(_, c)| {
            c.entity.alive
                && c.entity.kingdom != "kingdom:world"
                && c.entity.resident_site().is_some()
        })
        .map(|(id, _)| *id)
        .expect("a living resident member");
    let site = sim
        .state
        .population
        .get(actor)
        .unwrap()
        .resident_site()
        .unwrap();
    let a = sim.atlas().unwrap();
    let top = a.lift(site, 0, [0, 0]).unwrap().surface[0];
    let m = a.materials().unwrap();
    let (rock, soil) = (m.rock, m.soil);
    Fixture {
        sim,
        site,
        actor,
        top,
        rock,
        soil,
    }
}

pub(super) fn world(seed: u64) -> Fixture {
    world_with(seed, |_| {})
}

pub(super) fn draw(seed: u64, domain: &str, n: u64) -> u64 {
    crate::draw(seed, domain, &[]) % n
}

impl Fixture {
    /// Puts a hunk of `content` at `at` (whole cells, unturned) with `rest`,
    /// its books cells × density, the total taken up with it.
    pub(super) fn put(
        &mut self,
        content: &HunkContent,
        at: [i64; 3],
        rest: Rest,
        origin: Option<u64>,
    ) -> HunkId {
        let mut table = self
            .sim
            .state
            .hunks
            .get(&self.site)
            .cloned()
            .unwrap_or_default();
        let id = table.allocate().unwrap();
        let hunk = Hunk {
            id,
            content: content.volume_ref(),
            pivot: [0; 3],
            placement: Placement {
                at: at.map(|v| v * MOTION_SCALE),
                orientation: Orientation::Cube(CubeRotation::all().next().unwrap()),
            },
            rest,
            cause: None,
            origin,
            revision: 0,
        };
        let view = View::over(&self.sim.genesis, &self.sim.state.sites).unwrap();
        table.put(&view, self.site, hunk, content.clone()).unwrap();
        self.sim.state.hunks.insert(self.site, table);
        let held =
            books::of_cells(&books::counts(content), &self.sim.genesis.world.materials).unwrap();
        self.sim
            .state
            .books
            .entry(self.site)
            .or_default()
            .insert(id, held);
        self.sim.conserved = matter(&self.sim.state, &self.sim.genesis.rules);
        id
    }

    pub(super) fn books(&self, id: HunkId) -> Ledger {
        super::held(&self.sim.state, self.site, id)
    }

    pub(super) fn ledger(&self, id: Id) -> Ledger {
        self.sim.state.population.get(id).unwrap().accounts.clone()
    }

    pub(super) fn table(&self) -> HunkTable {
        self.sim
            .state
            .hunks
            .get(&self.site)
            .cloned()
            .unwrap_or_default()
    }

    /// The total as the sim keeps it equals the total as its state sums.
    pub(super) fn holds(&self) {
        assert_eq!(
            matter(&self.sim.state, &self.sim.genesis.rules),
            self.sim.conserved
        );
    }
}

fn gained(after: &Ledger, before: &Ledger) -> Ledger {
    after
        .iter()
        .filter_map(|(k, v)| {
            let d = v - before.get(k).copied().unwrap_or(0);
            (d > 0).then(|| (k.clone(), d))
        })
        .collect()
}

fn slab(seed: u64, f: &Fixture) -> HunkContent {
    let (rock, soil) = (f.rock, f.soil);
    HunkContent::from_fn([7, 3, 4], |v| {
        match crate::draw(
            seed,
            "voxel",
            &[u64::from(v[0]), u64::from(v[1]), u64::from(v[2])],
        ) % 3
        {
            0 => soil,
            _ => rock,
        }
    })
}

#[test]
fn a_split_divides_its_books_and_the_total_holds() {
    for seed in 80..84 {
        for by in ["actor", "dev"] {
            let mut f = world(seed);
            let content = slab(seed, &f);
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
            f.holds();
            let parent = f.books(id);
            let before = f.ledger(f.actor);
            let (hand, conserved) = match by {
                "actor" => (EditBy::Actor(f.actor), f.sim.conserved),
                _ => (EditBy::Dev, f.sim.conserved),
            };
            let cut = Edit {
                op: Op::Carve,
                shape: Shape::Box {
                    min: [at[0] + 3, at[1], at[2]],
                    max: [at[0] + 4, at[1] + 3, at[2] + 4],
                },
            };
            f.sim.edit_as(f.site, cut, hand, MatterTo::Carver).unwrap();
            f.holds();
            let table = f.table();
            assert_eq!(
                table.hunks.len(),
                2,
                "seed {seed}: the cut leaves two pieces"
            );
            let kept = books::sum(
                table
                    .hunks
                    .keys()
                    .map(|id| f.sim.state.books[&f.site].get(id).unwrap()),
            )
            .unwrap();
            let took = gained(&f.ledger(f.actor), &before);
            let mut whole = kept.clone();
            match by {
                "actor" => {
                    for (k, v) in &took {
                        *whole.entry(k.clone()).or_default() += v;
                    }
                    assert_eq!(
                        whole, parent,
                        "seed {seed}: children and carver sum to the parent"
                    );
                    assert_eq!(f.sim.conserved, conserved);
                },
                _ => {
                    assert!(took.is_empty());
                    let left = conserved - f.sim.conserved;
                    let cut: u128 = parent.values().map(|v| u128::from(*v)).sum::<u128>()
                        - kept.values().map(|v| u128::from(*v)).sum::<u128>();
                    assert_eq!(
                        left, cut,
                        "seed {seed}: the dev source takes the cut out of the total"
                    );
                },
            }
        }
    }
}

#[test]
fn heaped_matter_and_islands_are_booked_from_the_ground() {
    for seed in 90..93 {
        for to in [MatterTo::Heap, MatterTo::Carver] {
            let mut f = world(seed);
            let [x, z] = [
                20 + draw(seed, "x", 20) as i64,
                20 + draw(seed, "z", 20) as i64,
            ];
            let t = f.top;
            let fill = |min, max| Edit {
                op: Op::Fill(f.rock),
                shape: Shape::Box { min, max },
            };
            // A pillar four tall under a 5×5 slab: a T standing on the plane.
            f.sim
                .edit(f.site, fill([x, t + 1, z], [x + 1, t + 5, z + 1]))
                .unwrap();
            f.sim
                .edit(f.site, fill([x - 2, t + 5, z - 2], [x + 3, t + 6, z + 3]))
                .unwrap();
            f.holds();
            let before = f.ledger(f.actor);
            let conserved = f.sim.conserved;
            let cut = Edit {
                op: Op::Carve,
                shape: Shape::Box {
                    min: [x, t + 2, z],
                    max: [x + 1, t + 3, z + 1],
                },
            };
            f.sim
                .edit_as(f.site, cut, EditBy::Actor(f.actor), to)
                .unwrap();
            f.holds();
            let held: u64 = f.sim.state.books[&f.site].values().map(|b| b[STONE]).sum();
            let took = gained(&f.ledger(f.actor), &before);
            // The island is the slab and the pillar above the cut: 25 + 2.
            match to {
                MatterTo::Heap => {
                    assert_eq!(held, (27 + 1) * 5, "seed {seed}: the island and the heap");
                    assert!(
                        took.is_empty(),
                        "seed {seed}: nobody's ledger gains the heap"
                    );
                },
                _ => {
                    assert_eq!(held, 27 * 5, "seed {seed}: the island alone");
                    assert_eq!(took.get(STONE), Some(&5));
                },
            }
            assert_eq!(
                f.sim.conserved - conserved,
                u128::from(held) + took.values().map(|v| u128::from(*v)).sum::<u128>()
            );
            // The island's cut is recorded after the edit.
            assert!(matches!(
                f.sim.state.edits.last().unwrap().edit.shape,
                Shape::Content { .. }
            ));
        }
    }
}

#[test]
fn a_weld_takes_books_out_of_the_total_and_rubble_pools_past_the_cap() {
    for seed in 100..103 {
        let mut f = world(seed);
        let content = HunkContent::from_fn([2, 2, 2], |_| f.rock);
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
        let site_before = f.sim.state.sites[&f.site]
            .accounts
            .get(STONE)
            .copied()
            .unwrap_or(0);
        let total = f.sim.conserved;
        f.sim.weld(f.site, id, EditBy::Dev).unwrap();
        f.holds();
        assert!(f.table().hunks.is_empty());
        // The books leave the total into the ground with the stone (D5).
        assert_eq!(
            f.sim.state.sites[&f.site]
                .accounts
                .get(STONE)
                .copied()
                .unwrap_or(0),
            site_before,
            "seed {seed}: the site's ledger gains nothing"
        );
        assert_eq!(total - f.sim.conserved, 40, "seed {seed}");
        let v = f
            .sim
            .volume(f.site, [at[0] - 2, at[2] - 2], [at[0] + 4, at[2] + 4], 4)
            .unwrap();
        assert_eq!(
            v.material(at),
            Some(f.rock),
            "seed {seed}: the weld is in the store"
        );
        // Carved again by an actor, the stone enters the total once.
        let before = f.ledger(f.actor);
        let cut = Edit {
            op: Op::Carve,
            shape: Shape::Box {
                min: at,
                max: [at[0] + 2, at[1] + 2, at[2] + 2],
            },
        };
        f.sim
            .edit_as(f.site, cut, EditBy::Actor(f.actor), MatterTo::Carver)
            .unwrap();
        f.holds();
        assert_eq!(f.sim.conserved, total, "seed {seed}: in the total once");
        assert_eq!(
            gained(&f.ledger(f.actor), &before).get(STONE).copied(),
            Some(40),
            "seed {seed}"
        );
        // Control: a world that does not weld refuses it.
        let mut g = world_with(seed, |g| g.world.hunks.weld = false);
        let id = g.put(
            &content,
            at,
            Rest::Resting {
                on: Support::Ground,
            },
            None,
        );
        assert!(g.sim.weld(g.site, id, EditBy::Dev).is_err());
        // With welding off, rubble past the cap pools in the site's ledger.
        let mut p = world_with(seed, |g| {
            g.world.hunks.weld = false;
            g.world.hunks.rubble_cap = 1;
        });
        let one = HunkContent::from_fn([1, 1, 1], |_| p.rock);
        for k in 0..3 {
            p.put(&one, [at[0] + 2 * k, p.top + 8, at[2]], Rest::Moving, None);
        }
        let site_before = p.sim.state.sites[&p.site]
            .accounts
            .get(STONE)
            .copied()
            .unwrap_or(0);
        let t = p.top;
        let poke = Edit {
            op: Op::Carve,
            shape: Shape::Box {
                min: [at[0], t, at[2]],
                max: [at[0] + 1, t + 1, at[2] + 1],
            },
        };
        p.sim
            .edit_as(p.site, poke, EditBy::Dev, MatterTo::Heap)
            .unwrap();
        p.holds();
        let left = p.table().hunks.len();
        assert_eq!(left, 1, "seed {seed}: the cap keeps one");
        assert_eq!(
            p.sim.state.sites[&p.site].accounts[STONE] - site_before,
            5 * 3,
            "seed {seed}"
        );
    }
}

#[test]
fn a_conjuration_expires_back_to_its_source() {
    for seed in 110..113 {
        for lasts in [Some(3), None] {
            let mut f = world(seed);
            let at = [
                20 + draw(seed, "x", 20) as i64,
                f.top + 1,
                20 + draw(seed, "z", 20) as i64,
            ];
            let wall = Edit {
                op: Op::Fill(f.rock),
                shape: Shape::Box {
                    min: at,
                    max: [at[0] + 3, at[1] + 1, at[2] + 3],
                },
            };
            f.sim.conjure(f.site, wall, 7, f.actor, lasts).unwrap();
            f.holds();
            f.sim.advance(1).unwrap();
            f.holds();
            let before = f.ledger(f.actor);
            let one = Edit {
                op: Op::Carve,
                shape: Shape::Box {
                    min: at,
                    max: [at[0] + 1, at[1] + 1, at[2] + 1],
                },
            };
            f.sim.edit_by(f.actor, f.site, one).unwrap();
            assert_eq!(
                gained(&f.ledger(f.actor), &before).get(STONE),
                Some(&5),
                "a carved conjured cell is the carver's"
            );
            f.holds();
            f.sim.advance(3).unwrap();
            f.holds();
            // The expiry takes back only the cells still conjured: the one
            // carved before it stays the carver's.
            let stone = |l: &Ledger| l.get(STONE).copied().unwrap_or(0);
            assert_eq!(stone(&f.ledger(f.actor)), stone(&before) + 5);
            let v = f
                .sim
                .volume(f.site, [at[0] - 1, at[2] - 1], [at[0] + 4, at[2] + 4], 4)
                .unwrap();
            let solid = (0..3)
                .flat_map(|x| (0..3).map(move |z| [at[0] + x, at[1], at[2] + z]))
                .filter(|c| v.material(*c) == Some(f.rock))
                .count();
            match lasts {
                Some(_) => {
                    assert_eq!(solid, 0, "seed {seed}: the wall is gone");
                    assert!(f.sim.state.conjured.is_empty());
                },
                None => assert_eq!(solid, 8, "seed {seed}: a lasting wall stays"),
            }
        }
    }
}

#[test]
fn a_held_hunk_has_no_footprint_and_rides_on_its_holder() {
    for seed in 120..123 {
        let mut f = world(seed);
        let content = HunkContent::from_fn([1, 1, 6], |_| f.rock);
        let at = [
            20 + draw(seed, "x", 20) as i64,
            f.top + 1,
            20 + draw(seed, "z", 20) as i64,
        ];
        let member = f.sim.state.population.lift(f.actor).unwrap();
        let body = member.body.get_or_insert_with(|| {
            isometer_core::BodyDocument::new(isometer_core::VolumeRef([0; 32]), [1, 2, 1])
        });
        let part = body.root;
        let held = Rest::Held {
            by: (isometer_core::hunk::BodyKey(f.actor), part),
            grip: [0; 3],
        };
        f.put(&content, at, held, Some(f.actor + 1_000_000));
        let window = ([at[0] - 2, at[2] - 2], [at[0] + 3, at[2] + 8]);
        let v = f.sim.volume(f.site, window.0, window.1, 4).unwrap();
        assert!(
            (0..6).all(|z| v.material([at[0], at[1], at[2] + z]) != Some(f.rock)),
            "seed {seed}: no footprint"
        );
        let body = f
            .sim
            .state
            .population
            .get(f.actor)
            .unwrap()
            .body
            .clone()
            .unwrap();
        let riding = f.sim.walking_body(f.actor).unwrap().into_owned();
        assert_eq!(riding.parts.len(), body.parts.len() + 1);
        assert_eq!(riding.parts.last().unwrap().half_extent, [1, 1, 3]);
        // Custody holds no item for it, so it drops: moving, still no footprint.
        f.sim.hold_hunks().unwrap();
        assert!(matches!(
            f.table().hunks.values().next().unwrap().rest,
            Rest::Moving
        ));
        assert_eq!(
            f.sim.walking_body(f.actor).unwrap().parts.len(),
            body.parts.len()
        );
        // Control: resting where it was held, it is in the view.
        let mut g = world(seed);
        g.put(
            &content,
            at,
            Rest::Resting {
                on: Support::Ground,
            },
            None,
        );
        let v = g.sim.volume(g.site, window.0, window.1, 4).unwrap();
        assert!((0..6).all(|z| v.material([at[0], at[1], at[2] + z]) == Some(g.rock)));
    }
}
