// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H8 over drawn worlds, each beside a control: a severed
//! subtree lies as hunks whose books are its parts' ledgers, joined by a
//! ball per attachment; a world mapping no tissue lays none; a carve of a
//! carcass debits its part's ledger while a living part is refused; a
//! regrowing fragment lies as hunks until it is placed, and a dead part's
//! hunk goes with its matter.

use super::*;
use crate::spatial::{Pose, foraging::Resident};
use isometer_core::{PartId, Yaw};

/// A world whose dead flesh, litter and wood fill as rock, or one mapping
/// no tissue.
fn severable(seed: u64, mapped: bool) -> Fixture {
    let bodies = |f: &mut crate::Founding| f.bodies = Some(crate::bodied::Bodies::default());
    founded_with(seed, bodies, |g| {
        if mapped {
            let rock = g
                .world
                .materials
                .iter()
                .position(|m| m.key == "world:rock")
                .unwrap() as u8;
            for class in crate::hunks::TISSUES {
                g.world.tissues.insert(class.into(), rock);
            }
        }
    })
}

/// A living body standing in the fixture's site with a part that is not
/// its root and parents another, posed on the surface: the body, the part
/// and the cells that sever it.
fn posed(f: &mut Fixture, seed: u64) -> Option<(Id, PartId, u32)> {
    let mut found = Vec::new();
    for (id, c) in &f.sim.state.population.groups {
        let e = &c.entity;
        if !e.alive || e.resident_site() != Some(f.site) {
            continue;
        }
        let Some(doc) = e.body.as_ref() else { continue };
        for p in doc
            .parts
            .iter()
            .filter(|p| p.attachment.is_some() && !p.severed)
        {
            if doc.descendants(p.id).len() > 1 && e.lives(p.id) {
                found.push((*id, p.id));
            }
        }
    }
    if found.is_empty() {
        return None;
    }
    let (id, part) = found[draw(seed, "parts:body", found.len() as u64) as usize];
    let e = f.sim.state.population.get(id).unwrap();
    let cells = crate::anatomy::living_cells(e.extent(part), &e.parts[&part]);
    let yaw = [Yaw::Zero, Yaw::Quarter, Yaw::Half, Yaw::ThreeQuarter]
        [draw(seed, "parts:yaw", 4) as usize];
    let at = [
        8 + draw(seed, "parts:x", 32) as i64,
        f.top + 1,
        8 + draw(seed, "parts:z", 32) as i64,
    ];
    let resident = Resident {
        site: f.site,
        arrived: e.arrived,
        pose: Pose {
            at,
            yaw,
            feet: Default::default(),
        },
        travel: None,
    };
    f.sim.state.spatial_poses.insert(id, resident);
    Some((id, part, cells))
}

/// The site's severed-part links to `fragment`, by hunk.
fn links(f: &Fixture, fragment: Id) -> Vec<(HunkId, PartId)> {
    let held = f.sim.state.parts.get(&f.site).cloned().unwrap_or_default();
    held.into_iter()
        .filter(|(_, (e, _))| *e == fragment)
        .map(|(h, (_, p))| (h, p))
        .collect()
}

/// Solid voxels across the site's hunks.
fn solid(f: &Fixture) -> usize {
    let t = f.table();
    t.hunks
        .values()
        .map(|h| t.contents[&h.content].0.solid().count())
        .sum()
}

#[test]
fn a_severed_subtree_lies_as_hunks_holding_its_parts_ledgers_and_an_unmapped_world_lays_none() {
    let mut drawn = 0;
    for seed in 0..10 {
        let mut f = severable(seed, true);
        let Some((body, part, cells)) = posed(&mut f, seed) else {
            continue;
        };
        let mut control = severable(seed, false);
        posed(&mut control, seed).unwrap();
        let wounded = f.sim.wound(body, Some(part), cells).unwrap();
        let fragment = wounded.fragment.expect("a severing makes a fragment");
        f.holds();
        let e = f.sim.state.population.get(fragment).unwrap().clone();
        let laid = links(&f, fragment);
        assert!(!laid.is_empty(), "seed {seed}");
        let table = f.table();
        let mut sum = Ledger::new();
        for (id, p) in &laid {
            let hunk = table.hunks.get(id).expect("a laid hunk is held");
            assert_eq!(hunk.origin, Some(fragment));
            assert_eq!(hunk.rest, Rest::Moving);
            assert_eq!(
                f.books(*id),
                e.parts[p].matter,
                "seed {seed}: books are the part's ledger"
            );
            for (k, n) in &e.parts[p].matter {
                *sum.entry(k.clone()).or_default() += n;
            }
        }
        let mut whole = Ledger::new();
        for p in e.parts.values() {
            for (k, n) in &p.matter {
                *whole.entry(k.clone()).or_default() += n;
            }
        }
        assert_eq!(
            sum, whole,
            "seed {seed}: the hunks hold the subtree's ledgers"
        );
        let attached = e
            .body
            .as_ref()
            .unwrap()
            .parts
            .iter()
            .filter(|p| p.attachment.is_some())
            .count();
        let balls = table
            .joints
            .iter()
            .filter(|j| j.kind == isometer_core::hunk::JointKind::Ball)
            .count();
        assert!(
            balls <= attached && (laid.len() < 2 || balls > 0),
            "seed {seed}"
        );
        // Control: the same severing in a world mapping no tissue lays none.
        let w = control.sim.wound(body, Some(part), cells).unwrap();
        assert!(
            w.fragment.is_some()
                && control.sim.state.parts.is_empty()
                && control.table().hunks.is_empty()
        );
        drawn += 1;
    }
    assert!(drawn >= 3, "too few drawn severings: {drawn}");
}

#[test]
fn a_carcass_is_carved_from_its_ledger_and_a_living_part_is_refused() {
    let mut drawn = 0;
    for seed in 0..10 {
        let mut f = severable(seed, true);
        let Some((body, part, cells)) = posed(&mut f, seed) else {
            continue;
        };
        let mut living = severable(seed, true);
        posed(&mut living, seed).unwrap();
        let lineage = living
            .sim
            .state
            .population
            .get(body)
            .unwrap()
            .lineage
            .clone();
        living
            .sim
            .state
            .lineages
            .get_mut(&lineage)
            .unwrap()
            .traits
            .insert(crate::harm::FRAGMENT.into());
        f.sim
            .state
            .lineages
            .get_mut(&lineage)
            .unwrap()
            .traits
            .remove(crate::harm::FRAGMENT);
        let dead = f
            .sim
            .wound(body, Some(part), cells)
            .unwrap()
            .fragment
            .unwrap();
        let alive = living
            .sim
            .wound(body, Some(part), cells)
            .unwrap()
            .fragment
            .unwrap();
        assert!(!f.sim.state.population.get(dead).unwrap().alive);
        assert!(living.sim.state.population.get(alive).unwrap().alive);
        for (fx, fragment, refused) in [(&mut f, dead, false), (&mut living, alive, true)] {
            let (id, p) = links(fx, fragment)[0];
            let hunk = fx.table().hunks[&id].clone();
            let content = fx.table().contents[&hunk.content].0.clone();
            let (v, _) = content.solid().next().unwrap();
            let origin = hunk.placement.at.map(|c| c.div_euclid(MOTION_SCALE));
            let pivot = hunk.pivot.map(|c| c.div_euclid(MOTION_SCALE));
            let cell = [0, 1, 2].map(|k| origin[k] - pivot[k] + i64::from(v[k]));
            // Resting on the grid at its laid box, so the carve meets it.
            let mut table = fx.table();
            let mut resting = hunk.clone();
            resting.rest = Rest::Resting {
                on: Support::Ground,
            };
            resting.placement.at =
                [0, 1, 2].map(|k| (origin[k] - pivot[k]) * MOTION_SCALE + hunk.pivot[k]);
            let view = View::over(&fx.sim.genesis, &fx.sim.state.sites).unwrap();
            table.put(&view, fx.site, resting, content.clone()).unwrap();
            fx.sim.state.hunks.insert(fx.site, table);
            let before = fx.sim.state.population.get(fragment).unwrap().parts[&p]
                .matter
                .clone();
            let voxels = solid(fx);
            let edit = Edit {
                op: Op::Carve,
                shape: Shape::Box {
                    min: cell,
                    max: cell.map(|c| c + 1),
                },
            };
            let got = fx.sim.edit(fx.site, edit);
            if refused {
                assert_eq!(
                    got.unwrap_err(),
                    "a living part is never carved",
                    "seed {seed}"
                );
                continue;
            }
            got.unwrap();
            fx.holds();
            let after = fx.sim.state.population.get(fragment).unwrap().parts[&p]
                .matter
                .clone();
            let held: u64 = links(fx, fragment)
                .iter()
                .filter(|(_, q)| *q == p)
                .map(|(h, _)| fx.books(*h).values().sum::<u64>())
                .sum();
            let pieces: u64 = fx
                .sim
                .state
                .books
                .get(&fx.site)
                .map_or(0, |b| b.values().flat_map(|l| l.values()).sum());
            assert!(
                after.values().sum::<u64>() <= before.values().sum::<u64>(),
                "seed {seed}"
            );
            assert_eq!(solid(fx), voxels - 1, "seed {seed}: the carve met the part");
            assert_eq!(
                held,
                after.values().sum::<u64>(),
                "seed {seed}: the kept piece reads the part"
            );
            assert!(held + pieces <= before.values().sum::<u64>(), "seed {seed}");
        }
        drawn += 1;
    }
    assert!(drawn >= 3, "too few drawn carcasses: {drawn}");
}

#[test]
fn a_regrowing_fragment_lies_until_placed_and_a_dead_part_goes_with_its_matter() {
    let mut drawn = 0;
    for seed in 0..10 {
        let mut f = severable(seed, true);
        let Some((body, part, cells)) = posed(&mut f, seed) else {
            continue;
        };
        let lineage = f.sim.state.population.get(body).unwrap().lineage.clone();
        f.sim
            .state
            .lineages
            .get_mut(&lineage)
            .unwrap()
            .traits
            .insert(crate::harm::FRAGMENT.into());
        let alive = f
            .sim
            .wound(body, Some(part), cells)
            .unwrap()
            .fragment
            .unwrap();
        let laid = links(&f, alive).len();
        assert!(laid > 0);
        // Unplaced, it lies as hunks however often the sweep runs.
        f.sim.unlay_parts().unwrap();
        assert_eq!(links(&f, alive).len(), laid, "seed {seed}");
        let arrived = f.sim.state.population.get(alive).unwrap().arrived;
        let pose = Pose {
            at: [4, f.top + 1, 4],
            yaw: Yaw::Zero,
            feet: Default::default(),
        };
        f.sim.state.spatial_poses.insert(
            alive,
            Resident {
                site: f.site,
                arrived,
                pose,
                travel: None,
            },
        );
        f.sim.unlay_parts().unwrap();
        assert!(
            links(&f, alive).is_empty() && f.table().hunks.is_empty(),
            "seed {seed}: placed, its hunks go"
        );
        f.holds();

        // A dead part's hunk goes once its matter is gone, the others stay.
        let mut g = severable(seed, true);
        posed(&mut g, seed).unwrap();
        let dead = g
            .sim
            .wound(body, Some(part), cells)
            .unwrap()
            .fragment
            .unwrap();
        let before = links(&g, dead);
        let (gone, p) = before[0];
        let e = g.sim.state.population.lift(dead).unwrap();
        // As rot or a dead-stock mouth leaves it.
        e.part_mut(&p).unwrap().matter.clear();
        g.sim.unlay_parts().unwrap();
        let after = links(&g, dead);
        assert_eq!(after.len(), before.len() - 1, "seed {seed}");
        assert!(after.iter().all(|(h, _)| *h != gone) && !g.table().hunks.contains_key(&gone));
        drawn += 1;
    }
    assert!(drawn >= 3, "too few drawn fragments: {drawn}");
}
