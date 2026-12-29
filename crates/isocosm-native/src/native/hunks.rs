use cosmograph::{Session, schema::Tick};
use cosmograph_host::world::Recorded;

pub fn settle(session: &mut Session) -> Result<(), String> {
    Recorded::new(session).settle_hunks()
}

pub fn advance(session: &mut Session, ticks: Tick) -> Result<(), String> {
    Recorded::new(session).advance_hunks(ticks)
}
