use crate::{
    Result, Simulation, anatomy, draw,
    ecology::{LIGHT, world_time::WATER},
    light::{self, LATITUDE},
    rules::{
        Amount, Binding, Climate, Effect, Expr, Query, Reading, Rules, year_ticks,
    },
    schema::{Entity, Id, Key, Lineage, Site, Tick},
};
use std::collections::BTreeMap;

const POLE: i128 = 9_000;
const PEAK: i128 = 1_000;

pub fn temperature(
    rules: &Rules,
    seed: u64,
    site_id: Id,
    site: &Site,
    tick: Tick,
) -> Option<i64> {
    shifted(rules, seed, site_id, site, tick, 0)
}

pub fn shifted(
    rules: &Rules,
    seed: u64,
    site_id: Id,
    site: &Site,
    tick: Tick,
    turn: i64,
) -> Option<i64> {
    let c = rules.climate.as_ref()?;
    let latitude = site
        .conditions
        .get(LATITUDE)
        .copied()
        .unwrap_or(0)
        .clamp(-9_000, 9_000);
    let latitude = i128::from(latitude);
    let cold = i128::from(c.poleward) * latitude.abs() / POLE;
    let aloft = i128::from(c.lapse) * i128::from(height(rules, site)) / i128::from(c.rise.max(1));
    let swing = i128::from(c.season) * latitude * wave(rules, tick) / (POLE * PEAK);
    let spell = tick / c.spell.max(1);
    let span = u64::try_from(2 * c.weather.max(0) + 1).unwrap_or(1);
    let weather = i128::from(draw(seed, "climate:weather", &[site_id, spell]) % span)
        - i128::from(c.weather.max(0));
    let degrees = i128::from(c.base) - cold - aloft + swing + weather + i128::from(turn);
    Some(i64::try_from(degrees).unwrap_or(if degrees < 0 { i64::MIN } else { i64::MAX }))
}

fn height(rules: &Rules, site: &Site) -> i64 {
    let Some(skeleton) = &rules.skeleton else { return 0 };
    let read = |key: &Key| site.conditions.get(key).copied().unwrap_or(0);
    read(&skeleton.elevation).saturating_sub(read(&skeleton.water))
}

pub(crate) fn wave(rules: &Rules, tick: Tick) -> i128 {
    if rules.sun.as_ref().is_some_and(|s| s.tidal_lock) {
        return 0;
    }
    let year = u128::from(year_ticks(rules.tick_microseconds()));
    let at = i128::try_from(u128::from(tick) % year * 4 * PEAK as u128 / year).unwrap_or(0);
    if at < PEAK {
        at
    } else if at < 3 * PEAK {
        2 * PEAK - at
    } else {
        at - 4 * PEAK
    }
}

pub(crate) fn year_phase(rules: &Rules, tick: Tick) -> u16 {
    if rules.sun.as_ref().is_some_and(|s| s.tidal_lock) {
        return 0;
    }
    let year = u128::from(year_ticks(rules.tick_microseconds()).max(1));
    u16::try_from(u128::from(tick) % year * u128::from(crate::rules::YEAR) / year).unwrap_or(0)
}

fn doublings(mass: u128, reference: u64) -> i64 {
    let (mass, reference) = (mass.max(1), u128::from(reference.max(1)));
    if mass >= reference {
        return i64::from((mass / reference).ilog2());
    }
    let (mut held, mut halvings) = (mass, 0);
    while held < reference {
        held *= 2;
        halvings += 1;
    }
    -halvings
}

pub fn band(climate: &Climate, mass: u128, offset: i64) -> [i64; 2] {
    let fall = climate.doubling.saturating_mul(doublings(mass, climate.reference));
    let centre = climate.centre.saturating_sub(fall).saturating_add(offset);
    [centre.saturating_sub(climate.width), centre.saturating_add(climate.width)]
}

pub fn strain(band: [i64; 2], degrees: i64) -> u64 {
    let beyond = if degrees < band[0] {
        i128::from(band[0]) - i128::from(degrees)
    } else if degrees > band[1] {
        i128::from(degrees) - i128::from(band[1])
    } else {
        0
    };
    u64::try_from(beyond).unwrap_or(u64::MAX)
}

pub fn comfort(
    rules: &Rules,
    e: &Entity,
    lineages: &BTreeMap<Key, Lineage>,
) -> Option<[i64; 2]> {
    let c = rules.climate.as_ref()?;
    let b = rules.body();
    let mass: u128 = e
        .living()
        .map(|(id, _)| u128::from(anatomy::ceiling(e.extent(id), b)))
        .sum();
    let mass = if e.body.is_none() || mass == 0 { u128::from(c.reference) } else { mass };
    let offset = lineages
        .get(&e.lineage)
        .and_then(|l| l.development.as_ref())
        .map_or(0, |d| i64::from(d.comfort));
    Some(band(c, mass, offset))
}

const FIX: &str = "function:fix";

pub(crate) fn tally<'a>(cells: impl IntoIterator<Item = (&'a Key, &'a u32)>) -> [u64; 3] {
    let mut sums = [0; 3];
    for (function, n) in cells {
        let n = u64::from(*n);
        sums[0] += n * u64::from(*function == anatomy::STORE);
        sums[1] += n * u64::from(function == FIX);
        sums[2] += n;
    }
    sums
}

pub fn thirst(climate: &Climate, store: u64, cells: u64) -> i64 {
    let held = if cells == 0 {
        0
    } else {
        i128::from(climate.buffer) * i128::from(store.min(cells)) / i128::from(cells)
    };
    i64::try_from((i128::from(climate.thirst) - held).max(0)).unwrap_or(0)
}

pub fn light(climate: &Climate, fix: u64, cells: u64) -> i64 {
    if cells == 0 {
        return 0;
    }
    let need = i128::from(climate.shade) * i128::from(fix.min(cells)) / i128::from(cells);
    i64::try_from(need).unwrap_or(i64::MAX)
}

pub fn needs(
    rules: &Rules,
    e: &Entity,
    _lineages: &BTreeMap<Key, Lineage>,
) -> Option<[i64; 2]> {
    let c = rules.climate.as_ref()?;
    let [store, fix, cells] = tally(e.parts.values().flat_map(|p| p.cells.iter()));
    let cells = if e.body.is_none() { 0 } else { cells };
    let [store, fix] = if cells == 0 { [0, 0] } else { [store, fix] };
    Some([thirst(c, store, cells), light(c, fix, cells)])
}

fn lit(rules: &Rules, site: &Site, tick: Tick) -> i64 {
    i64::try_from(light::sunlight_credit(rules, tick, Some(site), LIGHT)).unwrap_or(i64::MAX)
}

pub(crate) fn owed(
    rules: &Rules,
    seed: u64,
    lineages: &BTreeMap<Key, Lineage>,
    e: &Entity,
    at: (Id, &Site),
    tick: Tick,
) -> u64 {
    owed_shifted(rules, seed, lineages, e, at, tick, 0)
}

pub(crate) fn owed_shifted(
    rules: &Rules,
    seed: u64,
    lineages: &BTreeMap<Key, Lineage>,
    e: &Entity,
    (place, site): (Id, &Site),
    tick: Tick,
    turn: i64,
) -> u64 {
    let Some(c) = rules.climate.as_ref() else { return 0 };
    let Some([want, shade]) = needs(rules, e, lineages) else { return 0 };
    let heat = match (comfort(rules, e, lineages), shifted(rules, seed, place, site, tick, turn)) {
        (Some(band), Some(degrees)) => strain(band, degrees),
        _ => 0,
    };
    let water = site.conditions.get(WATER).copied().unwrap_or(100);
    let dry = u64::try_from(want.saturating_sub(water)).unwrap_or(0);
    let dark = if shade > 0 { u64::try_from(shade - lit(rules, site, tick)).unwrap_or(0) } else { 0 };
    let t = u128::from(tick);
    let due = |points: u64, [n, d]: [u32; 2]| {
        let rate = u128::from(points) * u128::from(n);
        let by = |t: u128| t * rate / u128::from(d.max(1));
        by(t + 1) - by(t)
    };
    let total = due(heat, c.strain) + due(dry, c.drought) + due(dark, c.dim);
    u64::try_from(total).unwrap_or(u64::MAX)
}

pub(crate) fn upkeep_of(id: &str) -> Option<&str> {
    id.strip_prefix("body:upkeep-").or_else(|| id.strip_prefix("ecology:upkeep-"))
}

pub(crate) fn upkeeps(rules: &Rules) -> BTreeMap<String, (&str, usize)> {
    let mut lines = BTreeMap::<String, (&str, usize)>::new();
    for (id, p) in &rules.processes {
        let Some(i) = upkeep_of(id) else { continue };
        let paid = p.effects.iter().find_map(paying);
        let rank = usize::from(id.starts_with("body:"));
        if paid.is_some() && lines.get(i).is_none_or(|(_, held)| *held < rank) {
            lines.insert(i.into(), (id.as_str(), rank));
        }
    }
    lines
}

pub fn processes(rules: &mut Rules) -> Result<()> {
    if rules.climate.is_none() {
        return Ok(());
    }
    let lines = upkeeps(rules);
    let mut made = Vec::new();
    for (i, (id, _)) in lines {
        let beside = &rules.processes[id];
        let Some((from, into)) = beside.effects.iter().find_map(paying) else { continue };
        let own = format!("climate:strain-{i}");
        if rules.processes.contains_key(&own) {
            continue;
        }
        let owed = Expr::Read(Reading::Strain { who: Binding::Actor });
        let spend = Effect::Spend {
            from,
            to: Binding::Place,
            amount: Amount::Computed(owed),
            into: Some(into),
        };
        let mut strain = crate::generate::process(&own, crate::rules::Causation::Transition, vec![spend]);
        strain.requires = beside
            .requires
            .iter()
            .filter(|q| matches!(q, Query::Trait { .. }))
            .cloned()
            .collect();
        strain.period = Some(1);
        strain.priority = beside.priority;
        made.push(strain);
    }
    if rules.processes.len() + made.len() > rules.limits.processes {
        return Err("a climate's strain per lineage exceeds the world's process limit".into());
    }
    rules.processes.extend(made.into_iter().map(|p| (p.id.clone(), p)));
    Ok(())
}

pub(crate) fn paying(effect: &Effect) -> Option<(Vec<Key>, Key)> {
    match effect {
        Effect::Spend { from, into: Some(into), .. } => Some((from.clone(), into.clone())),
        Effect::Transform { take, give, .. } if !take.is_empty() => {
            Some((take.keys().cloned().collect(), give.keys().next()?.clone()))
        },
        _ => None,
    }
}

impl Simulation {
    pub fn temperature(&self, site: Id) -> Option<i64> {
        let found = self.state.sites.get(&site)?;
        shifted(&self.genesis.rules, self.genesis.seed, site, found, self.state.tick, self.state.turn)
    }
}
