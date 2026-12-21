use cosmograph_host::world::World;
use cosmograph_overlay::Intent;
use cosmograph_overlay::mesocosm::{
    MesocosmIntent,
};
use serde::{Deserialize, Serialize};

use super::{Envelope, Mesocosm, commit, session};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    NotPlayed,
    Unasked,
    Unbuilt(String),
    Sim(String),
}

pub(crate) mod direct;

impl Mesocosm {
    pub(super) fn apply_envelope(&mut self, world: &World, envelope: &Envelope) -> Result<String, Refusal> {
        let dev = matches!(&envelope.intent, Intent::Game(i) if i.is_dev());
        let tick = session(world).sim.state().tick;
        let outcome = match &envelope.intent {
            Intent::Attention(_) => Ok("attention".to_owned()),
            Intent::Game(_) if envelope.participant.0 != self.lp.participant
                || envelope.tick.0 != tick =>
                Err(Refusal::Sim("envelope names another participant or tick".into())),
            Intent::Game(MesocosmIntent::Nudge(_) | MesocosmIntent::Act(_))
                if self.spatial.continuation.as_ref().is_some_and(|saved|
                    saved.phase != crate::continuation::LoopPhase::Running) =>
                Err(Refusal::Sim("ordinary game actions require the running played loop".into())),
            Intent::Game(MesocosmIntent::Nudge(request))
                if !self.still_offered(&session(world).sim, request) =>
                Err(Refusal::Sim("the selected action changed; choose again".into())),
            Intent::Game(intent) => self.translate(world, intent),
        };
        if dev && outcome.is_ok() {
            self.dev_intents += 1;
        }
        self.sync_loop(world);
        outcome
    }

    fn translate(&mut self, world: &World, intent: &MesocosmIntent) -> Result<String, Refusal> {
        match intent {
            MesocosmIntent::Checkpoint(answer) => self.answer_saved(world, *answer),
            MesocosmIntent::Dev(cosmograph_overlay::mesocosm::DevIntent::ForceBirth { organism }) => {
                let mut game = self.spatial.clone();
                let out = commit(world, |session| game.force_birth(session, organism.0).map_err(Refusal::Sim))?;
                self.spatial = game;
                Ok(out)
            },
            MesocosmIntent::Dev(cosmograph_overlay::mesocosm::DevIntent::EndEpoch) => {
                let ticks = {
                    let session = session(world);
                    let epoch = session.sim.genesis().rules.epoch_ticks.max(1);
                    let left = epoch - session.sim.state().tick % epoch;
                    left.saturating_sub(self.lp.pace.round)
                };
                let mut game = self.spatial.clone();
                commit(world, |session| {
                    for _ in 0..ticks { let _flows = game.advance_clock(session).map_err(Refusal::Sim)?; }
                    Ok(())
                })?;
                self.spatial = game;
                Ok(format!("advanced {ticks}"))
            },
            _ => {
                let (participant, round) = (self.lp.participant, self.lp.pace.round);
                commit(world, |session| direct::apply(session, participant, round, intent))
            },
        }
    }
}
