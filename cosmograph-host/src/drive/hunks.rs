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
//! what it draws (brief §9, peers; case 1317): [`peer_view`] over the same
//! ground, fed each log entry's [`peer_entry`]. What it hands back is the
//! foreground's alone.

use std::collections::BTreeSet;

use cosmograph::{
    Command, Session, Simulation,
    hunks::{Moved, Pushed},
    schema::{Id, Tick},
};
use isometer_core::hunk::{Hunk, HunkContent, HunkId, MOTION_SCALE, Rest};
use isometer_space::Atlas;
use isometer_tactile::{
    Admitted, GRAVITY, MassProperties, PeerSettings, Shown, TactileWorld, mass, time_scale,
    voxel_profile::GroundVoxelProfile,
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
///
/// # Errors
///
/// The site has no ground to build, or a hunk no body.
pub fn hunk_handbacks(sim: &Simulation, site: Id, steps: u32) -> Result<Vec<Moved>, String> {
    Ok(stepped(sim, site, steps)?.0)
}

/// [`hunk_handbacks`] with the steps it took.
pub(crate) fn stepped(sim: &Simulation, site: Id, steps: u32) -> Result<(Vec<Moved>, u32), String> {
    let (hunks, joints) = sim.site_hunks(site)?;
    if !hunks.iter().any(|(h, _)| h.rest == Rest::Moving) {
        return Ok((Vec::new(), 0));
    }
    let mut world = ground(sim, site)?;
    // Held hunks ride their holders, which this world does not pose.
    let mut present = BTreeSet::new();
    for (hunk, content) in hunks
        .iter()
        .filter(|(h, _)| !matches!(h.rest, Rest::Held { .. }))
    {
        world
            .set_hunk(hunk, content, weighed(sim, site, hunk, content)?, None)
            .map_err(|e| e.to_string())?;
        present.insert(hunk.id);
        for p in sim.pushes(site).filter(|p| p.hunk == hunk.id) {
            world
                .push(hunk.id, impulse(sim, p))
                .map_err(|e| e.to_string())?;
        }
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
    let mut taken = 0;
    while taken < steps {
        world.step(dt).map_err(|e| e.to_string())?;
        taken += 1;
        if world.moved().iter().all(|m| m.3) {
            break;
        }
    }
    let moved = world
        .moved()
        .into_iter()
        .map(|(id, revision, placement, asleep)| Moved {
            id,
            revision,
            placement,
            asleep,
        })
        .collect();
    Ok((moved, taken))
}

/// A tick boundary's hunks for `viewers`' views (one participant's in a
/// lone game, every seat's at a table): each viewed site with a hunk moving
/// hands back what its foreground stepped, and every other such site
/// settles. Returns the commands' outcomes in site order.
///
/// # Errors
///
/// A site cannot be stepped, or the sim refuses its command.
pub fn hunk_minute(session: &mut Session, viewers: &[Id]) -> Result<Vec<String>, String> {
    let steps = hunk_steps(&session.sim);
    hunk_boundary(session, viewers, steps)
}

/// The hunks an act moved while turns are held (brief §9): as at a tick
/// boundary, with the world's settle step budget in place of the tick's
/// steps.
///
/// # Errors
///
/// As [`hunk_minute`].
pub fn hunk_act(session: &mut Session, viewers: &[Id]) -> Result<Vec<String>, String> {
    let steps = session.sim.genesis().world.hunks.settle_steps;
    hunk_boundary(session, viewers, steps)
}

/// Advances `ticks` with every tick boundary's hunks (brief §9, §11.7), as
/// a clock that jumps a span owes them. A replay advances once from each
/// logged entry to the next, and a world reached by two advances need not
/// be the one a single advance reaches, so every advance here is a single
/// one from the session as its last entry left it: to the first tick that
/// ends with a hunk moving, where its [`hunk_minute`] logs the placements,
/// or to the span's end. With nothing set moving that is one copy and one
/// advance; a hunk set moving inside the span is found by probes from the
/// same start, doubling and then halving.
///
/// # Errors
///
/// The clock refuses the span, or [`hunk_minute`]'s.
pub fn hunk_span(session: &mut Session, viewers: &[Id], ticks: Tick) -> Result<Vec<String>, String> {
    let end = session
        .sim
        .state()
        .tick
        .checked_add(ticks)
        .ok_or("clock overflow")?;
    let mut out = Vec::new();
    while session.sim.state().tick < end {
        let now = session.sim.state().tick;
        // A hunk moving now is most often still moving a tick on.
        let mut still = now;
        let mut next = None;
        if !at_rest(session)? {
            let probe = reach(session, now + 1)?;
            match at_rest(&probe)? {
                true => still = now + 1,
                false => next = Some(probe),
            }
        }
        *session = match next {
            Some(next) => next,
            None => first_moving(session, still, end)?,
        };
        out.extend(hunk_minute(session, viewers)?);
    }
    Ok(out)
}

fn at_rest(session: &Session) -> Result<bool, String> {
    Ok(session.sim.moving_sites()?.is_empty())
}

/// `base` after one advance to `tick`.
fn reach(base: &Session, tick: Tick) -> Result<Session, String> {
    let mut session = base.clone();
    session.advance(tick - base.sim.state().tick)?;
    Ok(session)
}

/// `base` after one advance to the first tick past `still` that ends with a
/// hunk moving, or to `end` when none does; every tick up to `still` is
/// known to end at rest.
fn first_moving(base: &Session, mut still: Tick, end: Tick) -> Result<Session, String> {
    let ahead = reach(base, end)?;
    if at_rest(&ahead)? {
        return Ok(ahead);
    }
    let (mut moving, mut found, mut width): (Tick, Session, Tick) = (end, ahead, 1);
    while still.saturating_add(width) < moving {
        let at = still + width;
        let probe = reach(base, at)?;
        if at_rest(&probe)? {
            still = at;
            width = width.saturating_mul(2);
        } else {
            (moving, found) = (at, probe);
        }
    }
    while moving - still > 1 {
        let mid = still + (moving - still) / 2;
        let probe = reach(base, mid)?;
        match at_rest(&probe)? {
            true => still = mid,
            false => (moving, found) = (mid, probe),
        }
    }
    Ok(found)
}

fn hunk_boundary(session: &mut Session, viewers: &[Id], steps: u32) -> Result<Vec<String>, String> {
    let moving = session.sim.moving_sites()?;
    if moving.is_empty() {
        return Ok(Vec::new());
    }
    let viewed: BTreeSet<Id> = viewers
        .iter()
        .flat_map(|v| session.sim.viewed_sites(*v))
        .collect();
    let mut out = Vec::new();
    for site in moving {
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

/// A site's ground as the foreground steps it: the store alone, with
/// [`DEPTH`] cells under the window's lowest soil, fluids clear, gravity
/// set, and no hunk.
fn ground(sim: &Simulation, site: Id) -> Result<TactileWorld, String> {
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
    Ok(world)
}

/// A hunk's mass from its books, each voxel weighted by its material.
fn weighed(sim: &Simulation, site: Id, hunk: &Hunk, content: &HunkContent) -> Result<MassProperties, String> {
    let books = sim.hunk_mass(site, hunk.id).max(1) as f32;
    mass(content, hunk.pivot, |v| sim.voxel_weight(v), books).map_err(|e| e.to_string())
}

/// A world effect's push as an impulse: its change of velocity, in
/// 1/`MOTION_SCALE` cells a scaled second, taken by the hunk's books.
fn impulse(sim: &Simulation, p: &Pushed) -> [f32; 3] {
    let books = sim.hunk_mass(p.site, p.hunk).max(1) as f32;
    p.impulse.map(|c| c as f32 / MOTION_SCALE as f32 * books)
}

/// A peer's own view of `site`'s hunks (brief §9; case 1317), over the
/// ground the foreground steps, at its step rate and the world's time
/// scale. Feed it each log entry's [`peer_entry`].
///
/// # Errors
///
/// The site has no ground to build.
pub fn peer_view(sim: &Simulation, site: Id, settings: PeerSettings) -> Result<Shown, String> {
    let scale = time_scale(sim.genesis().world.base_unit_micrometres);
    Ok(Shown::new(settings, ground(sim, site)?, scale, HUNK_STEPS_PER_SECOND))
}

/// `site`'s hunks as a log entry leaves them, for a peer's view: each with
/// its content and mass, and the pushes waiting for the host's step.
pub struct PeerEntry {
    pub hunks: Vec<(Hunk, HunkContent, MassProperties)>,
    pub waiting: Vec<(HunkId, [f32; 3])>,
}

impl PeerEntry {
    /// The hunks as [`Shown::admit`] takes them. A split's parent is not
    /// in the log, so a new hunk starts from rest.
    pub fn admitted(&self) -> Vec<Admitted<'_>> {
        self.hunks
            .iter()
            .map(|(hunk, content, mass)| Admitted { hunk, content, mass: *mass, from: None })
            .collect()
    }
}

/// Reads [`PeerEntry`] for `site` from a peer's replica of the sim.
///
/// # Errors
///
/// The site is unknown, or a hunk's mass cannot be built.
pub fn peer_entry(sim: &Simulation, site: Id) -> Result<PeerEntry, String> {
    let (hunks, _) = sim.site_hunks(site)?;
    let hunks = hunks
        .into_iter()
        .map(|(hunk, content)| {
            let m = weighed(sim, site, &hunk, &content)?;
            Ok((hunk, content, m))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let waiting = sim.pushes(site).map(|p| (p.hunk, impulse(sim, p))).collect();
    Ok(PeerEntry { hunks, waiting })
}
