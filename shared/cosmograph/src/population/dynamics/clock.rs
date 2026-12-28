use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clock {
    Running { skipped: Tick },
    Stopped { biological: Tick },
}

impl Simulation {
    pub fn daily_running(&self) -> Option<bool> {
        self.state
            .daily_clock
            .map(|clock| matches!(clock, Clock::Running { .. }))
    }

    pub fn biological_tick(&self) -> Tick {
        match self.state.daily_clock {
            Some(Clock::Stopped { biological }) => biological,
            Some(Clock::Running { skipped }) => self.state.tick - skipped,
            None => self.state.tick,
        }
    }

    pub(crate) fn on_biological_time<T>(
        &mut self,
        apply: impl FnOnce(&mut Self, Tick) -> Result<T>,
    ) -> Result<T> {
        let Some(Clock::Running { skipped }) = self.state.daily_clock else {
            return apply(self, 0);
        };
        if skipped == 0 {
            return apply(self, 0);
        }
        self.state.tick -= skipped;
        self.calendar_offset = skipped;
        self.state.daily_clock = Some(Clock::Running { skipped: 0 });
        let answer = apply(self, skipped);
        self.state.daily_clock = Some(Clock::Running { skipped });
        self.calendar_offset = 0;
        self.state.tick += skipped;
        answer
    }

    pub(crate) fn run_daily(&mut self, on: bool) -> Result<String> {
        self.genesis
            .rules
            .daily
            .as_ref()
            .ok_or("this world has no daily populations")?;
        if let Some(why) = self.daily_refusal() {
            return Err(why);
        }
        if self.daily_running() == Some(on) || !on && self.state.daily_clock.is_none() {
            return Err("populations are already in that state".into());
        }
        let biological = self.biological_tick();
        if !on {
            self.state.daily_clock = Some(Clock::Stopped { biological });
            return Ok("populations stopped".into());
        }
        self.state.daily_clock = Some(Clock::Running {
            skipped: self.state.tick - biological,
        });
        self.follow_windows()?;
        Ok("populations running".into())
    }

    pub(crate) fn follow_windows(&mut self) -> Result<()> {
        if self.daily_running() != Some(true) {
            return Ok(());
        }
        self.on_biological_time(|sim, _| sim.update_places())
    }

    fn update_places(&mut self) -> Result<()> {
        if let Some(why) = self.daily_refusal() {
            return Err(why);
        }
        let watched = self.minute_places();
        for &site in &watched {
            self.seat_founders(site);
        }
        self.release_watched()?;
        let mut cache = std::mem::take(&mut self.daily);
        cache.unread.clear();
        let done = self.admit_places(&watched, false, &mut cache);
        self.daily = cache;
        done
    }
}
