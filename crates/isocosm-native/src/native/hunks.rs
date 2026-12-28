use cosmograph::{Session, schema::Tick};

pub fn settle(session: &mut Session) -> Result<(), String> {
    if session.sim.moving_sites()?.is_empty() {
        return Ok(());
    }
    let mut candidate = session.clone();
    cosmograph_host::drive::hunk_act(&mut candidate)?;
    *session = candidate;
    Ok(())
}

pub fn advance(session: &mut Session, ticks: Tick) -> Result<(), String> {
    if session.sim.daily_running() != Some(true) {
        return cosmograph_host::drive::hunk_span(session, ticks).map(|_| ());
    }
    let mut candidate = session.clone();
    let end = candidate.sim.state().tick.checked_add(ticks).ok_or("clock overflow")?;
    let mut span = session.sim.genesis().rules.daily.as_ref().map_or(ticks, |daily| daily.day.max(1));
    while candidate.sim.state().tick < end {
        let mut next = candidate.clone();
        let step = span.min(end - candidate.sim.state().tick);
        match cosmograph_host::drive::hunk_span(&mut next, step) {
            Ok(_) => candidate = next,
            Err(why) if step > 1 && why.contains("operation budget") => span = step.div_ceil(2),
            Err(why) => return Err(why),
        }
    }
    *session = candidate;
    Ok(())
}
