use super::{Command, Cut, SectionEdit, Session, World};
use cosmograph::schema::Tick;
use std::{collections::BTreeMap, ops::Deref};

type Sections = BTreeMap<String, Vec<u8>>;

pub struct Recorded<'a>(&'a mut Session);

impl Deref for Recorded<'_> {
    type Target = Session;
    fn deref(&self) -> &Session { self.0 }
}

impl<'a> Recorded<'a> {
    pub fn new(session: &'a mut Session) -> Self { Self(session) }

    pub fn command(&mut self, command: Command) -> Result<String, String> {
        self.0.command(command)
    }

    pub fn advance_hunks(&mut self, ticks: Tick) -> Result<(), String> {
        advance(self.0, ticks)
    }

    pub fn settle_hunks(&mut self) -> Result<(), String> {
        if self.sim.moving_sites()?.is_empty() { return Ok(()); }
        let mut candidate = self.0.clone();
        crate::drive::hunk_act(&mut candidate)?;
        *self.0 = candidate;
        Ok(())
    }
}

impl World {
    pub fn recorded_sections<T>(
        &self, before: Cut,
        admit: impl FnOnce(&mut Recorded<'_>, &Sections) -> Result<(T, Sections), String>,
    ) -> Result<T, String> {
        self.apply_sections(SectionEdit::Recorded(before), |session, sections| {
            admit(&mut Recorded::new(session), sections)
        })
    }
}

fn advance(session: &mut Session, ticks: Tick) -> Result<(), String> {
    if session.sim.daily_running() != Some(true) {
        return crate::drive::hunk_span(session, ticks).map(|_| ());
    }
    let mut candidate = session.clone();
    let end = candidate.sim.state().tick.checked_add(ticks).ok_or("clock overflow")?;
    let mut span = session.sim.genesis().rules.daily.as_ref().map_or(ticks, |daily| daily.day.max(1));
    while candidate.sim.state().tick < end {
        let mut next = candidate.clone();
        let step = span.min(end - candidate.sim.state().tick);
        match crate::drive::hunk_span(&mut next, step) {
            Ok(_) => candidate = next,
            Err(why) if step > 1 && why.contains("operation budget") => span = step.div_ceil(2),
            Err(why) => return Err(why),
        }
    }
    *session = candidate;
    Ok(())
}
