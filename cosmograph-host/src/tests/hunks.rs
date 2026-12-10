// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A tick boundary's hunks over drawn worlds (the hunks plan's H7): rubble
//! heaped in a viewed site is stepped, handed back and admitted resting on
//! the grid, the same on every run; the same rubble out of view settles in
//! integers; peers fed the log hold its admitted hunks, draw their own
//! flight after a logged push, and draw the admitted placements once eased.
//! Each beside a control.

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
    heaped_with(seed, |_| {})
}

/// [`heaped`] in a world `edit` changed.
pub(super) fn heaped_with(seed: u64, edit: impl FnOnce(&mut cosmograph::simulation::Genesis)) -> (Session, Id, Id) {
    let (mut session, participant, site, top) = played(seed, edit);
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

/// A drawn plane in a world `edit` changed, with one participant playing a
/// member: the session, the participant, the member's site and the
/// plane's top cell there.
pub(super) fn played(
    seed: u64,
    edit: impl FnOnce(&mut cosmograph::simulation::Genesis),
) -> (Session, Id, Id, i64) {
    let mut genesis = Founding {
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
    edit(&mut genesis);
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
    (session, participant, site, top)
}

pub(super) fn rested(session: &Session, site: Id) {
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
        let out = crate::drive::hunk_minute(&mut session, &[participant]).unwrap();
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
        crate::drive::hunk_minute(&mut again, &[participant]).unwrap();
        assert_eq!(
            again.sim.state_hash(),
            session.sim.state_hash(),
            "seed {seed}"
        );
        // Nothing moves now: the next boundary issues nothing.
        assert!(
            crate::drive::hunk_minute(&mut session, &[participant])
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
        let out = crate::drive::hunk_minute(&mut session, &[watcher]).unwrap();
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

#[test]
fn peers_fed_the_log_hold_its_admitted_hunks_and_draw_them_once_eased() {
    use isometer_core::hunk::MOTION_SCALE;
    use isometer_tactile::{PeerSettings, ShownPose};
    let off = PeerSettings { simulate: false, ..PeerSettings::default() };
    let frame = 1.0 / 60.0;
    let eased = (PeerSettings::default().ease_ms as f32 / 1000.0 / frame).ceil() as usize;
    for seed in 20..23 {
        let (mut session, participant, site) = heaped(seed);
        crate::drive::hunk_minute(&mut session, &[participant]).unwrap();
        rested(&session, site);
        // Two peers joining with the heap at rest.
        let mut on = crate::drive::peer_view(&session.sim, site, PeerSettings::default()).unwrap();
        let mut still = crate::drive::peer_view(&session.sim, site, off).unwrap();
        let feed = |sim: &cosmograph::Simulation, peer: &mut isometer_tactile::Shown| {
            let entry = crate::drive::peer_entry(sim, site).unwrap();
            peer.admit(&entry.admitted(), &entry.waiting).unwrap();
            for (hunk, _, _) in &entry.hunks {
                assert_eq!(peer.admitted(hunk.id), Some((hunk.placement, hunk.revision)));
            }
            assert_eq!(peer.ids().count(), entry.hunks.len());
        };
        feed(&session.sim, &mut on);
        feed(&session.sim, &mut still);
        // A logged push upward, waiting for the host's step.
        let side = 64;
        let push = cosmograph::hunks::WorldEffect::Push {
            shape: Shape::Box { min: [0, -64, 0], max: [side, 256, side] },
            impulse: [0, 4 * MOTION_SCALE, 0],
        };
        session.command(Command::Effect { site, effect: push, by: EditBy::Dev }).unwrap();
        assert!(session.sim.pushes(site).next().is_some(), "seed {seed}: the push waits");
        feed(&session.sim, &mut on);
        feed(&session.sim, &mut still);
        let (heap, _) = session.sim.site_hunks(site).unwrap();
        // Between admissions the simulating peer draws its own flight; the
        // other shows the admitted placements.
        let mut rose = 0.0f32;
        for _ in 0..20 {
            on.advance(frame).unwrap();
            still.advance(frame).unwrap();
            for (h, _) in &heap {
                let admitted = ShownPose::of(&h.placement);
                rose = rose.max(on.pose(h.id).unwrap().at[1] - admitted.at[1]);
                assert_eq!(still.pose(h.id), Some(admitted), "seed {seed}");
            }
        }
        assert!(rose > 0.25, "seed {seed}: rose {rose}");
        crate::drive::hunk_minute(&mut session, &[participant]).unwrap();
        rested(&session, site);
        assert!(session.sim.pushes(site).next().is_none());
        feed(&session.sim, &mut on);
        feed(&session.sim, &mut still);
        for _ in 0..eased {
            on.advance(frame).unwrap();
            still.advance(frame).unwrap();
        }
        let (rest, _) = session.sim.site_hunks(site).unwrap();
        for (h, _) in &rest {
            let want = Some(ShownPose::of(&h.placement));
            assert_eq!(on.pose(h.id), want, "seed {seed}: eased onto the admitted placement");
            assert_eq!(still.pose(h.id), want, "seed {seed}");
        }
    }
}
