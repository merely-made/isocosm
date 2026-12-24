//! Runs a starter world by the day and prints a census at intervals: cohorts, living and dead
//! members, lines alive, places settled, the time the last day took and the day step's tally.
//!
//! Arguments by position, each optional: seed (1403), ticks in a day (1440), days (30), days
//! between prints (5), group cap (48), real-time rates on (1), daily settlement on (1), ticks
//! per advance (60), individuals mode (0), refuge (0), search (0), print what the day read (0),
//! lives to follow (0).
use cosmograph::{Execution, Founding, Simulation, population::dynamics::Daily};
use std::{collections::BTreeMap, time::Instant};

fn arg(n: usize, default: u64) -> u64 {
    std::env::args().nth(n).and_then(|s| s.parse().ok()).unwrap_or(default)
}

fn main() {
    let (seed, day, days, every) = (arg(1, 1403), arg(2, 1440), arg(3, 30), arg(4, 5));
    let mut founding = Founding::starter(seed);
    let daily = Daily { day, groups: arg(5, 48) as u32, refuge: arg(10, 0), search: arg(11, 0) as u32 };
    founding.daily = (arg(7, 1) == 1).then_some(daily);
    founding.real_time = arg(6, 1) == 1;
    let genesis = founding.generate().unwrap();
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
    // Living members of each numbered line, in order.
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
    // Follow this many lives, each the first living member of a different place.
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
        if d % every == 0 || d == 1 {
            assert_eq!(sim.matter(), matter, "matter moved");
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
    println!("{days} days in {:?}; hash {:x}", started.elapsed(), sim.state_hash());
}
