use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Work {
    pub kind: String,
    pub subject: String,
    pub quality: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    pub until: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Charter {
    pub name: String,
    pub year: i64,
    pub season: u32,
    pub epoch: u64,
    pub members: BTreeSet<TokenId>,
    pub vis: BTreeMap<String, u32>,
    pub texts: BTreeMap<String, u32>,
    pub works: BTreeMap<TokenId, Work>,
}

pub const FOUNDING_YEAR: i64 = 1220;

impl Charter {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    pub fn now(&self, tick: u64, season_ticks: u64, seasons: u64) -> (i64, usize) {
        let passed = tick.saturating_sub(self.epoch) / season_ticks.max(1) + u64::from(self.season);
        let seasons = seasons.max(1);
        let year = if self.year == 0 { FOUNDING_YEAR } else { self.year };
        (year + i64::try_from(passed / seasons).unwrap_or(0), usize::try_from(passed % seasons).unwrap_or(0))
    }

    pub(super) fn validate(&self, r: &records::Records) -> Result<(), String> {
        if self.vis.keys().any(|art| r.art(art).is_none()) {
            return Err("vis of an unknown Art".into());
        }
        if self.texts.keys().any(|spell| r.spell(spell).is_none()) {
            return Err("a laboratory text of an unknown spell".into());
        }
        Ok(())
    }
}
