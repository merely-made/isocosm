// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A tick boundary's hunks over drawn worlds (the hunks plan's H7): rubble
//! heaped in a viewed site is stepped, handed back and admitted resting on
//! the grid, the same on every run; the same rubble out of view settles in
//! integers. Each beside a control.

use super::*;
use cosmograph::{
    Founding,
    directing::Played,
    schema::{EditBy, Method},
};
use isometer_core::hunk::Rest;
use isometer_space::{Atlas, Edit, Op, Shape, hunks::MatterTo};

/// A drawn plane with one participant playing a member, and rubble heaped
/// out of the ground beside where that member stands.
fn heaped(seed: u64) -> (Session, Id, Id) {
    let genesis = Founding {
        seed,
        sites: 4,
        population: 24,
        cohort_size: 1,
        lineages: 3,
        bodies: Some(Default::default()),
        played: Some(Played {
            lineage: 1,
            region_sites: 1,
        }),
        map: Some(cosmograph::map::Layout::Grid(cosmograph::map::Grid {
            shape: "shape:plane".into(),
            width: 2,
            height: 2,
            side: 64,
            elevation: [16, 16],
            relief: [0, 0],
            sea_per_mille: 0,
        })),
        ..Default::default()
    }
    .generate()
    .unwrap();
    let mut session = Session::new(genesis, Execution::Individuals).unwrap();
    let subject = session
        .sim
        .state()
        .population
        .groups
        .iter()
        .find(|(_, g)| {
            g.entity.method == Method::Deliberative && g.entity.resident_site().is_some()
        })
        .map(|(id, _)| *id)
        .expect("a played body");
    let joined = session.command(Command::Join).unwrap();
    let participant: Id = joined
        .strip_prefix("participant:")
        .unwrap()
        .parse()
        .unwrap();
    session
        .command(Command::Take {
            participant,
            critter: subject,
        })
        .unwrap();
    let site = session
        .sim
        .state()
        .population
        .get(subject)
        .unwrap()
        .resident_site()
        .unwrap();
    let top = session
        .sim
        .atlas()
        .unwrap()
        .lift(site, 0, [0, 0])
        .unwrap()
        .surface[0];
    let r = |domain: &str, n: u64| (cosmograph::draw(seed, domain, &[]) % n) as i64;
    let [x, z] = [8 + r("x", 40), 8 + r("z", 40)];
    let [w, d, h] = [2 + r("w", 4), 2 + r("d", 4), 1 + r("h", 3)];
    let cut = Edit {
        op: Op::Carve,
        shape: Shape::Box {
            min: [x, top - h, z],
            max: [x + w, top + 1, z + d],
        },
    };
    session
        .command(Command::Edit {
            site,
            edit: cut,
            by: EditBy::Dev,
            to: MatterTo::Heap,
        })
        .unwrap();
    (session, participant, site)
}

fn rested(session: &Session, site: Id) {
    let (hunks, _) = session.sim.site_hunks(site).unwrap();
    assert!(!hunks.is_empty());
    for (hunk, _) in &hunks {
        assert!(matches!(hunk.rest, Rest::Resting { .. }), "{:?}", hunk.rest);
        assert!(hunk.keeps_rest());
    }
}

#[test]
fn rubble_in_view_is_stepped_handed_back_and_admitted_on_the_grid() {
    for seed in 0..3 {
        let (mut session, participant, site) = heaped(seed);
        assert_eq!(
            session.sim.moving_sites().unwrap(),
            vec![site],
            "seed {seed}: the heap moves"
        );
        assert!(session.sim.viewed_sites(participant).contains(&site));
        let moved = crate::drive::hunk_handbacks(
            &session.sim,
            site,
            crate::drive::hunk_steps(&session.sim),
        )
        .unwrap();
        assert!(
            moved.iter().all(|m| m.asleep),
            "seed {seed}: the heap comes to sleep"
        );
        let mut again = session.clone();
        let out = crate::drive::hunk_minute(&mut session, participant).unwrap();
        assert_eq!(out.len(), 1);
        let admitted: Vec<cosmograph::hunks::Admitted> = serde_json::from_str(&out[0]).unwrap();
        assert_eq!(admitted.len(), moved.len());
        assert!(
            admitted
                .iter()
                .all(|a| a.refused.is_none() && matches!(a.rest, Some(Rest::Resting { .. }))),
            "seed {seed}: {admitted:?}"
        );
        assert!(matches!(
            session.entries.last().unwrap().command,
            Command::AdmitHunks { .. }
        ));
        rested(&session, site);
        assert!(session.sim.moving_sites().unwrap().is_empty());
        // The same on every run.
        crate::drive::hunk_minute(&mut again, participant).unwrap();
        assert_eq!(
            again.sim.state_hash(),
            session.sim.state_hash(),
            "seed {seed}"
        );
        // Nothing moves now: the next boundary issues nothing.
        assert!(
            crate::drive::hunk_minute(&mut session, participant)
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn rubble_out_of_view_settles_in_integers() {
    for seed in 10..13 {
        let (mut session, _, site) = heaped(seed);
        // A participant who views nothing.
        let joined = session.command(Command::Join).unwrap();
        let watcher: Id = joined
            .strip_prefix("participant:")
            .unwrap()
            .parse()
            .unwrap();
        assert!(!session.sim.viewed_sites(watcher).contains(&site));
        let out = crate::drive::hunk_minute(&mut session, watcher).unwrap();
        assert_eq!(out.len(), 1);
        assert!(
            matches!(
                session.entries.last().unwrap().command,
                Command::SettleHunks { .. }
            ),
            "seed {seed}"
        );
        rested(&session, site);
    }
}
