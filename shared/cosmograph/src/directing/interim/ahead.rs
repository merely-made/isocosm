use super::{Interim, deep, readings::{self, Raised}};
use crate::{Result, history::Command, rules::DeepTimeSpan};

impl Interim {
    pub fn ahead(&mut self, epochs: u32) -> Result<Vec<Raised>> {
        let played = self.critter();
        if played.is_none() && self.session.sim.holds(self.participant).is_empty() {
            return Err("nobody is played and nothing is held".into());
        }
        let before = self.session.sim.clone();
        let mut run = self.session.clone();
        deep::run_deep_time_adapting(&mut run, DeepTimeSpan { epochs }, self.pace.scoring)?;
        if let Some(played) = played.filter(|played| run.sim.state().population.get(*played).is_none()) {
            let heir = readings::heirs(&run.sim, played).first().copied()
                .ok_or("the played critter is gone and has no heir")?;
            run.command(Command::Take { participant: self.participant, critter: heir })?;
        }
        self.session = run;
        if epochs != 0 { self.ending.begin(self.session.sim.state().tick); }
        Ok(readings::raised(&before, &self.session.sim))
    }
}
