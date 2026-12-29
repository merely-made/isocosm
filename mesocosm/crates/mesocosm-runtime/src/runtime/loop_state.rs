use super::{Envelope, Mesocosm, Refusal, Runtime, commit, session};
use crate::{spatial::Game, continuation::{self, Continuation, LoopInput, LoopReading,
    LoopSettings, LoopPhase, LoopAction, LoopAnswer, SavedProposal, Origin}, succession::Occasion};
use cosmograph_host::world::World;
use cosmograph_overlay::{OrdinaryAccess, ParticipantHandle, EntityHandle, Seat, Tick};
use cosmograph::directing::interim::Happening;

impl Mesocosm {
    pub(crate) fn loop_settings(&self) -> LoopSettings {
        let kept = self.spatial.continuation.as_ref().map(|saved| saved.settings);
        LoopSettings { mode: self.lp.mode, pace: self.lp.pace, on_collapse: self.lp.on_collapse,
            rounds: kept.map(|s| s.rounds).unwrap_or_default(), condition: kept.is_some_and(|s| s.condition) }
    }

    pub(crate) fn loop_game(&self, world: &World, queued: Vec<Envelope>) -> Game {
        let mut game=self.local_game(world,queued);
        crate::continuation::rebind(&session(world),&mut game);
        game
    }

    pub(crate) fn local_game(&self,world:&World,queued:Vec<Envelope>)->Game {
        let _span = crate::profile::Span::new("loop_game.total");
        let mut game = self.spatial.clone();
        let prior = game.continuation.as_ref();
        let phase = match prior.map(|p| p.phase) {
            Some(LoopPhase::Watching) => LoopPhase::Watching,
            Some(LoopPhase::NewWorldRequested) => LoopPhase::NewWorldRequested,
            Some(LoopPhase::WorldEnded) => LoopPhase::WorldEnded,
            _ if prior.is_some_and(|saved| saved.world_end.is_some()) => LoopPhase::WorldEnded,
            _ if self.happenings.iter().any(|h| matches!(h, Happening::WorldEnded { .. })) => LoopPhase::WorldEnded,
            _ if self.checkpoint.as_ref().is_some_and(|c|
                matches!(&c.occasion, Occasion::Loss(loss) if loss.next.is_none()) && c.heirs.is_empty()) =>
                LoopPhase::LineageEnded,
            _ if self.checkpoint.is_some() => LoopPhase::Held,
            _ => LoopPhase::Running,
        };
        let session = session(world);
        let played = session.sim.plays(self.lp.participant);
        let proposed = self.proposed.iter().map(|p| SavedProposal { offer: p.offer,
            script: p.script.clone(), cells: p.cells.clone(),
            commands: played.map(|id| p.commands(id)).unwrap_or_default() }).collect();
        let mut saved = Continuation { version: continuation::VERSION,
            participant: self.lp.participant, settings: self.loop_settings(),
            native: String::new(), native_entries: 0, native_tick: 0, physical: String::new(), phase,
            checkpoint: self.checkpoint.clone(), review: self.review.clone(), proposed,
            happenings: self.happenings.clone(), windows: self.windows.clone(),
            expression: self.authored.as_ref().map(|authored| authored.saved()),
            watched_critter: prior.and_then(|p| p.watched_critter),
            founding_site: prior.and_then(|p| p.founding_site),
            managed: prior.and_then(|p| p.managed.clone()),
            ended_lineage: self.happenings.iter().find_map(|h| match h {
                Happening::LineageEnded { lineage } => Some(lineage.clone()), _ => None,
            }).or_else(|| prior.and_then(|p| p.ended_lineage.clone())),
            world_end: prior.and_then(|p| p.world_end.clone()),
            queued,
            round: prior.and_then(|p| p.round.clone()),
            origin: prior.and_then(|p| p.origin.clone()), fault: self.fault.clone(),
            ending: self.lp.ending };
        saved.native_entries=session.entries.len() as u64;
        saved.native_tick=session.sim.state().tick;
        game.continuation = Some(saved);
        game.version = game.current_version();
        game
    }

    pub(crate) fn sync_loop(&mut self, world: &World) { self.spatial = self.loop_game(world, Vec::new()); }

    pub(crate) fn retain_origin(&mut self, world: &World) {
        self.sync_loop(world);
        if let Some(saved) = &mut self.spatial.continuation {
            saved.origin = Some(Origin { start: self.founded.start,
                handover: self.lp.handover, habitable_at: self.lp.habitable_at });
        }
    }

    pub(crate) fn restore_loop(&mut self, world: &World) -> Result<(), String> {
        let _span = crate::profile::Span::new("restore_loop.total");
        let Some(saved) = &self.spatial.continuation else { return Ok(()); };
        saved.validate_session(&session(world), &self.spatial)?;
        self.install_current()
    }

    // Only for an accepted transaction or a completed, revision-checked worker.
    pub(super) fn install_current(&mut self)->Result<(),String>{
        let Some(saved)=&self.spatial.continuation else {return Ok(())};
        self.lp.participant = saved.participant;
        self.lp.mode = saved.settings.mode;
        self.lp.pace = saved.settings.pace;
        self.lp.on_collapse = saved.settings.on_collapse;
        self.founded.mode = saved.settings.mode;
        self.founded.pace = saved.settings.pace;
        self.founded.on_collapse = saved.settings.on_collapse;
        if let Some(origin) = &saved.origin {
            self.founded.start = origin.start;
            self.lp.handover = origin.handover;
            self.lp.habitable_at = origin.habitable_at;
        }
        self.lp.ending = saved.ending;
        self.checkpoint = saved.checkpoint.clone();
        self.review = saved.review.clone();
        self.happenings = saved.happenings.clone();
        self.windows = saved.windows.clone();
        self.fault = saved.fault.clone();
        self.authored = saved.expression.as_ref().map(crate::review::Authored::from_saved).transpose()?;
        if let Some(authored) = &self.authored { self.terms = authored.terms().clone(); }
        self.proposed = saved.proposed.iter().map(|p| {
            let parts = p.commands.iter().filter_map(|c| match c {
                cosmograph::Command::Express { part, tracts, .. } => Some((*part, tracts.clone())),
                _ => None,
            }).collect();
            crate::review::Proposed { offer: p.offer, script: p.script.clone(), cells: p.cells.clone(),
                allocation: p.cells.is_ok().then_some(mesocosm_phenotype::express::Allocation { parts }) }
        }).collect();
        Ok(())
    }

    pub(super) fn question_reading(&self, world: &World, queued: Vec<Envelope>) -> Result<LoopReading, String> {
        let game = self.loop_game(world, queued);
        let access = self.loop_access(world);
        let session = session(world);
        let visible = continuation::admission::visible(&session, &game, access)
            .map_err(|why| format!("{why:?}"))?;
        continuation::read_loop(&session, &game, access, &visible)
    }

    pub(crate) fn loop_access(&self, world: &World) -> OrdinaryAccess {
        OrdinaryAccess { participant: ParticipantHandle(self.lp.participant),
            seat: Seat::Player, subject: self.critter(world).map(EntityHandle) }
    }

    fn loop_input(&mut self, world: &World, input: &LoopInput,
        door: fn(&mut cosmograph::Session, &mut Game, OrdinaryAccess, &LoopInput) -> Result<String, Refusal>)
        -> Result<String, Refusal> {
        self.sync_loop(world);
        let access = self.loop_access(world);
        let mut game = self.spatial.clone();
        let out = commit(world, |session| door(session, &mut game, access, input))?;
        if matches!(&input.action, LoopAction::Answer(LoopAnswer::Watch | LoopAnswer::OtherLineage(_))) {
            self.pending = None;
            self.verified_question = None;
        }
        self.spatial = game;
        self.restore_loop(world).map_err(Refusal::Sim)?;
        Ok(out)
    }

    pub(super) fn answer_saved(&mut self, world: &World, answer: cosmograph_overlay::mesocosm::CheckpointAnswer)
        -> Result<String, Refusal> {
        self.sync_loop(world);
        let access = self.loop_access(world);
        let input = {
            let session = session(world);
            LoopInput { kind: continuation::KIND.into(), version: continuation::VERSION,
                participant: access.participant, tick: Tick(session.sim.state().tick),
                expected: continuation::cut(&session, &self.spatial),
                action: LoopAction::Answer(LoopAnswer::Checkpoint(answer)) }
        };
        let mut game = self.spatial.clone();
        let out = commit(world, |session| continuation::answer_verified(
            session, &mut game, access, &input, self.verified_question.as_ref()))?;
        self.spatial = game;
        self.verified_question = None;
        self.restore_loop(world).map_err(Refusal::Sim)?;
        Ok(out)
    }
}

impl Runtime {
    pub(super) fn publish(&mut self) {
        let _span = crate::profile::Span::new("publish.total");
        self.seen = None;
        self.published_phase = None;
        let world = self.driver.world().share();
        let queued = self.driver.queued().cloned().collect();
        let game = self.driver.product().local_game(&world,queued);
        let phase=game.continuation.as_ref().map(|c|c.phase);
        let result=world.publish_local(super::MODE,move |session| {
            let mut sealed=game.clone();
            crate::continuation::rebind(session,&mut sealed);
            sealed.validate(session)?;
            serde_json::to_vec(&sealed).map_err(|e| e.to_string())
        });
        match result {
            Ok(())=>{self.seen=world.revision().ok(); self.published_phase=phase;},
            Err(why)=>self.driver.restore_fault(Some(why)),
        }
    }


    pub fn current_loop_phase(&self) -> Option<LoopPhase> {
        (self.seen == Some(self.revision().ok()?)).then_some(self.published_phase).flatten()
    }

    pub fn loop_settings(&self) -> LoopSettings { self.driver.product().loop_settings() }

    pub fn founding_site(&self) -> Option<cosmograph::schema::Id> {
        self.product().spatial.continuation.as_ref()?.founding_site
    }

    pub fn watched_critter(&self) -> Option<cosmograph::schema::Id> {
        self.product().spatial.continuation.as_ref()?.watched_critter
    }

    pub fn set_rounds(&mut self, rounds: continuation::Rounds, condition: bool) {
        self.with_product(|product, world| {
            product.sync_loop(world);
            if let Some(saved) = &mut product.spatial.continuation {
                saved.settings.rounds = rounds;
                saved.settings.condition = condition;
            }
            if rounds == continuation::Rounds::Waiting { product.lp.ending.since = session(world).sim.state().tick; }
            product.sync_loop(world);
        });
    }

    pub fn loop_reading(&self) -> Result<LoopReading, String> {
        let _span = crate::profile::Span::new("loop_reading.total");
        self.driver.product().question_reading(self.driver.world(), self.driver.queued().cloned().collect())
    }

    pub fn submit_loop_input(&mut self, input: &LoopInput) -> Result<String, Refusal> {
        if self.driver.queued_len() > 0 && (!matches!(&input.action, LoopAction::Answer(_))
            || matches!(&input.action, LoopAction::Answer(LoopAnswer::Watch | LoopAnswer::OtherLineage(_)))) {
            return Err(Refusal::Sim("queued input precedes this loop action".into()));
        }
        self.with_product(|product, world| product.loop_input(world, input, continuation::submit_loop))
    }
}
