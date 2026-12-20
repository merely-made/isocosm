use super::{Rates, Role};
use crate::{Founding, Result, rules::*, schema::Key, simulation::Genesis};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub full: u64,
    pub ceiling: [u64; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stocked: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decomposer_ceiling: Option<[u64; 2]>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub spare_decomposers: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

impl Default for Limits {
    fn default() -> Self {
        Self { full: FULL, ceiling: CEILING, stocked: None, decomposer_ceiling: Some(DECOMPOSER_CEILING), spare_decomposers: false }
    }
}

pub const FULL: u64 = 12;
pub const CEILING: [u64; 2] = [3, 1];
pub const DECOMPOSER_CEILING: [u64; 2] = [10, 1];

impl Limits {
    pub fn most(&self, share: u64) -> u64 {
        Self::ratio(self.ceiling, share)
    }

    pub fn decomposer_most(&self, share: u64) -> u64 {
        Self::ratio(self.decomposer_ceiling.unwrap_or(self.ceiling), share)
    }

    fn ratio([n, d]: [u64; 2], share: u64) -> u64 {
        (u128::from(share) * u128::from(n)).div_ceil(u128::from(d.max(1))).try_into().unwrap_or(u64::MAX)
    }
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(limits) = &founding.limits else { return Ok(()) };
    if !founding.ecology || founding.bodies.is_none() {
        return Err("the limits are built for a bodied ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime && limits.stocked.is_some() {
        return Err("the limits' stocking gate does not cover world-time feeding".into());
    }
    if limits.full == 0 {
        return Err("the limits' fullness is nought".into());
    }
    if [Some(limits.ceiling), limits.decomposer_ceiling].into_iter().flatten().any(|c| c[0] == 0 || c[1] == 0) {
        return Err("the limits' ceiling must be a ratio of two numbers above nought".into());
    }
    if limits.stocked == Some(0) {
        return Err("the limits' stocking is nought feeding periods".into());
    }
    let sites = (g.sites.len() as u64).max(1);
    let limited = |role: Role| role.consumer() || (role == Role::Decomposer && !limits.spare_decomposers);
    for i in (0..founding.lineages).filter(|&i| limited(founding.role(i))) {
        let decomposer = founding.role(i) == Role::Decomposer;
        let lineage: Key = format!("lineage:{i}");
        let founders = || g.population.groups.values().filter(|c| c.entity.alive && c.entity.lineage == lineage);
        let founded: u64 = founders().map(|c| c.count).sum();
        let stood = founders().map(|c| c.entity.place).collect::<BTreeSet<_>>().len() as u64;
        let across = if founding.composed() { stood.clamp(1, sites) } else { sites };
        let share = founded.div_ceil(across).max(1);
        let most = if decomposer { limits.decomposer_most(share) } else { limits.most(share) };
        let stocked = match limits.stocked {
            Some(k) => {
                let feed = g.rules.processes.get(&format!("ecology:feed-{i}")).ok_or("a stocked consumer has no feed")?;
                let demand = feed.meal_demand(g.lineages.get(&lineage).and_then(|l| l.decides))?;
                Some(k.checked_mul(demand).ok_or("the limits' stocking overflows")?)
            },
            None => None,
        };
        let fullness = Query::Below { who: Binding::Actor, key: format!("matter:{i}-0"), amount: limits.full };
        if let Some(feed) = g.rules.processes.get_mut(&format!("ecology:feed-{i}")) {
            feed.requires.push(fullness.clone());
        }
        if let Some(detritus) = g.rules.processes.get_mut(&format!("ecology:detritus-{i}")) {
            detritus.requires.push(fullness);
        }
        if let Some(birth) = g.rules.processes.get_mut(&format!("ecology:birth-{i}")) {
            birth.requires.push(Query::MembersBelow { among: BTreeSet::from([lineage.clone()]), amount: most });
            if let Some(k) = stocked {
                birth.requires.push(Query::EdiblePerHead { feed: format!("ecology:feed-{i}"), at_least: k, per_members: 1 });
            }
        }
    }
    Ok(())
}
