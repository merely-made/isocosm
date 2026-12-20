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

pub const HUNK_STEPS_PER_SECOND: u32 = 60;

const DEPTH: i64 = 16;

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

pub fn hunk_handbacks(sim: &Simulation, site: Id, steps: u32) -> Result<Vec<Moved>, String> {
    Ok(stepped(sim, site, steps)?.0)
}

pub(crate) fn stepped(sim: &Simulation, site: Id, steps: u32) -> Result<(Vec<Moved>, u32), String> {
    let (hunks, joints) = sim.site_hunks(site)?;
    if !hunks.iter().any(|(h, _)| h.rest == Rest::Moving) {
        return Ok((Vec::new(), 0));
    }
    let mut world = ground(sim, site)?;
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

pub fn hunk_minute(session: &mut Session, viewers: &[Id]) -> Result<Vec<String>, String> {
    let steps = hunk_steps(&session.sim);
    hunk_boundary(session, viewers, steps)
}

pub fn hunk_act(session: &mut Session, viewers: &[Id]) -> Result<Vec<String>, String> {
    let steps = session.sim.genesis().world.hunks.settle_steps;
    hunk_boundary(session, viewers, steps)
}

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

fn reach(base: &Session, tick: Tick) -> Result<Session, String> {
    let mut session = base.clone();
    session.advance(tick - base.sim.state().tick)?;
    Ok(session)
}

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

fn weighed(sim: &Simulation, site: Id, hunk: &Hunk, content: &HunkContent) -> Result<MassProperties, String> {
    let books = sim.hunk_mass(site, hunk.id).max(1) as f32;
    mass(content, hunk.pivot, |v| sim.voxel_weight(v), books).map_err(|e| e.to_string())
}

fn impulse(sim: &Simulation, p: &Pushed) -> [f32; 3] {
    let books = sim.hunk_mass(p.site, p.hunk).max(1) as f32;
    p.impulse.map(|c| c as f32 / MOTION_SCALE as f32 * books)
}

pub fn peer_view(sim: &Simulation, site: Id, settings: PeerSettings) -> Result<Shown, String> {
    let scale = time_scale(sim.genesis().world.base_unit_micrometres);
    Ok(Shown::new(settings, ground(sim, site)?, scale, HUNK_STEPS_PER_SECOND))
}

pub struct PeerEntry {
    pub hunks: Vec<(Hunk, HunkContent, MassProperties)>,
    pub waiting: Vec<(HunkId, [f32; 3])>,
}

impl PeerEntry {
    pub fn admitted(&self) -> Vec<Admitted<'_>> {
        self.hunks
            .iter()
            .map(|(hunk, content, mass)| Admitted { hunk, content, mass: *mass, from: None })
            .collect()
    }
}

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
