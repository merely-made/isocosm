use cosmograph::schema::Id;
use cosmograph::simulation::Simulation;
use mesocosm_views::Lost;

use super::Host;
use crate::input;

impl Host {
    pub(super) fn followed(&self) -> Option<Id> {
        self.follow.or_else(|| self.runtime.critter()).or_else(|| self.runtime.watched_critter())
    }

    pub(super) fn follow_at(&self) -> [i32; 3] {
        let Some(scene) = self.drawn_scene() else {
            return [0, 0, 0];
        };
        self.followed()
            .and_then(|id| scene.at(id))
            .unwrap_or_else(|| crate::played::layout::centre(&scene.window))
    }

    pub(super) fn view_centre(
        &self,
        scene: &crate::section::SiteScene,
        at: [i32; 3],
        half: f32,
    ) -> [f32; 3] {
        let camera = self.config.camera;
        if scene.window.chart.is_some() && camera.is_surface() {
            let [right, up, _] = camera.basis();
            let along = up[0].hypot(up[2]);
            return [
                at[0] as f32 + right[0] * self.pan.x + up[0] / along * self.pan.y,
                at[1] as f32,
                at[2] as f32 + right[2] * self.pan.x + up[2] / along * self.pan.y,
            ];
        }
        crate::section::centre_on(at, self.pan, half, camera)
    }

    pub(super) fn follow_key(&mut self, action: input::DevKey) {
        let sim = self.runtime.sim();
        let from = self.followed();
        self.follow = match action {
            input::DevKey::FollowSelf => None,
            input::DevKey::FollowNext => next_living(&sim, from, false),
            input::DevKey::FollowBack => next_living(&sim, from, true),
            _ => self.follow,
        };
        self.follow_lost = None;
        if self.follow == self.runtime.critter() {
            self.follow = None;
        }
    }

    pub(super) fn update_follow(&mut self, sim: &Simulation) {
        let Some(target) = self.follow else { return };
        let pop = &sim.state().population;
        if pop.get(target).is_some_and(|e| e.alive) {
            return;
        }
        self.follow_lost = Some(mesocosm_views::lost_of(target, sim.state().tick));
        self.follow = None;
    }

    pub(super) fn follow_reading(
        &self,
        sim: &Simulation,
    ) -> (Option<mesocosm_views::Follow>, Option<Lost>) {
        let follow = self
            .followed()
            .and_then(|id| mesocosm_views::follow_of(sim, id));
        (follow, self.follow_lost)
    }
}

fn next_living(sim: &Simulation, from: Option<Id>, back: bool) -> Option<Id> {
    let groups = &sim.state().population.groups;
    let ids: Vec<Id> = groups
        .iter()
        .filter(|(_, group)| group.entity.alive)
        .map(|(id, _)| *id)
        .collect();
    let from = from?;
    if back {
        ids.iter()
            .rev()
            .find(|id| **id < from)
            .or(ids.last())
            .copied()
    } else {
        ids.iter().find(|id| **id > from).or(ids.first()).copied()
    }
}
