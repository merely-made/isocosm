use super::{Mesocosm, commit, session};
use crate::runtime::translate::Refusal;
use cosmograph::attention::{Region, Target, WindowAttention};
use cosmograph_host::world::World;

const PROFILE: &str = "mesocosm";

use cosmograph::attention::DEPLOYMENT;

fn pinned(sim: &cosmograph::Simulation, participant: u64, profile: &str) -> std::collections::BTreeSet<Target> {
    sim.window_for(participant, profile)
        .and_then(|w| sim.attention_window(participant, w.id()).ok())
        .map(|(_, _, attention)| attention.pinned)
        .unwrap_or_default()
}

pub(super) const FRAME_TIER: bool = true;

pub(super) fn pins(sim: &cosmograph::Simulation, participant: u64) -> std::collections::BTreeSet<Target> {
    pinned(sim, participant, PROFILE)
}

pub(crate) fn deploy(session: &mut cosmograph::Session, participant: u64,
    members: impl IntoIterator<Item = u64>) -> Result<(), String> {
    let attention = WindowAttention {
        examined: None, pinned: members.into_iter().map(Target::Entity).collect(),
    };
    match session.sim.window_for(participant, DEPLOYMENT) {
        Some(window) if attention.pinned.is_empty() => session.close_attention(participant, window).map(drop),
        Some(window) => session.replace_attention(participant, window, DEPLOYMENT.into(), attention).map(drop),
        None if attention.pinned.is_empty() => Ok(()),
        None => session.attach_window(participant, DEPLOYMENT.into(), attention).map(drop),
    }
}

impl Mesocosm {
    pub(super) fn frame_attention(&self, world: &World) {
        let participant = self.lp.participant;
        let Some(attention) = desired(&session(world).sim, &self.spatial, participant) else {
            return;
        };
        let _ = commit(world, |session| {
            apply(session, participant, attention).map_err(Refusal::Sim)
        });
    }
}

fn desired(
    sim: &cosmograph::Simulation,
    game: &crate::spatial::Game,
    participant: u64,
) -> Option<WindowAttention> {
    let saved = game.continuation.as_ref();
    let watched = saved.and_then(|saved| saved.watched_critter);
    let critter = sim.plays(participant).or(watched);
    let Some(t) = sim.genesis().rules.spatial_templates.as_ref() else {
        return None;
    };
    let follows_site =
        t.version >= cosmograph::spatial::embodiment::BANDS && sim.genesis().rules.daily.is_some();
    let founding = saved.and_then(|s| s.founding_site).filter(|_| follows_site);
    if critter.is_none() && founding.is_none() {
        return None;
    }
    let examined = critter
        .and_then(|id| sim.state().spatial_poses.get(&id))
        .map(|at| {
            let w = cosmograph::spatial::embodiment::site_window(t, at.pose.at);
            Region::Frame {
                site: at.site,
                min: w.min,
                max: w.max,
            }
        })
        .or_else(|| {
            if !follows_site {
                return None;
            }
            let here = critter
                .and_then(|id| sim.state().population.get(id))
                .and_then(|e| e.resident_site());
            here.or(founding).map(Region::Site)
        });
    if examined.is_none() && watched.is_none() && !follows_site {
        return None;
    }
    let mut pinned = pins(sim, participant);
    if saved.is_none_or(|s| s.managed.is_none())
        && let Some(id) = watched.filter(|id| sim.state().population.get(*id).is_some_and(|e| e.alive)) {
        pinned.insert(Target::Entity(id));
    }
    let attention = WindowAttention { examined, pinned };
    let held = sim
        .window_for(participant, PROFILE)
        .and_then(|w| sim.attention_window(participant, w.id()).ok());
    if held.is_some_and(|(_, _, value)| value == attention) {
        return None;
    }
    Some(attention)
}

fn apply(
    session: &mut cosmograph::Session,
    participant: u64,
    attention: WindowAttention,
) -> Result<(), String> {
    match session.sim.window_for(participant, PROFILE) {
        Some(w) => session
            .replace_attention(participant, w, PROFILE.into(), attention)
            .map(|_| ()),
        None => session
            .attach_window(participant, PROFILE.into(), attention)
            .map(|_| ()),
    }
}

pub(crate) fn between_rounds(
    session: &mut cosmograph::Session,
    game: &crate::spatial::Game,
    participant: u64,
) {
    if game.driver.is_none() && game.members.is_empty() && game.sight.is_none() {
        let assignments = super::placing::assignments(&session.sim, participant);
        super::placing::assign(session, assignments);
    }
    if FRAME_TIER && let Some(attention) = desired(&session.sim, game, participant) {
        let _ = apply(session, participant, attention);
    }
}
