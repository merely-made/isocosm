use super::{Ending, Interim, Mode, Pace, Start, OnCollapse, deep::{Handover, run_deep_time_using}, readings};
use crate::{Result, Session, Command, rules::DeepTimeSpan};

impl Interim {
    pub fn begin_using(mut session: Session, start: Start, mode: Mode, pace: Pace,
        advance: &mut dyn FnMut(&mut Session) -> Result<()>) -> Result<Self> {
        if pace.round == 0 || pace.scoring == 0 {
            return Err("begin requires explicitly positive round and scoring ticks".into());
        }
        if session.sim.state().population.groups.values().any(|group|
            super::super::is_participant(&group.entity)) {
            return Err("an existing controller must be resumed, not begun again".into());
        }
        let played = session.sim.genesis().founding.as_ref().and_then(|founding| founding.played)
            .ok_or("the interim plays a generated lineage (682)")?;
        let lineage = format!("lineage:{}", played.lineage);
        let span = session.sim.genesis().rules.deep_time;
        let first = run_deep_time_using(&mut session, span, advance)?;
        let mut waited = 0u32;
        while readings::habitable(&session.sim, &lineage).is_empty() {
            if waited == start.within {
                return Err(format!("{lineage} found no habitable site within {waited} epochs"));
            }
            run_deep_time_using(&mut session, DeepTimeSpan { epochs: 1 }, advance)?;
            waited += 1;
        }
        let habitable_at = session.sim.state().tick;
        let last = run_deep_time_using(&mut session, DeepTimeSpan { epochs: start.epochs }, advance)?;
        let epochs = span.epochs.checked_add(waited).and_then(|epochs| epochs.checked_add(start.epochs))
            .ok_or("begin lifecycle epoch count overflow")?;
        let handover = Handover { span: hagiograph::DeepTime { epochs },
            to_epoch: last.to_epoch, to_tick: last.to_tick, ..first };
        if session.sim.state().population.groups.values().any(|group|
            super::super::is_participant(&group.entity)) {
            return Err("begin lifecycle created an existing controller".into());
        }
        let joined = session.command(Command::Join)?;
        let participant = joined.strip_prefix("participant:").and_then(|id| id.parse().ok())
            .ok_or("a join names its participant")?;
        let mut interim = Self { session, participant, mode, pace,
            on_collapse: OnCollapse::Stay, handover, habitable_at, ending: Ending::default() };
        interim.take_first_life(&lineage, start)?;
        Ok(interim)
    }

    pub fn join_lineage(session: Session, start: Start, mode: Mode, pace: Pace) -> Result<(Self, String)> {
        let (interim, lineage) = Self::join_session(session, start, mode, pace, true)?;
        if !readings::starts::living(&interim.session.sim, &lineage) {
            return Err(format!("{lineage} has no living member at handover"));
        }
        Ok((interim, lineage))
    }

    pub fn first_placed(&self, lineage: &str) -> Result<Option<u64>> {
        let sim = &self.session.sim;
        let mut homes = readings::starts::homes(sim, lineage);
        let preferred = self.first_life(lineage);
        let preferred_site = preferred.and_then(|id| sim.state().population.get(id)?.resident_site());
        if let Some(site) = preferred_site
            && let Some(home) = homes.get_mut(&site)
        {
            if sim.settled_places().contains(&site) {
                home.placed = readings::starts::placed_at(sim, lineage, site)?;
            }
            if preferred.is_some_and(|id| home.placed.contains(&id)) {
                return Ok(preferred);
            }
        }
        for (site, mut home) in homes {
            if Some(site) != preferred_site && sim.settled_places().contains(&site) {
                home.placed = readings::starts::placed_at(sim, lineage, site)?;
            }
            if let Some(&id) = home.placed.first() {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    pub(super) fn take_first_life(&mut self, lineage: &str, start: Start) -> Result<()> {
        let Some(site) = start.pick else {
            let critter = self.first_life(lineage).ok_or("the played lineage has no living member")?;
            return self.take(critter);
        };
        let at = readings::start_at(&self.session.sim, lineage, site)?;
        self.take(at.critter)?;
        if at.journey {
            self.nudge(super::super::Aim::Attend, super::super::Toward::Site(site), None)?;
        }
        Ok(())
    }
}
