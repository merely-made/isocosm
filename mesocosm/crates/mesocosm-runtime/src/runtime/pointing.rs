use super::*;
use cosmograph_overlay::{
    PlaceHandle,
    mesocosm::{Nudge, NudgeTarget, Sighting},
};

pub type PointOffers = cosmograph_host::drive::input::PointOffers<Envelope>;

impl Mesocosm {
    pub(super) fn sighting(
        &self,
        sim: &Simulation,
        actor: Id,
        target: NudgeTarget,
    ) -> Option<Sighting> {
        let state = sim.state();
        let body = state.population.get(actor)?;
        if !body.alive || self.held() || sim.bond(self.lp.participant, actor).is_none() {
            return None;
        }
        let from = PlaceHandle(body.resident_site()?);
        let (at, living) = match target {
            NudgeTarget::Place(place) => {
                state.sites.get(&place.0)?;
                (place, None)
            },
            NudgeTarget::Thing(id) => {
                let target = state.population.get(id.0)?;
                if cosmograph::directing::is_participant(target) {
                    return None;
                }
                (PlaceHandle(target.resident_site()?), Some(target.alive))
            },
        };
        Some(Sighting { from, at, living })
    }

    pub(super) fn refine_sight(
        &self,
        sim: &Simulation,
        observer: Id,
        visible: View,
    ) -> Result<View, String> {
        let (site, sight) = self
            .spatial
            .sight(sim, observer, &visible)?
            .ok_or("marked sight source is missing")?;
        if sight.observer != observer {
            return Err("sight observer is not the currently played critter".into());
        }
        site.refine(sim, self.lp.mode, &sight)
    }

    pub(super) fn visible_pick(&self, sim: &Simulation, actor: Id, pick: Pick) -> bool {
        if self.spatial.version().is_err() || sim.plays(self.lp.participant) != Some(actor) {
            return false;
        }
        if self.lp.mode == Mode::Creative {
            return true;
        }
        let mut view = cosmograph::directing::readings::view(sim, actor, self.lp.mode);
        if self.spatial.has_sight_source() {
            let Ok(refined) = self.refine_sight(sim, actor, view) else {
                return false;
            };
            view = refined;
        }
        match pick {
            Pick::Thing(id) => view.shows(id),
            Pick::Place(id) => view.sites.contains(&id),
            Pick::Nothing => false,
        }
    }

    pub(super) fn still_offered(&self, sim: &Simulation, nudge: &Nudge) -> bool {
        let Some(shown) = nudge.sighting else {
            return true;
        };
        let pick = match nudge.target {
            NudgeTarget::Place(id) => Pick::Place(id.0),
            NudgeTarget::Thing(id) => Pick::Thing(id.0),
        };
        self.sighting(sim, nudge.entity.0, nudge.target) == Some(shown)
            && self.visible_pick(sim, nudge.entity.0, pick)
    }
}

impl Runtime {
    pub fn point_offers(
        &self,
        picks: impl IntoIterator<Item = Pick>,
        context: &Context,
    ) -> Result<PointOffers, String> {
        self.driver.point_offers(picks, Button::Primary, context)
    }

    pub fn point(
        &mut self,
        shown: &PointOffers,
        pointed: &Pointed,
        context: &Context,
    ) -> Result<bool, InputRefusal> {
        if self.synchronize_view().is_err()
            || !self.critter().is_some_and(|actor| {
                self.product()
                    .visible_pick(&self.sim(), actor, pointed.pick)
            })
        {
            return Err(InputRefusal::Stale {
                picked: pointed.revision,
                current: self.revision().map_err(InputRefusal::World)?,
            });
        }
        self.input_now();
        self.driver.point(shown, pointed, context)
    }
}
