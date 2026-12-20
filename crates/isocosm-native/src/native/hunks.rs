use cosmograph::{
    Session,
    schema::{Id, Tick},
};

fn viewers(session: &Session) -> Vec<Id> {
    session
        .sim
        .state()
        .population
        .groups
        .iter()
        .filter(|(_, group)| cosmograph::directing::is_participant(&group.entity))
        .map(|(id, _)| *id)
        .collect()
}

pub fn settle(session: &mut Session) -> Result<(), String> {
    if session.sim.moving_sites()?.is_empty() {
        return Ok(());
    }
    let mut candidate = session.clone();
    cosmograph_host::drive::hunk_act(&mut candidate, &viewers(session))?;
    *session = candidate;
    Ok(())
}

pub fn advance(session: &mut Session, ticks: Tick) -> Result<(), String> {
    cosmograph_host::drive::hunk_span(session, &viewers(session), ticks).map(|_| ())
}
