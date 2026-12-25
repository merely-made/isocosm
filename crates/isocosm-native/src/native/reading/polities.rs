use super::Reading;
use cosmograph::{Session,polities::PolityReading};
use cosmograph_overlay::{OrdinaryAccess,Seat};

impl Reading<'_> {
    pub fn polities(&self) -> cosmograph::Result<Vec<PolityReading>> {
        self.state().polities.keys().map(|id| self.session.sim.polity_reading(*id)).collect()
    }
}

pub fn polity_readings(session: &Session, access: OrdinaryAccess) -> Result<Vec<PolityReading>,String> {
    super::super::movement::current_access(session,access)?;
    if access.seat != Seat::Dm { return Err("live polity member readings require the actual GM seat".into()); }
    session.sim.state().polities.keys().map(|id| session.sim.polity_reading(*id)).collect()
}
