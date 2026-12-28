use super::*;
use super::holding;
use crate::{Refusal, FlowWindows, succession::Occasion};
use cosmograph::{Session, Command, directing::{Aim, Toward, readings::{self, Mode, View}}};
use cosmograph_overlay::{OrdinaryAccess, Seat, mesocosm::{BirthAnswer, CheckpointAnswerKind}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Standing { Playing, Holding, Watching }

fn access(session: &Session, game: &Game, access: OrdinaryAccess) -> Result<Standing, Refusal> {
    if access.seat != Seat::Player { return Err(Refusal::NotPlayed); }
    if access.subject.is_some() && session.sim.played(access.participant.0).len() == 1
        && session.sim.plays(access.participant.0) == access.subject.map(|id| id.0) {
        return Ok(Standing::Playing);
    }
    if access.subject.is_none() && session.sim.plays(access.participant.0).is_none()
        && game.continuation.as_ref().is_some_and(|saved|
            saved.participant == access.participant.0
                && matches!(saved.phase, LoopPhase::Watching | LoopPhase::NewWorldRequested)
                && (saved.watched_critter.is_some() || saved.founding_site.is_some())) {
        return Ok(Standing::Watching);
    }
    if session.sim.plays(access.participant.0) == access.subject.map(|id| id.0)
        && super::holding::bodiless(session, access.participant.0) {
        return Ok(Standing::Holding);
    }
    Err(Refusal::NotPlayed)
}

fn source(session: &Session, game: &Game, access: OrdinaryAccess, input: &LoopInput)
    -> Result<Standing, Refusal> {
    let standing = self::access(session, game, access)?;
    game.validate(session).map_err(Refusal::Sim)?;
    if input.kind != KIND || input.version != VERSION || input.participant != access.participant
        || input.tick.0 != session.sim.state().tick || input.expected != cut(session, game) {
        return Err(Refusal::Sim("loop input names another native/product/question cut".into()));
    }
    Ok(standing)
}

pub fn configure_loop(session: &mut Session, game: &mut Game,
    access: OrdinaryAccess, input: &LoopInput) -> Result<String, Refusal> {
    if source(session, game, access, input)? != Standing::Playing { return Err(Refusal::NotPlayed); }
    let LoopAction::Configure(settings) = &input.action else { return Err(Refusal::Unasked); };
    if game.continuation.is_some() {
        return Err(Refusal::Sim("saved loop already configured; a hold cannot be overwritten".into()));
    }
    if settings.pace.round == 0 || settings.pace.scoring == 0 {
        return Err(Refusal::Sim("supply positive round and scoring ticks".into()));
    }
    let played = access.subject.ok_or(Refusal::NotPlayed)?;
    if !session.sim.state().population.get(played.0).is_some_and(|e| e.alive) {
        return Err(Refusal::NotPlayed);
    }
    let mut saved = Continuation { version: VERSION, participant: access.participant.0,
        settings: *settings, native: String::new(), native_entries: 0, native_tick: 0, physical: String::new(), phase: LoopPhase::Running,
        checkpoint: None, review: None, proposed: Vec::new(), happenings: Vec::new(),
        windows: FlowWindows::new(), expression: None, watched_critter: None, founding_site: None, managed: None, ended_lineage: None, world_end: None,
        queued: Vec::new(), round: None, origin: None, fault: None,
        ending: Default::default() };
    if settings.rounds == Rounds::Waiting { saved.ending.since = session.sim.state().tick; }
    saved.seal(session, game);
    game.continuation = Some(saved);
    game.version = game.current_version();
    Ok("played loop configured".into())
}

pub(crate) fn visible(session: &Session, game: &Game, access: OrdinaryAccess) -> Result<View, Refusal> {
    let Some(observer) = access.subject.map(|id| id.0) else {
        return if matches!(self::access(session, game, access), Ok(Standing::Holding | Standing::Watching)) { Ok(View::default()) }
            else { Err(Refusal::NotPlayed) };
    };
    if game.continuation.as_ref().is_some_and(|saved| saved.world_end.is_some()) {
        return Ok(View::default());
    }
    let native = readings::view(&session.sim, observer, Mode::Survival);
    if !game.has_sight_source()
        || !session.sim.state().population.get(observer).is_some_and(|e| e.alive) {
        return Ok(native);
    }
    match game.sight(&session.sim, observer, &native).map_err(Refusal::Sim)? {
        Some((site, sight)) => site.refine(&session.sim, Mode::Survival, &sight).map_err(Refusal::Sim),
        None => Err(Refusal::Sim("marked answer observer has no actual sight source".into())),
    }
}

pub fn answer_loop(session: &mut Session, game: &mut Game,
    access: OrdinaryAccess, input: &LoopInput) -> Result<String, Refusal> {
    answer_verified(session, game, access, input, None)
}

pub(crate) fn answer_verified(session: &mut Session, game: &mut Game,
    access: OrdinaryAccess, input: &LoopInput, verified: Option<&VerifiedQuestion>)
    -> Result<String, Refusal> {
    let standing = source(session, game, access, input)?;
    let LoopAction::Answer(answer) = &input.action else { return Err(Refusal::Unasked); };
    if standing == Standing::Holding && !matches!(answer, LoopAnswer::Call | LoopAnswer::Extend
        | LoopAnswer::Forfeit | LoopAnswer::Watch | LoopAnswer::NewWorld) && !holding::is_handle(answer) {
        return Err(Refusal::NotPlayed);
    }
    let view = visible(session, game, access)?;
    let offered = read_loop(session, game, access, &view).map_err(Refusal::Sim)?;
    let mut saved = game.continuation.clone().ok_or(Refusal::Unasked)?;
    if let Some(fault) = &saved.fault { return Err(Refusal::Sim(fault.clone())); }
    if !verified.is_some_and(|proof| proof.matches(game)) {
        crate::profile::measure("answer.historical_replay", ||
            super::restore::validate_round(&saved, session)).map_err(Refusal::Sim)?;
    } else {
        crate::profile::measure("answer.verified_question", || ());
    }
    if super::restore::proposals(&saved, session).map_err(Refusal::Sim)? != saved.proposed {
        return Err(Refusal::Sim("saved expression differs from its actual authored proposal".into()));
    }
    let mut candidate = session.clone();
    if holding::is_handle(answer) {
        return handle(session, game, candidate, saved, answer);
    }
    match answer {
        LoopAnswer::Checkpoint(answer) => {
            let personal_parent = matches!((&offered.personal, answer.kind),
                (Some(PersonalQuestion::Birth { parent }), CheckpointAnswerKind::Birth(BirthAnswer::KeepParent))
                    if *parent == answer.entity.0);
            let checkpoint = offered.checkpoint.as_ref().or_else(||
                personal_parent.then_some(saved.checkpoint.as_ref()).flatten()).ok_or(Refusal::Unasked)?;
            if saved.phase != LoopPhase::Held { return Err(Refusal::Unasked); }
            let mut taken = None;
            match (&checkpoint.occasion, answer.kind) {
                (Occasion::Birth(birth), CheckpointAnswerKind::Birth(kind))
                    if answer.entity.0 == birth.parent => {
                    if kind == BirthAnswer::TakeOffspring {
                        if saved.managed.is_some() {
                            let mut roster = candidate.sim.deployment(saved.participant);
                            roster.insert(birth.parent);
                            roster.insert(birth.child);
                            crate::runtime::frame::deploy(&mut candidate, saved.participant, roster).map_err(Refusal::Sim)?;
                        }
                        taken = Some(birth.child);
                    }
                },
                (Occasion::Loss(loss), CheckpointAnswerKind::Death(death))
                    if answer.entity.0 == loss.critter && checkpoint.heirs.contains(&death.next.0) =>
                    taken = Some(death.next.0),
                (Occasion::Epoch(_), CheckpointAnswerKind::EpochReview(revision))
                    if Some(answer.entity.0) == candidate.sim.plays(saved.participant) => {
                    let index = usize::try_from(revision.revision.0).map_err(|_| Refusal::Unasked)?;
                    let review = saved.review.as_ref().ok_or(Refusal::Unasked)?;
                    let offer = review.offers.get(index).ok_or(Refusal::Unasked)?;
                    if let Some(why) = &offer.why_not { return Err(Refusal::Sim(why.clone())); }
                    for command in &offer.commands { candidate.command(command.clone()).map_err(Refusal::Sim)?; }
                    if let Some(proposal) = saved.proposed.iter().find(|p| p.offer == index && p.cells.is_ok()) {
                        for command in &proposal.commands { candidate.command(command.clone()).map_err(Refusal::Sim)?; }
                    }
                },
                _ => return Err(Refusal::Unasked),
            }
            if let Some(critter) = taken {
                candidate.command(Command::Take { participant: saved.participant, critter }).map_err(Refusal::Sim)?;
            }
            saved.phase = LoopPhase::Running;
        },
        LoopAnswer::OtherLineage(critter) => {
            if !matches!(saved.phase, LoopPhase::LineageEnded | LoopPhase::Watching)
                || saved.world_end.is_some() || !offered.lineages.contains(critter) { return Err(Refusal::Unasked); }
            candidate.command(Command::Take { participant: saved.participant, critter: critter.0 }).map_err(Refusal::Sim)?;
            saved.watched_critter = None;
            saved.founding_site = None;
            saved.ended_lineage = None;
            saved.phase = LoopPhase::Running;
        },
        LoopAnswer::Watch if saved.phase == LoopPhase::Running && saved.world_end.is_none() => {
            let critter = access.subject.map(|id| id.0).filter(|id| candidate.sim.state()
                .population.get(*id).is_some_and(|e| e.alive)).ok_or(Refusal::NotPlayed)?;
            if standing != Standing::Playing { return Err(Refusal::NotPlayed); }
            candidate.command(Command::Leave { participant: saved.participant, critter }).map_err(Refusal::Sim)?;
            saved.watched_critter = Some(critter);
            saved.ending.par = None;
            saved.phase = LoopPhase::Watching;
        },
        LoopAnswer::Start { lineage, site } => {
            if !matches!(saved.phase, LoopPhase::LineageEnded | LoopPhase::Watching) || saved.world_end.is_some() {
                return Err(Refusal::Unasked);
            }
            let at = offered.starts.iter().find(|s| s.lineage == *lineage && s.site == *site).ok_or(Refusal::Unasked)?;
            if let Some(managed) = &saved.managed {
                let placed = readings::starts::placed_at(&candidate.sim, managed, *site).map_err(Refusal::Sim)?;
                let id = placed.first().copied().ok_or_else(|| Refusal::Sim(format!(
                    "Nobody has a stand at site {site}. Choose another home.")))?;
                candidate.command(Command::Take { participant: saved.participant, critter: id }).map_err(Refusal::Sim)?;
                crate::runtime::frame::deploy(&mut candidate, saved.participant, [id]).map_err(Refusal::Sim)?;
                saved.watched_critter = None;
                saved.founding_site = None;
            } else {
                candidate.command(Command::Take { participant: saved.participant, critter: at.critter.0 }).map_err(Refusal::Sim)?;
            }
            if at.journey {
                candidate.command(Command::Nudge { participant: saved.participant, critter: at.critter.0,
                    aim: Aim::Attend, toward: Toward::Site(*site), act: None }).map_err(Refusal::Sim)?;
            }
            saved.ended_lineage = None;
            saved.phase = LoopPhase::Running;
        },
        LoopAnswer::Watch if matches!(saved.phase, LoopPhase::LineageEnded | LoopPhase::NewWorldRequested | LoopPhase::WorldEnded) => saved.phase = LoopPhase::Watching,
        LoopAnswer::NewWorld if matches!(saved.phase, LoopPhase::LineageEnded | LoopPhase::Watching | LoopPhase::WorldEnded) =>
            saved.phase = LoopPhase::NewWorldRequested,
        LoopAnswer::Call => {
            let rounds = saved.settings.rounds;
            let epoch = candidate.sim.genesis().rules.epoch_ticks;
            let passed = candidate.sim.state().tick.checked_sub(saved.ending.since).is_some_and(|ran| ran >= epoch);
            if !matches!(saved.phase, LoopPhase::Running | LoopPhase::Watching) || rounds == Rounds::Capped
                || (rounds == Rounds::Waiting && !passed) || saved.ending.call { return Err(Refusal::Unasked); }
            saved.ending.call = true;
        },
        LoopAnswer::Extend => {
            if saved.phase != LoopPhase::Running || saved.settings.rounds != Rounds::Capped
                || saved.ending.extend { return Err(Refusal::Unasked); }
            saved.ending.extend = true;
        },
        LoopAnswer::Forfeit => {
            if !matches!(saved.phase, LoopPhase::LineageEnded | LoopPhase::Watching)
                || saved.watched_critter.is_some() || saved.world_end.is_some()
                || saved.ending.forfeit { return Err(Refusal::Unasked); }
            saved.ending.forfeit = true;
            saved.phase = LoopPhase::Watching;
        },
        _ => return Err(Refusal::Unasked),
    }
    saved.checkpoint = None; saved.review = None; saved.proposed.clear();
    let mut next = physical(game);
    if saved.managed.is_some() && matches!(answer, LoopAnswer::Start { .. }) {
        let focus = candidate.sim.plays(saved.participant).ok_or(Refusal::NotPlayed)?;
        let mut placed = Game::default();
        placed.found_generated(&mut candidate).map_err(Refusal::Sim)?;
        if !placed.members.contains_key(&focus) {
            return Err(Refusal::Sim(format!("Member {focus} could not take its stand. Choose another home.")));
        }
        next = placed;
    } else {
        next.refresh(&mut candidate).map_err(Refusal::Sim)?;
    }
    saved.seal(&candidate, &next);
    next.continuation = Some(saved); next.version = next.current_version();
    next.validate(&candidate).map_err(Refusal::Sim)?;
    *session = candidate; *game = next;
    Ok(match answer {
        LoopAnswer::Watch => "Watching this world",
        LoopAnswer::OtherLineage(_) if standing == Standing::Watching => "Directing the selected critter",
        _ => "answered exact saved loop question",
    }.into())
}

fn handle(session: &mut Session, game: &mut Game, mut candidate: Session, saved: Continuation,
    answer: &LoopAnswer) -> Result<String, Refusal> {
    if saved.phase == LoopPhase::Held || saved.phase == LoopPhase::NewWorldRequested
        || (saved.world_end.is_some() && !matches!(answer, LoopAnswer::Unhold { .. })) {
        return Err(Refusal::Unasked);
    }
    holding::apply(&mut candidate, saved.participant, answer)?;
    let mut saved = saved;
    let mut next = physical(game);
    next.refresh(&mut candidate).map_err(Refusal::Sim)?;
    saved.seal(&candidate, &next);
    next.continuation = Some(saved); next.version = next.current_version();
    next.validate(&candidate).map_err(Refusal::Sim)?;
    *session = candidate; *game = next;
    Ok("answered the held lineage".into())
}

pub fn submit_loop(session: &mut Session, game: &mut Game,
    access: OrdinaryAccess, input: &LoopInput) -> Result<String, Refusal> {
    source(session, game, access, input)?;
    match &input.action {
        LoopAction::Configure(_) => configure_loop(session, game, access, input),
        LoopAction::Step => advance_loop(session, game, access.participant.0),
        LoopAction::Answer(_) => answer_loop(session, game, access, input),
    }
}

#[cfg(test)]
mod one_body_tests {
    use super::*;
    use cosmograph::{Execution, Founding, schema::Method};
    use cosmograph_overlay::{EntityHandle, ParticipantHandle};

    #[test]
    fn a_participant_is_played_here_only_with_one_body() {
        let genesis = Founding { seed: 5, sites: 4, population: 48, cohort_size: 4, lineages: 3, ecology: true,
            played: Some(cosmograph::directing::Played { lineage: 1, region_sites: 2 }),
            ..Default::default() }.generate().unwrap();
        let mut session = Session::new(genesis, Execution::Individuals).unwrap();
        let joined = session.command(Command::Join).unwrap();
        let p: u64 = joined.strip_prefix("participant:").unwrap().parse().unwrap();
        let bodies: Vec<u64> = session.sim.state().population.groups.iter()
            .filter(|(_, g)| g.entity.method == Method::Deliberative && g.entity.alive)
            .map(|(id, _)| *id).take(2).collect();
        assert_eq!(bodies.len(), 2);
        let seat = |s: &Session| OrdinaryAccess { participant: ParticipantHandle(p), seat: Seat::Player,
            subject: s.sim.plays(p).map(EntityHandle) };
        session.command(Command::Take { participant: p, critter: bodies[0] }).unwrap();
        let game = Game::default();
        assert!(access(&session, &game, seat(&session)).is_ok());
        session.command(Command::TakeAlso { participant: p, critter: bodies[1] }).unwrap();
        assert!(matches!(access(&session, &game, seat(&session)), Err(Refusal::NotPlayed)));
        session.command(Command::Leave { participant: p, critter: bodies[1] }).unwrap();
        assert!(access(&session, &game, seat(&session)).is_ok());
        session.command(Command::Leave { participant: p, critter: bodies[0] }).unwrap();
        assert!(matches!(access(&session, &game, seat(&session)), Err(Refusal::NotPlayed)));
    }
}
