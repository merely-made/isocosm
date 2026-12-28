use cosmograph::{Execution, Founding, Simulation, population::dynamics::Daily};
use std::{collections::BTreeMap, time::Instant};

fn arg(n: usize, default: u64) -> u64 {
    std::env::args().nth(n).and_then(|s| s.parse().ok()).unwrap_or(default)
}

fn main() {
    let (seed, day, days, every) = (arg(1, 1403), arg(2, 1440), arg(3, 30), arg(4, 5));
    let mut founding = Founding::starter(seed);
    if arg(19, 0) == 0 { founding.movement = None; }
    let rings = Daily::default().rings.into_iter().filter(|r| arg(14, 1) == 1 && r.step < day && day % r.step == 0).collect();
    let daily = Daily { day, groups: arg(5, 48) as u32, refuge: arg(10, 0), search: arg(11, 0) as u32, rings };
    founding.daily = (arg(7, 1) == 1).then_some(daily);
    founding.real_time = arg(6, 1) == 1;
    if arg(15, 1) == 0 { founding.stock_death = None; }
    let probe = arg(16, 0) == 1;
    if probe {
        let b = founding.bodies.as_mut().unwrap();
        b.hazard = cosmograph::harm::hazard::RATE;
        b.wound = cosmograph::harm::hazard::CELLS;
        founding.site_hazards = true;
    }
    let mut genesis = founding.generate().unwrap();
    assert_eq!(genesis.rules.processes.contains_key(cosmograph::harm::hazard::ID), probe);
    assert!(genesis.rules.processes.contains_key(cosmograph::harm::rest::ID));
    if arg(17, 1) == 0 {
        for p in genesis.rules.processes.values_mut() {
            for effect in &mut p.effects {
                if let cosmograph::rules::Effect::Birth { brood, .. } = effect { *brood = 1; }
            }
        }
    }
    if arg(18, 0) == 1 {
        assert_eq!(genesis.rules.site_hazards.is_some(), probe);
        assert!(genesis.rules.daily.is_some());
        genesis.rules.daily = None;
    }
    println!("stock death {:?}, hazards {}, real-time broods {}", founding.stock_death, u8::from(probe), arg(17, 1));
    let mode = if arg(9, 0) == 1 { Execution::Individuals } else { Execution::Grouped };
    let mut sim = Simulation::new(genesis, mode).unwrap();
    println!("refusal {:?}", sim.daily_refusal());
    let census = |sim: &Simulation| {
        let mut lines: BTreeMap<String, [u64; 2]> = BTreeMap::new();
        let (mut cohorts, mut living, mut dead) = (0u64, 0u64, 0u64);
        for g in sim.state().population.groups.values() {
            cohorts += 1;
            if g.entity.kingdom == "kingdom:world" || g.entity.kingdom == "kingdom:participant" {
                continue;
            }
            let slot = lines.entry(g.entity.lineage.clone()).or_default();
            if g.entity.alive { living += g.count; slot[0] += g.count } else { dead += g.count; slot[1] += g.count }
        }
        let alive = lines.values().filter(|n| n[0] > 0).count();
        (cohorts, living, dead, alive, lines.len())
    };
    let by_line = |sim: &Simulation| -> String {
        let mut lines: BTreeMap<u32, u64> = BTreeMap::new();
        for g in sim.state().population.groups.values().filter(|g| g.entity.alive) {
            if let Some(i) = g.entity.lineage.strip_prefix("lineage:").and_then(|i| i.parse().ok()) {
                *lines.entry(i).or_default() += g.count;
            }
        }
        lines.iter().map(|(i, n)| format!("{i}:{n}")).collect::<Vec<_>>().join(" ")
    };
    let matter = sim.matter();
    println!("start {:?} matter {matter} sites {}", census(&sim), sim.state().sites.len());
    let special = sim.state().population.groups.values().filter(|g| g.entity.authored.is_some() || g.entity.kingdom == "kingdom:participant").count();
    println!("authored or participant cohorts {special}, buffer {}", sim.genesis().rules.collection_buffer);
    let step = arg(8, 60).clamp(1, day);
    let mut seen = std::collections::BTreeSet::new();
    let follow: Vec<u64> = sim
        .state()
        .population
        .groups
        .iter()
        .filter(|(_, g)| g.entity.alive && g.entity.lineage.starts_with("lineage:") && seen.insert(g.entity.place))
        .map(|(first, _)| *first)
        .take(arg(13, 0) as usize)
        .collect();
    for id in &follow {
        sim.inspect(*id).unwrap();
    }
    println!("following {follow:?}");
    let started = Instant::now();
    for d in 1..=days {
        let t = Instant::now();
        for _ in 0..day / step {
            sim.advance(step).unwrap();
        }
        assert_eq!(sim.matter(), matter, "matter moved on day {d}");
        if d % every == 0 || d == 1 {
            let (cohorts, living, dead, alive, lines) = census(&sim);
            println!(
                "day {d}: cohorts {cohorts} living {living} dead {dead} lines {alive}/{lines} settled {} last {:?} {:?}",
                sim.settled_places().len(),
                t.elapsed(),
                sim.daily_tally()
            );
            println!("    {}", by_line(&sim));
            if !sim.daily_unread().is_empty() {
                println!("    unread {:?}", sim.daily_unread());
            }
        }
    }
    if arg(12, 0) == 1 {
        for line in sim.daily_readout() {
            println!("{line}");
        }
    }
    let mut hosted = 0i128;
    for identity in &sim.state().spreads.identities {
        if let cosmograph::spread::Identity::Surface(key) = identity {
            for site in sim.state().sites.values() {
                hosted += i128::from(site.accounts.get(key).copied().unwrap_or(0));
            }
            for group in sim.state().population.groups.values() {
                hosted += i128::from(group.entity.accounts.get(key).copied().unwrap_or(0)) * i128::from(group.count)
                    + group.pool.get(key).copied().unwrap_or(0);
            }
        }
    }
    println!("hosted {hosted}");
    println!("minute hazard hits {}", sim.minute_hazard_hits());
    println!("minute hazard deaths {}", sim.minute_hazard_deaths());
    println!("{days} days in {:?}; hash {:x}", started.elapsed(), sim.state_hash());
}
