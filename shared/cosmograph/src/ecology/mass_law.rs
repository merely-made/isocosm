use super::Rates;
use crate::{Founding, Result, rules::*, schema::{Key, Lineage, Tick}, simulation::Genesis};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const BOUNDS: [u32; 2] = [25, 400];

const MOST_MG: u128 = 1_000_000_000;

const SCALE: u128 = 10_000_000_000_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MassLaw {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<u64>,
    pub bounds: [u32; 2],
}

impl Default for MassLaw {
    fn default() -> Self {
        Self { reference: None, bounds: BOUNDS }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Factors {
    pub upkeep: u32,
    pub time: u32,
}

pub fn tq(mass: u64) -> u128 {
    let m = u128::from(mass).clamp(1, MOST_MG) * SCALE;
    (m * m.isqrt()).isqrt()
}

pub fn q(mass: u64) -> u128 {
    (u128::from(mass).clamp(1, MOST_MG) * SCALE).isqrt().isqrt()
}

pub fn factors(mass: u64, reference: u64, bounds: [u32; 2]) -> Factors {
    let held = |n: u128, d: u128| {
        u32::try_from((n * 100 + d / 2) / d).unwrap_or(u32::MAX).clamp(bounds[0], bounds[1])
    };
    Factors {
        upkeep: held(tq(mass), tq(reference)),
        time: held(q(mass), q(reference)),
    }
}

fn scaled(n: u64, factor: u32) -> u64 {
    let n = (u128::from(n) * u128::from(factor) + 50) / 100;
    u64::try_from(n).unwrap_or(u64::MAX).max(1)
}

fn shifted(period: Tick, factor: u32) -> (Tick, u64) {
    let want = u128::from(period) * 100;
    let mut best = (u128::MAX, period, 1);
    for mult in 1..=8u128 {
        let p = (mult * want + u128::from(factor) / 2) / u128::from(factor);
        if p == 0 {
            continue;
        }
        let err = (p * u128::from(factor)).abs_diff(mult * want) * 1_000_000 / (mult * want);
        if err < best.0 {
            best = (err, u64::try_from(p).unwrap_or(u64::MAX), mult as u64);
        }
        if err <= 10_000 {
            break;
        }
    }
    (best.1, best.2)
}

pub fn adult_mass(rules: &Rules, lineages: &BTreeMap<Key, Lineage>, key: &str) -> Result<Option<u64>> {
    let Some(d) = lineages.get(key).and_then(|l| l.development.as_ref()) else {
        return Ok(None);
    };
    let sheet = crate::lineage::sheet::of(rules, lineages, key, d)?;
    Ok(Some(u64::try_from(sheet.mass).unwrap_or(u64::MAX).max(1)))
}

pub fn masses(rules: &Rules, lineages: &BTreeMap<Key, Lineage>) -> Result<BTreeMap<u32, u64>> {
    let mut out = BTreeMap::new();
    for key in lineages.keys() {
        let Some(i) = key.strip_prefix("lineage:").and_then(|n| n.parse::<u32>().ok()) else {
            continue;
        };
        if !rules.processes.contains_key(&format!("ecology:upkeep-{i}")) {
            continue;
        }
        if let Some(mass) = adult_mass(rules, lineages, key)? {
            out.insert(i, mass);
        }
    }
    Ok(out)
}

pub fn median(masses: &BTreeMap<u32, u64>) -> Option<u64> {
    let mut all: Vec<u64> = masses.values().copied().collect();
    all.sort_unstable();
    let n = all.len();
    let mid = n.checked_sub(1)? / 2;
    let high = all[n / 2];
    Some(((u128::from(all[mid]) + u128::from(high)) / 2) as u64)
}

pub(crate) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    let Some(law) = &founding.mass_law else {
        return Ok(());
    };
    if !founding.ecology || founding.bodies.is_none() {
        return Err("the mass law is built for a bodied ecology".into());
    }
    if founding.ecology_rates == Rates::WorldTime {
        return Err("the mass law layers on the stock and A1 rates, not world time".into());
    }
    if law.bounds[0] == 0 || law.bounds[0] > 100 || law.bounds[1] < 100 {
        return Err("the mass law's bounds must hold the reference factor of 100".into());
    }
    let masses = masses(&g.rules, &g.lineages)?;
    let reference = match law.reference {
        Some(r) if r > 0 => r,
        Some(_) => return Err("the mass law's reference mass is nought".into()),
        None => median(&masses).ok_or("the mass law has no bodied lineage to set a reference")?,
    };
    if let Some(f) = g.founding.as_mut() {
        f.mass_law = Some(MassLaw { reference: Some(reference), bounds: law.bounds });
    }
    for (i, mass) in masses {
        let f = factors(mass, reference, law.bounds);
        scale(&mut g.rules, i, f);
    }
    Ok(())
}

fn scale(rules: &mut Rules, i: u32, f: Factors) {
    let id = |kind: &str| format!("ecology:{kind}-{i}");
    if f.upkeep != 100 {
        if let Some(p) = rules.processes.get_mut(&id("upkeep")) {
            let (period, mult) = shifted(p.period.unwrap_or(1), f.upkeep);
            p.period = Some(period);
            multiply(p, mult);
        }
        if let Some(p) = rules.processes.get_mut(&id("produce")) {
            let (period, mult) = shifted(p.period.unwrap_or(1), f.upkeep);
            p.period = Some(period);
            multiply(p, mult);
        }
        if let Some(p) = rules.processes.get_mut(&id("feed")) {
            for e in &mut p.effects {
                if let Effect::Eat { amount: Amount::Fixed(n), .. } = e {
                    *n = scaled(*n, f.upkeep);
                }
            }
        }
    }
    if f.time != 100 {
        for kind in ["birth", "hazard", "age"] {
            let Some(p) = rules.processes.get_mut(&id(kind)) else { continue };
            for q in &mut p.requires {
                if let Query::Age { at_least } = q {
                    *at_least = scaled(*at_least, f.time);
                }
            }
            if kind == "birth" {
                p.period = p.period.map(|t| scaled(t, f.time));
            }
            if let Some(r) = &mut p.risk {
                r.per_million = u32::try_from(
                    (u64::from(r.per_million) * 100 + u64::from(f.time) / 2) / u64::from(f.time),
                )
                .unwrap_or(u32::MAX)
                .max(1);
            }
        }
    }
}

fn multiply(p: &mut Process, n: u64) {
    if n == 1 {
        return;
    }
    for e in &mut p.effects {
        match e {
            Effect::Transform { take, give, .. } => {
                take.values_mut().chain(give.values_mut()).for_each(|v| *v *= n);
            },
            Effect::Transfer { amount: Amount::Fixed(a), .. } => *a *= n,
            _ => {},
        }
    }
    for q in &mut p.requires {
        if let Query::Sensed { at_least, .. } = q {
            *at_least *= n;
        }
    }
}
