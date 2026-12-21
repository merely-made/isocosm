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
    cosmograph_host::drive::hunk_span(session, ticks).map(|_| ())
}
