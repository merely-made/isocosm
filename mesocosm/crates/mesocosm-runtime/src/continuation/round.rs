use std::cell::RefCell;
use super::*;
use crate::{Refusal, runtime::foreground::MinuteWalks, succession};
use cosmograph::{Session, schema::Id, directing::interim::{BorrowedInterim, Happening},
    lineage::{boundary, revise}};

pub fn advance_loop(session: &mut Session, game: &mut Game, participant: Id)
    -> Result<String, Refusal> {
    if game.continuation.as_ref().is_some_and(|saved| !saved.queued.is_empty()) {
        return Err(Refusal::Unbuilt("saved owned queue requires its original owned driver".into()));
    }
    advance_with_flows(session, game, participant).map(|out| out.0)
}

pub(crate) fn advance_with_flows(session: &mut Session, game: &mut Game, participant: Id)
    -> Result<(String, Vec<cosmograph::flows::Flow>, Option<VerifiedQuestion>), Refusal> {
    let mut geometry = crate::spatial::GeometryCache::default();
    game.validate(session).map_err(Refusal::Sim)?;
    let mut candidate=session.clone();
    let mut next=game.clone();
    let (message,flows,_)=advance_local(&mut candidate,&mut next,participant,&mut geometry,None)?;
    rebind(&candidate,&mut next);
    next.validate(&candidate).map_err(Refusal::Sim)?;
    let verified=VerifiedQuestion::after_validation(&next);
    *session=candidate;
    *game=next;
    Ok((message,flows,verified))
}

pub(crate) fn advance_local(session: &mut Session, game: &mut Game, participant: Id,
    geometry: &mut crate::spatial::GeometryCache, first_minute: Option<(&MinuteWalks, cosmograph_host::world::Cut)>)
    -> Result<(String, Vec<cosmograph::flows::Flow>, Option<VerifiedQuestion>), Refusal> {
    let _span = crate::profile::Span::new("round.borrowed");
    let saved = game.continuation.as_ref()
        .ok_or_else(|| Refusal::Unbuilt("configure the explicit played loop before stepping".into()))?;
    if saved.participant != participant { return Err(Refusal::NotPlayed); }
    if let Some(fault) = &saved.fault { return Err(Refusal::Sim(fault.clone())); }
    if matches!(saved.phase, LoopPhase::Held | LoopPhase::LineageEnded | LoopPhase::WorldEnded) {
        return Ok(("held for an exact loop answer".into(), Vec::new(), None));
    }
    if saved.phase == LoopPhase::NewWorldRequested {
        return Ok(("new world requested; save and use the explicit founding caller".into(), Vec::new(), None));
    }
    // The caller already owns an unpublished session candidate.
    // A table may have attached an observer since the last accepted
    // turn. Match validate_session: a window suffix changes attention
    // only. A missing prefix or any domain command is still stale.
    let suffix = usize::try_from(saved.native_entries).ok()
        .and_then(|count| session.entries.get(count..));
    if saved.native_tick != session.sim.state().tick || suffix.is_none_or(|tail| {
        tail.iter().any(|entry| !matches!(&entry.command, cosmograph::Command::Window(_)))
    }) {
        return Err(Refusal::Sim("stale local loop revision".into()));
    }
    advance_span(session,game,geometry,first_minute,|_,_,_|true)
}

pub(crate) fn advance_span(session: &mut Session, game: &mut Game,
    geometry: &mut crate::spatial::GeometryCache, mut first_minute: Option<(&MinuteWalks, cosmograph_host::world::Cut)>,
    mut stop: impl FnMut(&Session, &Game, &[cosmograph::flows::Flow]) -> bool)
    -> Result<(String, Vec<cosmograph::flows::Flow>, Option<VerifiedQuestion>), Refusal> {
    let from = session.sim.state().tick;
    let mut all = Vec::new();
    let _start = loop {
        let start = session.entries.len();
        let mut flows = advance_one(session, game, geometry, first_minute.take())?;
        let saved = game.continuation.as_ref().expect("round continuation");
        let done = saved.happenings.iter().any(|h| matches!(h, Happening::Died { next: None, .. }))
            || stop(session, game, &flows);
        all.append(&mut flows);
        if done || saved.checkpoint.is_some() || saved.review.is_some()
            || saved.world_end.is_some() || !matches!(saved.phase, LoopPhase::Running | LoopPhase::Watching)
        { break start; }
        crate::runtime::frame::between_rounds(session, game, saved.participant);
    };
    let mut saved = game.continuation.take().expect("the last round");
    saved.native.clear();
    saved.native_entries=session.entries.len() as u64;
    saved.native_tick=session.sim.state().tick;
    saved.physical.clear();
    game.continuation=Some(saved);
    // A question is a durable boundary. Ordinary ticks have no serialized
    // witness until export; imported games always go through validation.
    let verified=if game.continuation.as_ref().is_some_and(|s|s.checkpoint.is_some() || s.world_end.is_some()) {
        rebind(session,game);
        game.validate(session).map_err(Refusal::Sim)?;
        VerifiedQuestion::after_validation(game)
    } else {None};
    Ok((format!("advanced {} loop ticks", session.sim.state().tick - from), all, verified))
}

fn advance_one(session: &mut Session, game: &mut Game, geometry: &mut crate::spatial::GeometryCache,
    mut first_minute: Option<(&MinuteWalks, cosmograph_host::world::Cut)>)
    -> Result<Vec<cosmograph::flows::Flow>, Refusal> {
    let mut saved = game.continuation.take()
        .ok_or_else(|| Refusal::Unbuilt("configure the explicit played loop before stepping".into()))?;
    let participant = saved.participant;
    let start = session.entries.len();
    let played = session.sim.plays(participant);
    let before_tick = session.sim.state().tick;
    let mut physical = std::mem::take(game);
    physical.continuation = None;
    physical.version = physical.current_version();
    let driver = RefCell::new(physical);
    let settings = saved.settings;
    let mut world_end = saved.world_end.clone();
    saved.ending.wait = settings.rounds == Rounds::Waiting;
    let played_lineage = session.sim.plays(participant)
        .and_then(|id| session.sim.state().population.get(id)).map(|e| e.lineage.clone());
    if let (true, LoopPhase::Running, Some(lineage), None) =
        (settings.condition, saved.phase, &played_lineage, saved.ending.par) {
        let span = session.sim.genesis().rules.epoch_ticks;
        saved.ending.par = Some(scoring::par(session, &driver.borrow(), lineage, span).map_err(Refusal::Sim)?);
    }
    let ending_before = saved.ending;
    let mut ending = saved.ending;
    let mut advance = |session: &mut Session| {
        let handbacks = crate::profile::measure("round.foreground_step", || {
            match first_minute.take() {
                Some((minute, cut)) if minute.matches(session, participant, cut) => minute.handbacks(&session.sim),
                _ => cosmograph_host::drive::world_foreground_minute(&session.sim, participant),
            }
        })?;
        let flows = driver.borrow_mut().advance_isolated(session, geometry, &handbacks)?.flows;
        crate::profile::measure("round.hunks", || cosmograph_host::drive::hunk_minute(session))?;
        Ok(flows)
    };
    let mut score = |session: &Session, lineage: &str, choice: &boundary::Candidate, ticks|
        scoring::score(session, &driver.borrow(), lineage, choice, ticks);
    let holds = session.sim.holds(participant);
    let bodiless = saved.phase == LoopPhase::Watching
        || (saved.phase == LoopPhase::Running && super::holding::bodiless(session, participant));
    let held_before = (!holds.is_empty()).then(|| session.sim.clone());
    let (happenings, flows) = if bodiless {
        let before = session.sim.state().tick;
        let epoch = session.sim.genesis().rules.epoch_ticks;
        if epoch == 0 { return Err(Refusal::Sim("watch epoch length is zero".into())); }
        let mut flows = Vec::new();
        for _ in 0..settings.pace.round {
            flows.extend(advance(session).map_err(Refusal::Sim)?);
        }
        let now = session.sim.state().tick;
        let mut out = Vec::new();
        if world_end.is_none() && session.sim.global_collapse().map_err(Refusal::Sim)?
            .is_some_and(|reading| reading.collapsed) {
            let entry = session.entries.last().ok_or_else(|| Refusal::Sim("world end lacks its accepted clock entry".into()))?;
            world_end = Some(WorldEndSource { entry: entry.id.clone(), tick: now });
            out.push(Happening::WorldEnded { tick: now });
        }
        let due = ending.due(before, now, epoch, 0);
        if ending.span_passed(before, now, epoch) { out.push(Happening::SpanPassed { tick: now }); }
        if !ending.wait && now / epoch > before / epoch && ending.extend && !due { ending.extend = false; }
        if due {
            ending.begin(now);
            let turns = boundary::adapt_using(session, None, &revise::revisions,
                settings.pace.scoring, &mut score).map_err(Refusal::Sim)?;
            out.push(Happening::Boundary { tick: now, turns });
        }
        if let Some(was) = &held_before {
            out.extend(super::holding::happenings(was, &session.sim, &holds));
        }
        (out, flows)
    } else {
        let (out, flows, spent) = crate::profile::measure("round.native_work", || {
            let mut interim = BorrowedInterim::new(session, participant, settings.mode,
                settings.pace, settings.on_collapse).map_err(Refusal::Sim)?;
            interim.ending = ending;
            let (out, flows) = interim.round(&revise::revisions, &mut advance, &mut score)
                .map_err(Refusal::Sim)?;
            Ok::<_, Refusal>((out, flows, interim.ending))
        })?;
        ending = spent;
        (out, flows)
    };
    let mut next = driver.into_inner();
    next.refresh_with(session, geometry).map_err(Refusal::Sim)?;
    saved.windows.absorb(&session.sim, &happenings, &flows);
    if bodiless && world_end.is_some() { saved.phase = LoopPhase::Watching; }
    if !bodiless {
        let world_ended = happenings.iter().any(|h| matches!(h, Happening::WorldEnded { .. }));
        if world_ended && world_end.is_none() {
            let entry = session.entries.last().ok_or_else(|| Refusal::Sim("world end lacks its accepted clock entry".into()))?;
            world_end = Some(WorldEndSource { entry: entry.id.clone(), tick: session.sim.state().tick });
        }
        let quiet = settings.rounds == Rounds::Continuous && !ending_before.call && !ending_before.forfeit
            && !happenings.iter().any(|h| matches!(h, Happening::ConditionMet { .. }));
        let opens: Vec<_> = happenings.iter().filter(|h|
            !(quiet && matches!(h, Happening::Boundary { .. }))).cloned().collect();
        saved.checkpoint = if world_ended { None } else {
            succession::opened_for(session, participant, &opens)
        };
        saved.ended_lineage = happenings.iter().find_map(|h| match h {
            Happening::LineageEnded { lineage } if !session.sim.is_surface(lineage) => Some(lineage.clone()),
            _ => None,
        });
        saved.phase = if world_ended { LoopPhase::WorldEnded } else if saved.ended_lineage.is_some() {
            LoopPhase::LineageEnded
        } else if saved.checkpoint.is_some() { LoopPhase::Held } else { LoopPhase::Running };
        if !world_ended && saved.managed.is_some() && saved.ended_lineage.is_none()
            && let Some(id) = happenings.iter().find_map(|h| match h {
                Happening::Died { critter, next: None } => Some(*critter),
                _ => None,
            })
        {
            session.command(cosmograph::Command::Leave { participant, critter: id }).map_err(Refusal::Sim)?;
            crate::runtime::frame::deploy(session, participant, []).map_err(Refusal::Sim)?;
            saved.checkpoint = None;
            saved.phase = LoopPhase::Watching;
            saved.watched_critter = Some(id);
        }
        saved.review = if saved.checkpoint.as_ref().is_some_and(|c|
            matches!(&c.occasion, succession::Occasion::Epoch(_))) {
            let epoch = session.sim.genesis().rules.epoch_ticks;
            let draft = scoring::draft(settings.mode, ending_before, before_tick, epoch);
            Some(scoring::review(session, &next, participant,
                settings.pace.scoring, draft).map_err(Refusal::Sim)?)
        } else { None };
        saved.proposed = super::restore::proposals(&saved, session).map_err(Refusal::Sim)?;
    }
    saved.happenings = happenings;
    if !ending.wait { ending.since = 0; }
    saved.ending = ending;
    saved.world_end = world_end;
    saved.round = Some(RoundSource {
        first_entry: session.entries.get(start).ok_or_else(||
            Refusal::Sim("loop clock produced no native entry".into()))?.id.clone(),
        from: before_tick, native: String::new(),
        played, ending: ending_before,
    });
    next.continuation = Some(saved);
    next.version = next.current_version();
    *game = next;
    Ok(flows)
}
