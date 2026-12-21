use cosmograph::{
    Execution, Founding, Result, Session, directing::rhythm::living_members, map::Layout,
};
use std::time::Instant;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mut number = |name: &str, default| match args.next() {
        None => Ok(default),
        Some(v) => v
            .parse::<u64>()
            .map_err(|_| format!("expected a number for {name}")),
    };
    let seed = number("seed", 1403)?;
    let ticks = number("ticks", 12)?;
    let width = u32::try_from(number("width", 0)?).map_err(|_| "width overflow")?;
    let side = number("side", 0)?;
    let limit = usize::try_from(number("evaluation limit", 0)?).map_err(|_| "limit overflow")?;
    let mode = match args.next().as_deref() {
        None | Some("grouped") => Execution::Grouped,
        Some("individuals") => Execution::Individuals,
        _ => return Err("expected grouped or individuals".into()),
    };
    let mut recipe = Founding::starter(seed);
    let Some(Layout::Grid(grid)) = recipe.map.as_mut() else {
        return Err("starter must have a grid".into());
    };
    if width != 0 {
        grid.width = width;
        grid.height = width;
        grid.shape = "shape:plane".into();
        recipe.sites = width.checked_mul(width).ok_or("site count overflow")?;
    }
    if side != 0 {
        grid.side = side;
    }
    eprintln!(
        "start seed={seed} shape={} size={}x{} side={} ticks={ticks} mode={mode:?}",
        grid.shape, grid.width, grid.height, grid.side
    );
    let started = Instant::now();
    let mut genesis = recipe.generate()?;
    if limit != 0 {
        genesis.rules.limits.events_per_advance = limit;
    }
    let mut session = Session::new(genesis, mode)?;
    let founded = started.elapsed().as_micros();
    let initial = session.sim.budget();
    let founding_sites = session.sim.state().sites.len();
    let sim = &session.sim;
    eprintln!(
        "found us={founded} lives={} groups={} sites={} processes={} limit={} mass={} ground={:?}",
        living_members(sim)?,
        sim.state().population.groups.len(),
        sim.state().sites.len(),
        sim.genesis().rules.processes.len(),
        sim.genesis().rules.limits.events_per_advance,
        initial.total(),
        initial.sites
    );
    let mut failure = None;
    for tick in 1..=ticks {
        eprintln!("enter tick={tick}");
        let start = Instant::now();
        let result = session.advance(1);
        let us = start.elapsed().as_micros();
        let sim = &session.sim;
        let budget = sim.budget();
        eprintln!(
            "tick={tick} us={us} lives={} groups={} notes={} mass={} living={} sites={} result={result:?}",
            living_members(sim)?,
            sim.state().population.groups.len(),
            sim.state().notes.len(),
            budget.total(),
            budget.living.values().sum::<u128>(),
            budget.sites.values().sum::<u128>()
        );
        if sim.state().sites.len() == founding_sites && budget.total() != initial.total() {
            return Err(format!("matter changed before any site was retained at tick {tick}"));
        }
        if let Err(error) = result {
            failure = Some(error);
            break;
        }
    }
    let mut profile = cosmograph::profile_totals();
    profile.sort_by_key(|(_, stats)| std::cmp::Reverse(stats[0]));
    for (key, [ns, calls, total]) in profile {
        if total > 0 || ns > 100_000 {
            eprintln!("profile {key} us={} calls={calls} total={total}", ns / 1000);
        }
    }
    let start = Instant::now();
    let bytes = serde_json::to_vec(&session.save()).map_err(|e| e.to_string())?;
    eprintln!(
        "save tick={} bytes={} us={}",
        session.sim.state().tick,
        bytes.len(),
        start.elapsed().as_micros()
    );
    let replay = Instant::now();
    let restored = Session::load_json(&bytes, mode)?;
    if restored.sim.witness() != session.sim.witness() {
        return Err("replay disagrees".into());
    }
    eprintln!(
        "replay us={} hash={}",
        replay.elapsed().as_micros(),
        session.sim.state_hash()
    );
    if std::env::var_os("COSMOGRAPH_COMPARE_MEMBERS").is_some() {
        let accepted = || {
            cosmograph::profile_totals()
                .into_iter()
                .filter(|(label, _)| label.ends_with("#accepted"))
                .map(|(key, values)| (key, values[2]))
                .collect::<std::collections::BTreeMap<_, _>>()
        };
        let mut reference = Session::new(session.sim.genesis().clone(), Execution::Individuals)?;
        let mut grouped = Session::new(session.sim.genesis().clone(), Execution::Grouped)?;
        for tick in 1..=session.sim.state().tick {
            let before = accepted();
            let each = reference.advance(1)?;
            let middle = accepted();
            let batch = grouped.advance(1)?;
            let individual = reference.sim.entity_witness();
            let cohorts = grouped.sim.entity_witness();
            if let Some(difference) = state_witness::first_divergence(&individual, &cohorts) {
                for (label, end) in accepted() {
                    let x = *before.get(&label).unwrap_or(&0);
                    let y = *middle.get(&label).unwrap_or(&0);
                    if end - y != y - x {
                        eprintln!("{label} individual={} grouped={}", y - x, end - y);
                    }
                }
                for d in state_witness::divergences(&individual, &cohorts)
                    .filter(|d| !d.label.starts_with("arrival:"))
                    .take(12)
                {
                    eprintln!("different {d}");
                }
                return Err(format!(
                    "individual history disagrees at tick {tick}: {difference}, individual={each:?} grouped={batch:?}"
                ));
            }
        }
        eprintln!("individual member histories match");
    }
    failure.map_or(Ok(()), Err)
}
