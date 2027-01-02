use super::*;
use crate::{
    lineage::branch::Branch,
    meaning::{mass, matter},
    schema::Provenance,
};

const HOUR: Daily = Daily { day: 60, groups: 48, refuge: 0, search: 0, rings: Vec::new() };

fn lives(e: &Entity) -> bool {
    e.kingdom != "kingdom:world" && !crate::directing::is_participant(e)
}

fn census(sim: &Simulation, site: Id) -> BTreeMap<(Key, Option<Key>, bool), (u64, i128)> {
    let rules = &sim.genesis.rules;
    let mut out: BTreeMap<_, (u64, i128)> = BTreeMap::new();
    for g in sim.state.population.groups.values().filter(|g| lives(&g.entity) && g.entity.resident_site() == Some(site)) {
        let e = &g.entity;
        let slot = out.entry((e.lineage.clone(), e.branch().map(|b| b.key.clone()), e.alive)).or_default();
        let pooled: i128 = g.pool.iter().filter(|(k, _)| matter(rules, k)).map(|(_, v)| *v).sum();
        slot.0 += g.count;
        slot.1 += mass(&anatomy::books(e), rules) as i128 * i128::from(g.count) + pooled;
    }
    out
}

fn resident(sim: &Simulation) -> (Id, Id) {
    let settled = &sim.state.settled;
    sim.state
        .population
        .groups
        .iter()
        .find_map(|(first, g)| {
            let site = g.entity.resident_site().filter(|s| settled.contains(s))?;
            (g.entity.alive && lives(&g.entity) && !sim.genesis.rules.dormant(&g.entity)).then_some((*first, site))
        })
        .expect("a living cohort in a settled place")
}

#[test]
fn a_starter_world_settles_by_the_day() {
    let mut sim = starter(1403, Daily::default());
    assert_eq!(sim.daily_refusal(), None);
    let held = sim.matter();
    for day in 1..=3 {
        for _ in 0..24 {
            sim.advance(60).unwrap();
        }
        assert_eq!(sim.matter(), held, "day {day}");
    }
    let tally = sim.daily_tally();
    assert_eq!(tally.days, 3);
    assert!(!sim.state.settled.is_empty() && tally.eaten > 0 && tally.fixed > 0, "{tally:?}");
}

#[test]
fn a_rolled_back_advance_leaves_no_settlement_behind() {
    let mut sim = starter(1403, HOUR);
    sim.advance(60).unwrap();
    let before = (sim.state_hash(), sim.matter(), sim.state.settled.clone(), sim.state.population.count());
    let outer = sim.begin();
    sim.advance(180).unwrap();
    assert_ne!(sim.state_hash(), before.0, "three settled hours change the world");
    sim.finish(outer, false);
    assert_eq!((sim.state_hash(), sim.matter(), sim.state.settled.clone(), sim.state.population.count()), before);
    sim.advance(120).unwrap();
    let mut fresh = starter(1403, HOUR);
    fresh.advance(180).unwrap();
    assert_eq!(sim.state_hash(), fresh.state_hash(), "a rollback leaves nothing stale behind");
}

#[test]
fn the_days_do_not_depend_on_how_the_clock_is_cut() {
    let mut whole = starter(1403, HOUR);
    whole.advance(240).unwrap();
    let mut cut = starter(1403, HOUR);
    for ticks in [7, 53, 60, 1, 59, 45, 15] {
        cut.advance(ticks).unwrap();
    }
    assert_eq!(cut.state().tick, whole.state().tick);
    assert_eq!(cut.state_hash(), whole.state_hash());
    assert_eq!(cut.daily_tally(), whole.daily_tally());
}

#[test]
fn the_cap_joins_like_bodies_and_never_lines_or_branches() {
    let mut sim = starter(1403, HOUR);
    sim.advance(60).unwrap();
    let (first, site) = resident(&sim);
    let body = Arc::clone(&sim.state.population.groups[&first].entity);
    sim.state.population.insert(Arc::clone(&body), 3).unwrap();
    let mut elder = (*body).clone();
    elder.born = body.born.saturating_sub(5 * DAY);
    sim.state.population.insert(elder, 4).unwrap();
    let mut split = (*body).clone();
    split.provenance = Provenance::Branched {
        born: "birth:test".into(),
        branch: Arc::new(Branch { origin: "site:test".into(), key: "branch:test".into() }),
    };
    sim.state.population.insert(split, 2).unwrap();
    let (held, before) = (sim.matter(), census(&sim, site));
    let standing = rows::residents(&sim).remove(&site).unwrap();
    let mut cache = std::mem::take(&mut sim.daily);
    let Cache { plan, seen, tally, .. } = &mut cache;
    let plan = plan.as_mut().unwrap().as_mut().unwrap();
    *tally = Tally::default();
    sim.cap(&Daily { groups: 1, ..HOUR }, 9, standing, &BTreeSet::new(), &[], plan, seen, tally).unwrap();
    assert_eq!(sim.matter(), held, "joining groups moved matter");
    assert_eq!(census(&sim, site), before, "every line and branch keeps its members and its matter");
    let of = |branched: bool| -> Vec<u64> {
        let here = sim.state.population.groups.values().filter(|g| g.entity.resident_site() == Some(site));
        here.filter(|g| g.entity.alive && !sim.genesis.rules.dormant(&g.entity))
            .filter(|g| g.entity.lineage == body.lineage && g.entity.branch().is_some() == branched)
            .map(|g| g.count)
            .collect()
    };
    assert_eq!(of(true), [2], "the branch stands apart");
    assert_eq!(of(false).len(), 1, "the line's own bodies joined past the cap: {:?}", of(false));
    assert!(tally.merged >= 2 && tally.over_cap > 0, "{tally:?}");
}

#[test]
fn like_bodies_born_together_join_under_any_cap() {
    let mut sim = starter(1403, HOUR);
    sim.advance(60).unwrap();
    let (first, site) = resident(&sim);
    let body = Arc::clone(&sim.state.population.groups[&first].entity);
    let twin = sim.state.population.insert(Arc::clone(&body), 3).unwrap();
    let mut elder = (*body).clone();
    elder.born = body.born.saturating_sub(5 * DAY);
    let elder = sim.state.population.insert(elder, 4).unwrap();
    let vitals = sim.state.population.groups[&first].vitals.clone();
    for like in [twin, elder] {
        sim.state.population.groups.get_mut(&like).unwrap().vitals.clone_from(&vitals);
    }
    let before = census(&sim, site);
    let standing = rows::residents(&sim).remove(&site).unwrap();
    let mut cache = std::mem::take(&mut sim.daily);
    let Cache { plan, seen, tally, .. } = &mut cache;
    let plan = plan.as_mut().unwrap().as_mut().unwrap();
    sim.cap(&Daily { groups: 4096, ..HOUR }, 9, standing, &BTreeSet::new(), &[], plan, seen, tally).unwrap();
    assert_eq!(census(&sim, site), before);
    let groups = &sim.state.population.groups;
    assert!(!groups.contains_key(&twin) && !groups.contains_key(&first), "the twins stand as one group");
    assert_eq!(groups[&elder].count, 4, "under the cap an elder keeps its own group");
}

#[test]
fn a_pinned_group_is_never_joined() {
    let mut sim = starter(1403, HOUR);
    sim.advance(60).unwrap();
    let (first, site) = resident(&sim);
    let body = Arc::clone(&sim.state.population.groups[&first].entity);
    let twin = sim.state.population.insert(Arc::clone(&body), 3).unwrap();
    let standing = rows::residents(&sim).remove(&site).unwrap();
    let mut cache = std::mem::take(&mut sim.daily);
    let Cache { plan, seen, tally, .. } = &mut cache;
    let plan = plan.as_mut().unwrap().as_mut().unwrap();
    sim.cap(&Daily { groups: 1, ..HOUR }, 9, standing, &BTreeSet::from([twin + 1]), &[], plan, seen, tally).unwrap();
    assert_eq!(sim.state.population.groups[&twin].count, 3, "someone points at a member of this group");
}

#[test]
fn a_watched_place_gets_its_bodies_back_whole() {
    let mut sim = starter(1403, HOUR);
    sim.advance(600).unwrap();
    let held = sim.matter();
    let settled = sim.state.settled.clone();
    let pooled = |sim: &Simulation, site: Id| {
        let here = sim.state.population.groups.values().filter(|g| g.entity.resident_site() == Some(site));
        here.filter(|g| g.entity.alive && !g.pool.is_empty()).count()
    };
    let site = *settled.iter().max_by_key(|s| pooled(&sim, **s)).unwrap();
    assert!(pooled(&sim, site) > 0, "ten settled hours leave some group holding its tissue in common");
    let before = census(&sim, site);
    sim.unsettle(&[site]).unwrap();
    assert!(!sim.state.settled.contains(&site));
    assert_eq!(sim.matter(), held);
    assert_eq!(census(&sim, site), before, "each line holds what it held");
    assert_eq!(pooled(&sim, site), 0, "every living body holds its own share");
}

#[test]
fn following_a_life_takes_its_place_off_the_day_and_back() {
    let mut sim = starter(1403, HOUR);
    sim.advance(120).unwrap();
    let (held, days) = (sim.matter(), sim.daily_tally().days);
    let (first, site) = resident(&sim);
    sim.inspect(first).unwrap();
    sim.advance(1).unwrap();
    assert!(!sim.state.settled.contains(&site), "a followed life's place leaves the day at the next span");
    let own = &sim.state.population.groups[&first];
    assert!(own.count == 1 && own.pool.is_empty(), "the followed life holds its own tissue");
    sim.advance(119).unwrap();
    assert!(!sim.state.settled.contains(&site) && sim.daily_tally().days == days + 2, "the rest of the world kept its days");
    assert_eq!(sim.matter(), held);
    sim.release(first);
    sim.advance(120).unwrap();
    assert!(sim.state.settled.contains(&site), "an unwatched place settles again at a day's end");
    assert_eq!(sim.matter(), held);
}

#[test]
fn a_line_split_from_its_parent_keeps_its_own_group() {
    let mut sim = starter(1403, Daily { groups: 1, ..HOUR });
    sim.advance(60).unwrap();
    let (first, _) = resident(&sim);
    sim.inspect(first).unwrap();
    sim.speciate(first, "split").unwrap();
    sim.release(first);
    let held = sim.matter();
    sim.advance(10 * DAY).unwrap();
    assert_eq!(sim.matter(), held);
    let split: u64 = sim.state.population.groups.values().filter(|g| g.entity.lineage == "lineage:split").map(|g| g.count).sum();
    assert!(split >= 1, "a cap of one group still leaves the new line its own");
    assert!(sim.daily_tally().merged > 0, "the cap was at work");
}

#[test]
fn a_place_the_day_cannot_read_stays_on_the_minute_scheduler() {
    let mut founding = Founding::starter(1403);
    founding.daily = Some(HOUR);
    founding.real_time = true;
    let mut genesis = founding.generate().unwrap();
    let members = |line: &str| -> u64 {
        genesis.population.groups.values().filter(|g| g.entity.alive && g.entity.lineage == format!("lineage:{line}")).map(|g| g.count).sum()
    };
    let fed = genesis.rules.processes.keys().filter_map(|id| id.strip_prefix("ecology:feed-")).filter(|i| i.parse::<u32>().is_ok());
    let line = fed.max_by_key(|i| members(i)).expect("a kind that feeds").to_string();
    let mut odd = genesis.rules.processes[&format!("ecology:feed-{line}")].clone();
    odd.id = format!("ecology:feed-{line}-odd");
    odd.period = Some(7);
    genesis.rules.processes.insert(odd.id.clone(), odd);
    let mut sim = Simulation::new(genesis, Execution::Grouped).unwrap();
    assert_eq!(sim.daily_refusal(), None, "the world as a whole still settles");
    let held = sim.matter();
    sim.advance(120).unwrap();
    assert_eq!(sim.matter(), held);
    let unread = sim.daily_unread().clone();
    assert!(!unread.is_empty() && unread.len() < sim.state.sites.len(), "{unread:?}");
    assert!(unread.keys().all(|site| !sim.state.settled.contains(site)), "an unread place is never settled");
    assert_eq!(sim.state.settled.len() + unread.len(), sim.state.sites.len(), "every other place settles");
    assert_eq!(sim.daily_tally().days, 2);
}

#[test]
fn a_place_followed_mid_day_settles_the_hours_already_gone() {
    let mut sim = starter(1403, HOUR);
    sim.advance(90).unwrap();
    let (held, before) = (sim.matter(), sim.daily_tally());
    let (first, site) = resident(&sim);
    sim.inspect(first).unwrap();
    sim.advance(1).unwrap();
    let after = sim.daily_tally();
    assert!(!sim.state.settled.contains(&site));
    assert!(after.released > before.released && after.days == before.days, "{after:?}");
    assert_eq!(after.places - before.places, after.released - before.released, "each place that left settled its half day first");
    assert_eq!(sim.matter(), held);
}

#[test]
fn a_gate_the_day_has_no_form_for_keeps_its_bodies_on_the_minute_scheduler() {
    let mut founding = Founding::starter(1403);
    founding.daily = Some(HOUR);
    founding.real_time = true;
    founding.limits = Some(crate::ecology::Limits { stocked: Some(1), ..Default::default() });
    let mut sim = Simulation::new(founding.generate().unwrap(), Execution::Grouped).unwrap();
    assert_eq!(sim.daily_refusal(), None);
    sim.advance(1).unwrap();
    let unread = sim.daily_unread();
    assert!(!unread.is_empty() && unread.values().all(|why| why.contains("EdiblePerHead")), "{unread:?}");
    assert!(unread.keys().all(|site| !sim.state.settled.contains(site)));
}

#[test]
fn a_light_curve_reads_the_same_in_whatever_order_its_holdings_are_asked() {
    let sim = starter(1403, Daily::default());
    let rules = &sim.genesis.rules;
    let mut plan = compile::plan(&sim.genesis).unwrap();
    let mut seen = HashMap::new();
    let mut read = 0;
    for group in sim.state.population.groups.values() {
        let Some(s) = plan.see(&mut seen, rules, &sim.state.lineages, group).unwrap() else { continue };
        let Some(kept) = s.lit else { continue };
        let b = &plan.forms[s.form];
        let (projected, budget) = b.production.canopy.or(b.trade.canopy).expect("a curve is read for a canopy rule");
        let fresh = || Canopy::of(&group.entity, &b.tissue, projected, budget, s.held, s.room).expect("a small body");
        let (up, down) = (fresh(), fresh());
        let top = s.held.saturating_add(s.room).min(48);
        let rising: Vec<u64> = (0..=top).map(|holds| up.at(rules, holds)).collect();
        let mut falling: Vec<u64> = (0..=top).rev().map(|holds| down.at(rules, holds)).collect();
        falling.reverse();
        assert_eq!(rising, falling, "{} holding {}", group.entity.lineage, s.held);
        let stands = crate::trophic::canopy_light::capture(&group.entity, &b.tissue).1;
        assert_eq!(kept.at(rules, s.held), if projected { stands.min(u64::from(budget) * 64) } else { rising[s.held as usize] });
        assert_eq!(kept.at(rules, s.held), rising[s.held as usize]);
        read += 1;
        if read == 16 {
            break;
        }
    }
    assert!(read > 0, "the starter world holds canopy plants");
}

#[test]
fn a_partner_gives_out_of_the_days_gain_and_the_world_keeps_its_matter() {
    for seed in [7, 42, 99, 2026] {
        let mut sim = starter(seed, Daily::default());
        let held = sim.matter();
        for day in 1..=5 {
            sim.advance(DAY).unwrap();
            assert_eq!(sim.matter(), held, "seed {seed}, day {day}");
        }
    }
}

#[test]
fn the_day_reports_all_unknowns_and_accepts_only_a_walk_without_other_effects() {
    use crate::rules::Causation;
    let mut g = Founding::starter(1).generate().unwrap();
    g.rules.daily = Some(Daily::default());
    g.rules.climate = Some(Default::default());
    g.rules.cohort_births = true;
    let mut walk = crate::generate::process("test:walk", Causation::Choice,
        vec![Effect::Step { profile: "test:step".into() }]);
    walk.period = Some(1);
    g.rules.processes.insert(walk.id.clone(), walk.clone());
    walk.id = "body:walk:with-cost".into();
    walk.effects.push(Effect::Condition { key: "test:change".into(), delta: 1 });
    g.rules.processes.insert(walk.id.clone(), walk);
    g.rules.processes.remove("ecology:sunlight");
    let why = compile::plan(&g).unwrap_err();
    for reason in ["counted births", "climate", "sunlight", "body:walk:with-cost"] {
        assert!(why.contains(reason), "{why}");
    }
    assert!(!why.contains("test:walk"), "{why}");
}

#[test]
fn real_time_hazards_obey_the_ground_period_across_settlement_cuts() {
    let f = crate::harm::hazard::fixture(1);
    assert!(f.real_time && f.daily.is_some());
    let g = f.generate().unwrap();
    let p = &g.rules.processes[crate::harm::hazard::ID];
    assert_eq!(p.period, Some(72));
    let mut whole = Simulation::new(g.clone(), Execution::Grouped).unwrap();
    let mut cut = Simulation::new(g, Execution::Individuals).unwrap();
    let initial = whole.matter();
    assert_eq!(whole.daily_refusal(), None);
    whole.advance(1440).unwrap();
    for ticks in [71, 1, 72, 1296] {
        cut.advance(ticks).unwrap();
        assert_eq!(cut.matter(), initial);
    }
    let tally = whole.daily_tally();
    assert!(tally.hits > 0 && tally.hits + tally.missed <= 20 * whole.state.sites.len() as u64);
    assert!(tally.missed > 0);
    assert_eq!(tally, cut.daily_tally());
    assert_eq!(initial, whole.matter());
    assert_eq!(whole.state_hash(), cut.state_hash());
}

#[test]
fn action_keyed_hazards_in_an_old_save_still_require_the_minute_scheduler() {
    let mut f = crate::harm::hazard::fixture(7);
    f.site_hazards = false;
    f.daily = Some(Default::default());
    let g = f.generate().unwrap();
    assert!(g.rules.site_hazards.is_none());
    let mut sim = Simulation::new(g, Execution::Grouped).unwrap();
    assert!(sim.daily_refusal().unwrap().contains("body:hazard"));
    sim.advance(1).unwrap();
    assert!(sim.settled_places().is_empty());
}
