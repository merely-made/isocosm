use cosmograph::history::Command;
use cosmograph::schema::Id;
use cosmograph::simulation::Simulation;
use isometer_space::places::{Kind, PlaceId, Places, Rules};
use isometer_space::volume::Volume;

use cosmograph_host::world::World;

use super::Mesocosm;

pub const WINDOW_HALF: i64 = 32;
pub const DEPTH: i64 = 8;

pub fn lift(sim: &Simulation, site: Id) -> Result<Volume, String> {
    let w = window(sim)?;
    sim.volume(site, w.min, w.max, w.depth)
}

pub(crate) fn window(sim: &Simulation) -> Result<cosmograph::operations::Window, String> {
    let side = sim.atlas()?.footprint.side as i64;
    let half = WINDOW_HALF.min(side / 2).max(1);
    let mid = side / 2;
    let min = [(mid - half).max(0); 2];
    let max = [(mid + half).min(side); 2];
    Ok(cosmograph::operations::Window {
        min,
        max,
        depth: DEPTH,
    })
}

pub fn terrain_key(sim: &Simulation) -> String {
    sim.terrain_revision()
}

impl Mesocosm {
    pub(super) fn place_members(&mut self, world: &World) {
        let assignments = assignments(&super::session(world).sim, self.lp.participant);
        if assignments.is_empty() {
            return;
        }
        let _ = world.cut().and_then(|before| {
            world.product(before, |session| {
                assign(session, assignments);
                Ok(())
            })
        });
    }
}

pub(super) fn assign(session: &mut cosmograph::Session, assignments: Vec<(Id, PlaceId)>) {
    for (entity, patch) in assignments {
        let _ = session.command(Command::Patch {
            entity,
            patch: Some(patch),
        });
    }
}

pub(super) fn assignments(sim: &Simulation, participant: Id) -> Vec<(Id, PlaceId)> {
    let Some(site) = sim
        .plays(participant)
        .and_then(|critter| sim.state().population.get(critter))
        .and_then(|e| e.resident_site())
    else {
        return Vec::new();
    };
    let unplaced: Vec<Id> = sim
        .state()
        .population
        .groups
        .iter()
        .filter(|(_, g)| {
            g.entity.alive && g.entity.resident_site() == Some(site) && g.entity.patch.is_none()
        })
        .filter(|(_, g)| !cosmograph::directing::is_participant(&g.entity))
        .map(|(first, _)| *first)
        .collect();
    if unplaced.is_empty() {
        return Vec::new();
    }
    let Ok(places) = lift(sim, site).and_then(|v| Places::derive(&v, Rules::default())) else {
        return Vec::new();
    };
    let patches: Vec<PlaceId> = places
        .places
        .values()
        .filter(|p| p.kind == Kind::Patch)
        .map(|p| p.id)
        .collect();
    if patches.is_empty() {
        return Vec::new();
    }
    unplaced
        .into_iter()
        .enumerate()
        .map(|(k, entity)| (entity, patches[k % patches.len()]))
        .collect::<Vec<_>>()
}
