// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Each tick boundary's hunks (destructible volumes brief §9; the hunks
//! plan's H7). A site in view steps its hunks in a tactile world built from
//! the record: the store alone as ground, each hunk a body at its admitted
//! placement, moving ones dynamic from rest, joints as the site holds
//! them. Stepped at sixty a second until every moving hunk sleeps or the
//! tick's steps run out, each moving hunk is handed back quantized and the
//! sim admits or refuses it. Every other site with a hunk still moving is
//! out of view, where nothing steps: it takes the integer settle. Both are
//! logged commands, so a replay admits the same placements.
//!
//! A host showing hunks between ticks keeps a tactile world of its own for
//! what it draws (brief §9, peers); what it hands back is this.

use std::collections::BTreeSet;

use cosmograph::{Command, Session, Simulation, hunks::Moved, schema::Id};
use isometer_core::hunk::Rest;
use isometer_space::Atlas;
use isometer_tactile::{
    GRAVITY, TactileWorld, mass, time_scale, voxel_profile::GroundVoxelProfile,
};

/// Physics steps per scaled second of the tick's foreground: sixty, as for
/// bodies, in the tactile world's scaled time ([`time_scale`]).
pub const HUNK_STEPS_PER_SECOND: u32 = 60;

/// Cells of rock held under a site window's lowest soil, so a dug hunk
/// lands on something.
const DEPTH: i64 = 16;

/// The steps one tick's foreground takes at most: the tick's real seconds
/// in scaled time, at [`HUNK_STEPS_PER_SECOND`].
pub fn hunk_steps(sim: &Simulation) -> u32 {
    let tick = sim
        .genesis()
        .rules
        .tick_microseconds
        .unwrap_or(cosmograph::rules::MINUTE_MICROSECONDS);
    let scaled = tick as f64 / 1_000_000.0 / time_scale(sim.genesis().world.base_unit_micrometres);
    (scaled * f64::from(HUNK_STEPS_PER_SECOND))
        .ceil()
        .clamp(1.0, f64::from(u32::MAX)) as u32
}

/// Steps `site`'s hunks for at most `steps` steps and hands back each one
/// still dynamic, in id order. Empty when nothing in the site moves.
pub fn hunk_handbacks(sim: &Simulation, site: Id, steps: u32) -> Result<Vec<Moved>, String> {
    let (hunks, joints) = sim.site_hunks(site)?;
    if !hunks.iter().any(|(h, _)| h.rest == Rest::Moving) {
        return Ok(Vec::new());
    }
    let atlas = sim.atlas()?;
    let side = i64::try_from(Atlas::footprint(&atlas).side).map_err(|_| "a site side past i64")?;
    let volume = sim.store_volume(site, [0, 0], [side, side], DEPTH)?;
    let water = Atlas::materials(&atlas)?.water;
    let profile = GroundVoxelProfile::from_ground(volume.ground())
        .map_err(|e| e.to_string())?
        .with_fluids([water]);
    let mut world = TactileWorld::from_profile(&profile).map_err(|e| e.to_string())?;
    world
        .set_frame(volume.to_ground([0, 0, 0]).map(|c| -i64::from(c)))
        .map_err(|e| e.to_string())?;
    world.set_gravity(GRAVITY).map_err(|e| e.to_string())?;
    // Held hunks ride their holders, which this world does not pose.
    let mut present = BTreeSet::new();
    for (hunk, content) in hunks
        .iter()
        .filter(|(h, _)| !matches!(h.rest, Rest::Held { .. }))
    {
        let books = sim.hunk_mass(site, hunk.id).max(1) as f32;
        let m =
            mass(content, hunk.pivot, |v| sim.voxel_weight(v), books).map_err(|e| e.to_string())?;
        world
            .set_hunk(hunk, content, m, None)
            .map_err(|e| e.to_string())?;
        present.insert(hunk.id);
    }
    let held = |end: isometer_core::hunk::Anchor| match end {
        isometer_core::hunk::Anchor::Hunk(id, _) => present.contains(&id),
        isometer_core::hunk::Anchor::Ground(_) => true,
    };
    let joints: Vec<_> = joints
        .into_iter()
        .filter(|j| held(j.a) && held(j.b))
        .collect();
    world.set_joints(&joints).map_err(|e| e.to_string())?;
    let dt = 1.0 / HUNK_STEPS_PER_SECOND as f32;
    for _ in 0..steps {
        world.step(dt).map_err(|e| e.to_string())?;
        if world.moved().iter().all(|m| m.3) {
            break;
        }
    }
    Ok(world
        .moved()
        .into_iter()
        .map(|(id, revision, placement, asleep)| Moved {
            id,
            revision,
            placement,
            asleep,
        })
        .collect())
}

/// A tick boundary's hunks for `participant`'s view: each viewed site with
/// a hunk moving hands back what its foreground stepped, and every other
/// such site settles. Returns the commands' outcomes in site order.
pub fn hunk_minute(session: &mut Session, participant: Id) -> Result<Vec<String>, String> {
    let viewed = session.sim.viewed_sites(participant);
    let steps = hunk_steps(&session.sim);
    let mut out = Vec::new();
    for site in session.sim.moving_sites()? {
        let command = if viewed.contains(&site) {
            let moved = hunk_handbacks(&session.sim, site, steps)?;
            Command::AdmitHunks { site, moved }
        } else {
            Command::SettleHunks { site }
        };
        out.push(session.command(command)?);
    }
    Ok(out)
}
