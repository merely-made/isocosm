use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LifeHistory {
    Ticks,
    #[default]
    WorldTime,
}

impl Session {
    pub fn advance_span(&mut self, span: crate::rules::Span) -> Result<Work> {
        let ticks = span.ticks(self.sim.genesis.rules.tick_microseconds())?;
        self.advance(ticks)
    }
}
