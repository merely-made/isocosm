use super::*;
use crate::spread::Identity;

fn lives(e: &Entity) -> bool {
    e.kingdom != "kingdom:world" && !crate::directing::is_participant(e)
}

const TURN: Tick = 432;

fn hosted(sim: &Simulation) -> BTreeMap<(Id, Key), (u64, u64, u64)> {
    let keys: Vec<Key> = sim.state.spreads.identities.iter().filter(|i| matches!(i, Identity::Surface(_))).map(Identity::key).collect();
    let mut out: BTreeMap<(Id, Key), (u64, u64, u64)> = BTreeMap::new();
    for (id, site) in &sim.state.sites {
        for key in &keys {
            out.entry((*id, key.clone())).or_default().0 = site.accounts.get(key).copied().unwrap_or(0);
        }
    }
    for g in sim.state.population.groups.values() {
        let Some(site) = g.entity.resident_site() else { continue };
        for key in &keys {
            let stock = hosting::held(g, key).unwrap();
            let own = g.entity.accounts.get(key).copied().unwrap_or(0);
            let carriers = if g.pool.contains_key(key) { g.count.min(stock) } else if own > 0 { g.count } else { 0 };
            let slot = out.entry((site, key.clone())).or_default();
            (slot.1, slot.2) = (slot.1 + carriers, slot.2 + stock);
        }
    }
    out
}

fn worlds(seed: u64) -> (Simulation, Simulation) {
    let mut founding = Founding::starter(seed);
    founding.real_time = true;
    founding.bodies.as_mut().unwrap().hazard = [0; 2];
    founding.daily = None;
    let minute = Simulation::new(founding.generate().unwrap(), Execution::Grouped).unwrap();
    assert!(minute.genesis.rules.daily.is_none());
    founding.daily = Some(Daily { day: TURN, rings: Vec::new(), ..Daily::default() });
    let day = Simulation::new(founding.generate().unwrap(), Execution::Grouped).unwrap();
    let rule = day.genesis.rules.hosting.as_ref().unwrap();
    assert_eq!((rule.period, rule.die), (TURN, Some([1, 20])));
    (day, minute)
}

#[test]
fn a_stock_enters_the_same_bodies_by_the_day_as_by_the_minute() {
    let (mut day, mut minute) = worlds(7);
    assert!(hosted(&day).values().any(|(ground, ..)| *ground > 0), "the world founds stocks in its ground");
    let total = day.matter();
    for turn in 1..=2 {
        day.advance(TURN).unwrap();
        minute.advance(TURN).unwrap();
        assert_eq!(day.daily_refusal(), None);
        assert_eq!((day.matter(), minute.matter()), (total, total));
        assert_eq!(hosted(&day), hosted(&minute), "turn {turn}");
    }
    let tally = day.daily_tally();
    assert!(tally.entered > 0 && tally.drained > 0, "{tally:?}");
}

#[test]
fn the_same_host_pays_the_same_stock_death_by_either_clock() {
    let (mut day, mut minute) = worlds(7);
    let held = day.matter();
    let mut plan = compile::plan(&day.genesis).unwrap();
    let mut seen = HashMap::new();
    let guests = day.guests();
    let mut tally = Tally::default();
    let carriers = |sim: &Simulation| {
        let mut realised = sim.clone();
        let places: Vec<Id> = realised.state.sites.keys().copied().collect();
        realised.unsettle(&places).unwrap();
        let mut stocks = BTreeMap::new();
        for identity in &realised.state.spreads.identities {
            let Identity::Surface(key) = identity else { continue };
            for (first, group) in &realised.state.population.groups {
                if let Some(&amount) = group.entity.accounts.get(key).filter(|n| **n > 0) {
                    for id in *first..*first + group.count {
                        stocks.insert((id, key.clone()), amount);
                    }
                }
            }
        }
        stocks
    };
    for turn in 1..=6 {
        let tick = day.state.tick + TURN;
        day.state.tick = tick;
        for (site, firsts) in rows::residents(&day) {
            day.host_turn(&mut plan, &mut seen, &guests, site, &firsts, &mut tally).unwrap();
        }
        minute.take_turn(tick).unwrap();
        assert_eq!((day.matter(), minute.matter()), (held, held));
        assert_eq!(hosted(&day), hosted(&minute), "turn {turn}");
        assert_eq!(carriers(&day), carriers(&minute), "turn {turn}");
    }
    assert!(tally.entered > 0 && tally.drained > 0);
}

#[test]
fn a_stock_entering_some_of_a_group_leaves_the_rest_clean() {
    let (mut sim, _) = worlds(7);
    let rule = sim.genesis.rules.hosting.clone().unwrap();
    let has = |sim: &Simulation, key: &Key, gene: &Key| sim.state.lineages[key].traits.contains(gene);
    let key = sim.state.spreads.identities.iter().map(Identity::key).find(|k| has(&sim, k, &rule.enter)).expect("a stock that enters bodies");
    let host = |e: &Entity| e.alive && lives(e);
    let mut groups: Vec<(Id, Id, u64, u64)> = Vec::new();
    for (site, firsts) in rows::residents(&sim) {
        let mut before = 0;
        for first in firsts {
            let g = &sim.state.population.groups[&first];
            if host(&g.entity) && g.count > 1 {
                groups.push((site, first, g.count, before));
            }
            before += if host(&g.entity) { g.count } else { 0 };
        }
    }
    let reached = |site: Id, stock: u64| {
        let detritus = sim.state.sites[&site].accounts.get(crate::ecology::world_time::DETRITUS).copied().unwrap_or(0);
        let mut left = stock + if has(&sim, &key, &rule.rot) { hosting::share(stock, rule.take).min(detritus) } else { 0 };
        left -= rule.dying(left, sim.state.tick + TURN, site, &key, None);
        let mut bodies = 0;
        while hosting::share(left, rule.send) > 0 {
            left -= hosting::share(left, rule.send);
            bodies += 1;
        }
        bodies
    };
    let inside = |site, before: u64, count: u64| (1..2_000).find(|s| reached(site, *s) > before && reached(site, *s) < before + count);
    let (site, first, count, before, stock) = groups
        .iter()
        .find_map(|&(site, first, count, before)| inside(site, before, count).map(|stock| (site, first, count, before, stock)))
        .expect("a stock that ends inside a group");
    let entered = reached(site, stock) - before;
    let accounts = &mut sim.state.sites.get_mut(&site).unwrap().accounts;
    let was = accounts.insert(key.clone(), stock).unwrap_or(0);
    let soil = accounts.get_mut("world:soil").unwrap();
    *soil = *soil + was - stock;
    let held = sim.matter();
    sim.conserved = held;
    sim.advance(TURN).unwrap();
    assert_eq!(sim.matter(), held);
    let carrying: u64 = (sim.state.population.groups.range(first..first + count))
        .filter(|(_, g)| hosting::held(g, &key).unwrap() > 0)
        .map(|(_, g)| {
            assert!(hosting::held(g, &key).unwrap() >= g.count, "every member of a carrying group carries");
            g.count
        })
        .sum();
    assert_eq!(carrying, entered, "the first {entered} of {count} carry the stock and the rest are clean");
}

#[test]
fn the_dead_give_their_stocks_back_at_the_stocks_next_turn() {
    let mut sim = starter(7, Daily::default());
    let held = sim.matter();
    let keys: Vec<Key> = sim.state.spreads.identities.iter().map(Identity::key).collect();
    let holding = |sim: &Simulation| -> BTreeSet<Id> {
        let dead = sim.state.population.groups.iter().filter(|(_, g)| !g.entity.alive);
        dead.filter(|(_, g)| keys.iter().any(|key| hosting::held(g, key).unwrap() > 0)).flat_map(|(first, g)| *first..*first + g.count).collect()
    };
    let mut before = BTreeSet::new();
    for day in 1..=8 {
        sim.advance(1440).unwrap();
        assert_eq!(sim.matter(), held, "day {day}");
        let now = holding(&sim);
        assert!(now.is_disjoint(&before), "day {day}: the dead held a stock through a day of its turns");
        before = now;
    }
    let tally = sim.daily_tally();
    assert!(tally.deaths > 0 && tally.drained > 0, "{tally:?}");
}

#[test]
fn a_stock_that_leaks_into_a_reserve_sends_its_place_back_to_the_minute_scheduler() {
    let mut sim = starter(7, Daily { day: TURN, rings: Vec::new(), ..Daily::default() });
    let rule = sim.genesis.rules.hosting.clone().unwrap();
    let key = sim.state.spreads.identities.iter().map(Identity::key).next().expect("a hosted stock");
    assert!(sim.guests().iter().all(|g| !g.leaks()), "a world that founds no reserve has no leak to step");
    sim.state.lineages.get_mut(&key).unwrap().traits = [rule.leak.clone()].into();
    let host = |e: &Entity| e.alive && lives(e) && e.lineage != key;
    let (site, first) = rows::residents(&sim)
        .into_iter()
        .find_map(|(site, firsts)| firsts.into_iter().find(|f| host(&sim.state.population.groups[f].entity)).map(|f| (site, f)))
        .expect("a living host");
    let line = sim.state.population.groups[&first].entity.lineage.clone();
    let reserve = crate::rules::AccountKind::Matter { lineage: line, reserve: true, provision: false };
    Arc::make_mut(&mut sim.genesis).rules.accounts.insert("matter:kept".into(), reserve);
    let group = sim.state.population.groups.get_mut(&first).unwrap();
    Arc::make_mut(&mut group.entity).accounts.insert(key.clone(), 4);
    for (id, s) in &mut sim.state.sites {
        let lay = s.accounts.remove(&key).unwrap_or(0);
        *s.accounts.get_mut("world:soil").unwrap() += lay;
        if *id == site {
            *s.accounts.get_mut("world:soil").unwrap() -= 4 * sim.state.population.groups[&first].count;
        }
    }
    sim.conserved = sim.matter();
    assert!(sim.guests().iter().any(hosting::Guest::leaks));
    sim.advance(TURN).unwrap();
    assert!(!sim.state.settled.contains(&site), "the place left the day");
    assert!(sim.daily_unread().get(&site).is_some_and(|why| why.contains("reserve")), "{:?}", sim.daily_unread());
    assert_eq!(sim.state.settled.len() + 1, sim.state.sites.len(), "every other place stays settled");
}
