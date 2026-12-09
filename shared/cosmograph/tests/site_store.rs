// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H3 in the sim (case 1312): each edit is written once
//! into the site stores, the volume is read from them and never replayed,
//! a save keeps them, and an older save builds them from its edits at load.
//! The replay is the oracle here and nowhere else.

use cosmograph::{
    Command, Execution, Founding, Session,
    map::{Grid, Layout},
};
use isometer_space::{Atlas, Edit, Op, Shape, draw, volume::Volume};
use state_witness::Witness;

fn mapped(seed: u64) -> cosmograph::simulation::Genesis {
    let grid = Grid::drawn(seed);
    Founding {
        seed,
        sites: grid.width * grid.height,
        map: Some(Layout::Grid(grid)),
        ..Founding::default()
    }
    .generate()
    .unwrap()
}

fn r(seed: u64, domain: &str, values: &[u64], n: u64) -> u64 {
    draw(seed, domain, values) % n
}

/// `n` edits drawn near the surfaces of the world's sites, some reaching
/// across a border, filled with the world's solid materials or carved.
fn drawn(seed: u64, session: &Session, n: u64) -> Vec<(u64, Edit)> {
    let atlas = session.sim.atlas().unwrap();
    let sites = atlas.sites();
    let side = atlas.footprint().side as i64;
    let solid = atlas.materials().unwrap();
    (0..n)
        .map(|i| {
            let site = sites[r(seed, "site", &[i], sites.len() as u64) as usize];
            let [x, z] = [0, 1].map(|k| r(seed, "column", &[i, k], side as u64 + 6) as i64 - 3);
            let [cx, cz] = [x, z].map(|v| v.clamp(0, side - 1));
            let span = atlas.lift(site, 0, [0, 0]).unwrap().columns.map(i64::from);
            let chunk = atlas
                .lift(site, 0, [(cx / span[0]) as u32, (cz / span[1]) as u32])
                .unwrap();
            let [lx, lz] = [cx % span[0], cz % span[1]];
            let top = chunk.surface[(lz * i64::from(chunk.columns[0]) + lx) as usize];
            let y = top - 1 + r(seed, "height", &[i], 4) as i64;
            let radius = 1 + r(seed, "radius", &[i], 3);
            let shape = match r(seed, "kind", &[i], 3) {
                0 => Shape::Sphere {
                    centre: [x, y, z],
                    radius,
                },
                1 => Shape::Box {
                    min: [x, y - 1, z],
                    max: [x + 1 + radius as i64, y + 2, z + 2],
                },
                _ => Shape::Route {
                    points: vec![[x, y, z], [x + 3, y - 1, z + 2]],
                    radius: radius.min(2),
                },
            };
            let op = match r(seed, "op", &[i], 3) {
                0 => Op::Fill([solid.soil, solid.rock][r(seed, "fill", &[i], 2) as usize]),
                _ => Op::Carve,
            };
            (site, Edit { op, shape })
        })
        .collect()
}

fn edited(seed: u64, n: u64) -> Session {
    let mut session = Session::new(mapped(seed), Execution::Individuals).unwrap();
    for (site, edit) in drawn(seed, &session, n) {
        session
            .command(Command::Edit {
                site,
                edit,
                by: Default::default(),
                to: Default::default(),
            })
            .unwrap();
    }
    session
}

/// A window around each edit, at its own site, reaching across borders.
fn windows(session: &Session) -> Vec<(u64, [i64; 2], [i64; 2])> {
    let side = session.sim.atlas().unwrap().footprint().side as i64;
    session
        .sim
        .state()
        .edits
        .iter()
        .map(|e| {
            let [x, _, z] = match &e.edit.shape {
                Shape::Sphere { centre, .. } => *centre,
                Shape::Box { min, .. } => *min,
                Shape::Route { points, .. } => points[0],
                other => panic!("no drawn edit is {other:?}"),
            };
            let [x, z] = [x, z].map(|v| v.clamp(10, side - 14));
            (e.site, [x - 10, z - 10], [x + 14, z + 14])
        })
        .collect()
}

/// The cells of every edit's window, as the sim reads them.
fn cells(session: &Session, windows: &[(u64, [i64; 2], [i64; 2])]) -> Vec<Volume> {
    windows
        .iter()
        .map(|&(site, min, max)| session.sim.volume(site, min, max, 64).unwrap())
        .collect()
}

#[test]
fn the_sims_stored_volume_is_the_replayed_volume() {
    let mut stale = 0;
    for seed in [5101, 5102] {
        let session = edited(seed, 24);
        assert!(!session.sim.state().stores.is_empty());
        let atlas = session.sim.atlas().unwrap();
        let edits: Vec<_> = session
            .sim
            .state()
            .edits
            .iter()
            .map(|e| (e.site, e.edit.clone()))
            .collect();
        let windows = windows(&session);
        for (&(site, min, max), stored) in windows.iter().zip(cells(&session, &windows)) {
            let replay = Volume::lift(&atlas, site, min, max, 64, &edits).unwrap();
            assert!(stored.same_cells(&replay), "site {site} of seed {seed}");
            // Control: the replay without the last edit differs somewhere.
            let short =
                Volume::lift(&atlas, site, min, max, 64, &edits[..edits.len() - 1]).unwrap();
            stale += u32::from(!short.same_cells(&replay));
        }
        for site in atlas.sites().into_iter().take(4) {
            let chunk = session.sim.lift(site, 0, [0, 0]).unwrap();
            assert_eq!(chunk, atlas.lift_edited(site, 0, [0, 0], &edits).unwrap());
        }
    }
    assert!(
        stale > 0,
        "the last edits changed no site, so the check is blind"
    );
}

#[test]
fn a_save_round_trip_keeps_the_stores_and_the_volume() {
    let session = edited(5103, 20);
    let json = serde_json::to_vec(&session.save()).unwrap();
    let loaded = Session::load_json(&json, Execution::Individuals).unwrap();
    assert_eq!(loaded.sim.state().stores, session.sim.state().stores);
    assert_eq!(loaded.sim.witness(), session.sim.witness());
    assert!(session.sim.witness().get("stores").is_some());
    let windows = windows(&session);
    for (a, b) in cells(&loaded, &windows)
        .iter()
        .zip(cells(&session, &windows).iter())
    {
        assert!(a.same_cells(b));
    }
}

/// `w` as a save before v6 witnessed it: without the stores.
fn older(w: &Witness) -> Witness {
    let kept: Vec<_> = w
        .entries()
        .iter()
        .filter(|e| e.label != "stores")
        .cloned()
        .collect();
    serde_json::from_value(serde_json::to_value(kept).unwrap()).unwrap()
}

#[test]
fn an_older_save_builds_its_stores_from_its_edits() {
    let session = edited(5104, 20);
    let mut saved = session.save();
    saved.version = 5;
    saved.witness = older(&saved.witness);
    saved.state_hash = saved.witness.digest();
    for checkpoint in &mut saved.checkpoints {
        checkpoint.witness = older(&checkpoint.witness);
    }
    let json = serde_json::to_vec(&saved).unwrap();
    let loaded = Session::load_json(&json, Execution::Individuals).unwrap();
    assert_eq!(loaded.sim.state().stores, session.sim.state().stores);
    let windows = windows(&session);
    for (a, b) in cells(&loaded, &windows)
        .iter()
        .zip(cells(&session, &windows).iter())
    {
        assert!(a.same_cells(b));
    }
    // Control: a current save that lost its stores' entry is refused.
    saved.version = cosmograph::history::SAVE_VERSION;
    let json = serde_json::to_vec(&saved).unwrap();
    assert!(Session::load_json(&json, Execution::Individuals).is_err());
}
