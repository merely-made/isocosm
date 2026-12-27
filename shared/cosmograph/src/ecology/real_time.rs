use super::{Rates, Role, world_time::role_time};
use crate::{
    Founding, Result,
    rules::{Aging, Binding, Causation, Effect, Query, minutes_ticks, year_ticks},
    simulation::Genesis,
};

const DAY: u64 = 1440;

pub(super) fn apply(founding: &Founding, g: &mut Genesis) -> Result<()> {
    if !founding.real_time {
        return Ok(());
    }
    if !founding.ecology || founding.ecology_rates != Rates::A1 {
        return Err("real time stretches an ecology laid at the A1 rates".into());
    }
    let unit = g.rules.tick_microseconds();
    let minutes = |m: u64| minutes_ticks(m, unit);
    let year = year_ticks(unit);
    let stretch = |role: Role| (minutes(role_time(role).upkeep) / Rates::A1.upkeep_period(role)).max(1);
    let ground = stretch(Role::Decomposer);
    for i in 0..founding.lineages {
        let role = founding.role(i);
        let (time, by) = (role_time(role), stretch(role));
        let cycle = format!("ability:cycle-{i}");
        let maturity = minutes(time.maturity_days * DAY);
        let (hazard, birth) = (format!("ecology:hazard-{i}"), format!("ecology:birth-{i}"));
        g.rules.processes.remove(&format!("ecology:age-{i}"));
        for p in g.rules.processes.values_mut() {
            if !p.requires.iter().any(|q| matches!(q, Query::Trait { who: Binding::Actor, key } if *key == cycle)) {
                continue;
            }
            if p.id == hazard || p.id == birth {
                p.requires.retain(|q| !matches!(q, Query::Age { .. }));
                p.requires.push(Query::Age { at_least: maturity });
            }
            if p.id == hazard {
                let risk = p.risk.as_mut().ok_or("a hazard without a risk")?;
                risk.per_million = 0;
                risk.aging = Some(Aging {
                    maturity,
                    year,
                    per_million_per_year: time.hazard_per_million,
                    doubling_years: time.doubling_years,
                });
                p.period = Some(1);
            } else if p.id == birth {
                let season = minutes(time.breed);
                let old_period = p.period.ok_or("a birth without a period")?;
                let equivalent = u128::from(old_period) * u128::from(by);
                let count = (u128::from(season) + equivalent / 2) / equivalent.max(1);
                for effect in &mut p.effects {
                    if let Effect::Birth { brood, .. } = effect {
                        *brood = u32::try_from(count.max(1)).map_err(|_| "brood exceeds count range")?;
                    }
                }
                p.period = Some(season);
            } else if p.causation != Causation::Choice && p.period.is_some_and(|n| n > 1) {
                p.period = p.period.map(|n| n.saturating_mul(by));
            }
        }
        if let Some(line) = g.lineages.get_mut(&format!("lineage:{i}")) {
            line.decides = line.decides.map(|n| n.saturating_mul(by));
        }
    }
    for p in g.rules.processes.values_mut() {
        if p.id == crate::harm::hazard::ID || p.id == "detritus:rot" || p.id.starts_with("nutrients:sort-") || p.id.starts_with("ecology:rot-") {
            p.period = p.period.map(|n| n.max(1).saturating_mul(ground));
        }
    }
    if let Some(spoilage) = &mut g.rules.spoilage {
        spoilage.aged_after = spoilage.aged_after.saturating_mul(ground);
        spoilage.toxic_after = spoilage.toxic_after.saturating_mul(ground);
    }
    if let Some(hosting) = &mut g.rules.hosting {
        hosting.period = hosting.period.saturating_mul(ground);
    }
    let oldest = (0..founding.lineages).map(|i| role_time(founding.role(i)).founding_age_days).max().unwrap_or(0);
    let started = minutes(oldest * DAY).div_ceil(year) * year;
    let moved = started.checked_sub(g.started).ok_or("the world began after its oldest founder")?;
    g.started = started;
    for (&first, group) in g.population.groups.iter_mut() {
        let e = group.entity_mut();
        e.arrived += moved;
        e.born += moved;
        let Some(i) = e.lineage.strip_prefix("lineage:").and_then(|i| i.parse::<u32>().ok()).filter(|i| *i < founding.lineages) else {
            continue;
        };
        let span = minutes(role_time(founding.role(i)).founding_age_days * DAY).max(1);
        e.born = started - crate::draw(founding.seed, "founding-age", &[first]) % span;
    }
    Ok(())
}
