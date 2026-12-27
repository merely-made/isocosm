use cosmograph::attention::{Region, Target, WindowAttention};
use cosmograph_host::world::World;
use super::{Mesocosm, commit, session};
use crate::runtime::translate::Refusal;

const PROFILE: &str = "mesocosm";

pub(super) const FRAME_TIER: bool = true;

impl Mesocosm {
    pub(super) fn frame_attention(&self, world: &World) {
        let participant = self.lp.participant;
        let attention = {
            let s = session(world);
            let sim = &s.sim;
            let saved = self.spatial.continuation.as_ref();
            let watched = saved.and_then(|saved| saved.watched_critter);
            let critter = sim.plays(participant).or(watched);
            let Some(t) = sim.genesis().rules.spatial_templates.as_ref() else { return };
            let follows_site = t.version >= cosmograph::spatial::embodiment::BANDS && sim.genesis().rules.daily.is_some();
            let founding = saved.and_then(|s| s.founding_site).filter(|_| follows_site);
            if critter.is_none() && founding.is_none() { return; }
            let examined = critter.and_then(|id| sim.state().spatial_poses.get(&id)).map(|at| {
                let w = cosmograph::spatial::embodiment::site_window(t, at.pose.at);
                Region::Frame { site: at.site, min: w.min, max: w.max }
            }).or_else(|| {
                if !follows_site { return None; }
                let here = critter.and_then(|id| sim.state().population.get(id)).and_then(|e| e.resident_site());
                here.or(founding).map(Region::Site)
            });
            if examined.is_none() && watched.is_none() && !follows_site { return; }
            let pinned = watched.filter(|id| sim.state().population.get(*id)
                .is_some_and(|e| e.alive)).map(Target::Entity).into_iter().collect();
            let attention = WindowAttention { examined, pinned };
            let held = sim.window_for(participant, PROFILE)
                .and_then(|w| sim.attention_window(participant, w.id()).ok());
            if held.is_some_and(|(_, _, value)| value == attention) { return; }
            attention
        };
        let _ = commit(world, |session| {
            let changed = match session.sim.window_for(participant, PROFILE) {
                Some(w) => session.replace_attention(participant, w, PROFILE.into(), attention),
                None => session.attach_window(participant, PROFILE.into(), attention).map(|_| String::new()),
            };
            changed.map(|_| ()).map_err(Refusal::Sim)
        });
    }
}
