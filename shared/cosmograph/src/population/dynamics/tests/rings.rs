use super::*;
use crate::schema::Learned;

fn ringed(day: Tick, rings: &[(u32, Tick)]) -> Daily {
    Daily { day, groups: 48, refuge: 0, search: 0, rings: rings.iter().map(|&(hops, step)| Ring { hops, step }).collect() }
}

fn living(sim: &Simulation, at: impl Fn(Id) -> bool) -> (Id, Id) {
    let found = sim.state.population.groups.iter().find_map(|(first, g)| {
        let e = &g.entity;
        let site = e.resident_site().filter(|site| at(*site))?;
        let lives = e.alive && e.kingdom != "kingdom:world" && !crate::directing::is_participant(e) && !sim.genesis.rules.dormant(e);
        lives.then_some((*first, site))
    });
    found.expect("a living body in such a place")
}

fn tiers(sim: &Simulation, tier: SiteTier) -> BTreeSet<Id> {
    sim.state.sites.keys().copied().filter(|site| sim.site_tier(*site) == Some(tier)).collect()
}

fn following(daily: Daily) -> (Simulation, Id, Id) {
    let mut sim = starter(1403, daily);
    sim.advance(5).unwrap();
    let (first, site) = living(&sim, |_| true);
    sim.inspect(first).unwrap();
    (sim, first, site)
}

#[test]
fn the_places_round_a_followed_one_settle_by_the_ring_and_the_rest_by_the_day() {
    let (mut sim, _, site) = following(ringed(240, &[(1, 20), (2, 60)]));
    let held = sim.matter();
    sim.advance(1).unwrap();
    let near: BTreeSet<Id> = sim.state.sites[&site].routes.iter().map(|r| r.to).filter(|to| *to != site).collect();
    assert_eq!(sim.site_tier(site), Some(SiteTier::Minute));
    assert_eq!(tiers(&sim, SiteTier::Ring(0)), near, "the first ring is the places one road away");
    let (outer, rest) = (tiers(&sim, SiteTier::Ring(1)), tiers(&sim, SiteTier::Day));
    assert!(!outer.is_empty() && !rest.is_empty());
    assert_eq!(sim.site_tier(Id::MAX), None);
    sim.advance(74).unwrap();
    let began = sim.genesis.started;
    assert_eq!(sim.state.tick, began + 80);
    let until = |sim: &Simulation, places: &BTreeSet<Id>| -> BTreeSet<Option<Tick>> {
        places.iter().map(|site| sim.state.through.get(site).copied()).collect()
    };
    assert_eq!(until(&sim, &near), BTreeSet::from([Some(began + 80)]));
    assert_eq!(until(&sim, &outer), BTreeSet::from([Some(began + 60)]));
    assert_eq!(until(&sim, &rest), BTreeSet::from([None]));
    assert_eq!(sim.matter(), held);
    sim.advance(160).unwrap();
    assert!(sim.state.through.is_empty(), "the day brings every place level");
    assert_eq!((sim.matter(), sim.daily_tally().days), (held, 1));
}

#[test]
fn a_ringed_world_does_not_depend_on_the_clocks_cut_or_the_mode() {
    let daily = || ringed(240, &[(1, 20), (2, 60)]);
    let run = |cuts: &[Tick]| {
        let (mut sim, ..) = following(daily());
        for ticks in cuts {
            sim.advance(*ticks).unwrap();
        }
        (sim.state.tick, sim.state_hash(), sim.daily_tally())
    };
    let whole = run(&[300]);
    assert_eq!(run(&[7, 8, 1, 59, 20, 5, 135, 65]), whole);
    let mut founding = Founding::starter(1403);
    founding.daily = Some(daily());
    founding.real_time = true;
    let mut each = Simulation::new(founding.generate().unwrap(), Execution::Individuals).unwrap();
    each.advance(5).unwrap();
    let (first, _) = living(&each, |_| true);
    each.inspect(first).unwrap();
    each.advance(300).unwrap();
    assert_eq!(each.state_hash(), whole.1);
}

#[test]
fn a_ringed_place_that_wakes_settles_only_the_minutes_since_its_last_step() {
    let (mut sim, ..) = following(ringed(240, &[(2, 60)]));
    sim.advance(85).unwrap();
    let ring = tiers(&sim, SiteTier::Ring(0));
    let (next, there) = living(&sim, |site| ring.contains(&site));
    assert_eq!(sim.state.through[&there], sim.genesis.started + 60);
    let held = sim.matter();
    sim.inspect(next).unwrap();
    sim.advance(1).unwrap();
    assert_eq!(sim.site_tier(there), Some(SiteTier::Minute));
    assert!(!sim.state.through.contains_key(&there), "a woken place keeps no step of its own");
    assert_eq!(sim.matter(), held);
    let own = &sim.state.population.groups[&next];
    assert!(own.count == 1 && own.pool.is_empty());
}

#[test]
fn a_place_left_behind_settles_again_at_the_next_ring_step() {
    let (mut sim, first, site) = following(ringed(1440, &[(1, 60)]));
    sim.advance(60).unwrap();
    assert_eq!(sim.site_tier(site), Some(SiteTier::Minute));
    sim.release(first);
    let held = sim.matter();
    sim.advance(115).unwrap();
    assert!(sim.state.settled.contains(&site), "it waits for the next hour and not the next day");
    assert_eq!(sim.state.through.get(&site), Some(&(sim.genesis.started + 120)));
    assert_eq!(sim.matter(), held);
}

#[test]
fn a_rolled_back_ring_step_leaves_nothing_behind() {
    let (mut sim, ..) = following(ringed(240, &[(2, 60)]));
    sim.advance(70).unwrap();
    let before = (sim.state_hash(), sim.state.through.clone());
    let outer = sim.begin();
    sim.advance(120).unwrap();
    assert_ne!(sim.state.through, before.1);
    sim.finish(outer, false);
    assert_eq!((sim.state_hash(), sim.state.through.clone()), before);
    sim.advance(120).unwrap();
    let (mut fresh, ..) = following(ringed(240, &[(2, 60)]));
    fresh.advance(190).unwrap();
    assert_eq!(sim.state_hash(), fresh.state_hash());
}

#[test]
fn rings_reach_outward_and_step_no_faster() {
    assert!(ringed(1440, &[]).validate().is_ok() && Daily::default().validate().is_ok());
    assert!(ringed(1440, &[(1, 60), (3, 240)]).validate().is_ok());
    for wrong in [&[(0, 60)][..], &[(1, 0)], &[(1, 7)], &[(2, 60), (2, 120)], &[(1, 120), (2, 60)]] {
        assert!(ringed(1440, wrong).validate().is_err(), "{wrong:?}");
    }
}

#[test]
fn bands_hold_every_member_and_drift_without_jumping() {
    let (mut sim, ..) = following(ringed(240, &[(2, 60)]));
    sim.advance(100).unwrap();
    let site = living(&sim, |site| sim.site_tier(site) == Some(SiteTier::Ring(0))).1;
    let before = sim.state_hash();
    let bands = sim.bands(site).unwrap();
    let visible = BTreeSet::from([site]);
    assert_eq!(sim.bands_in(&visible).unwrap(), BTreeMap::from([(site, bands.clone())]));
    assert_eq!(sim.state_hash(), before);
    for (id, tier) in sim.site_tiers() {
        assert_eq!(Some(tier), sim.site_tier(id));
    }
    let count: u64 = sim.state.population.groups.values()
        .filter(|g| g.entity.resident_site() == Some(site) && g.entity.kingdom != "kingdom:world")
        .map(|g| g.count)
        .sum();
    assert_eq!(bands.iter().map(|b| b.count).sum::<u64>(), count);
    assert!(bands.iter().all(|b| (1..=8).contains(&b.count)));
    assert!(bands.windows(2).all(|w| w[0].first + w[0].count <= w[1].first));
    sim.advance(1).unwrap();
    let later: BTreeMap<Id, Band> = sim.bands(site).unwrap().into_iter().map(|b| (b.first, b)).collect();
    for was in &bands {
        let Some(now) = later.get(&was.first).filter(|now| now.doing == was.doing) else { continue };
        let apart = (0..2).map(|k| was.at[k].abs_diff(now.at[k])).max().unwrap();
        assert!(apart < 100, "a band crosses less than a six-hundredth of the site in a minute: {was:?} {now:?}");
    }
    let mut unread = starter(1403, ringed(240, &[(2, 60)]));
    unread.advance(5).unwrap();
    let id = living(&unread, |_| true).0;
    unread.inspect(id).unwrap();
    unread.advance(100).unwrap();
    assert_eq!(unread.state_hash(), before, "reading bands changes nothing");
}

#[test]
fn a_settled_group_reads_the_roads_its_line_has_learned() {
    let mut sim = starter(1403, ringed(240, &[]));
    sim.advance(5).unwrap();
    let plan = compile::plan(&sim.genesis).unwrap();
    let road = plan.moves[1].name().clone();
    let lines: BTreeSet<Key> = sim.state.lineages.iter().filter(|(_, l)| l.policy.is_some()).map(|(k, _)| k.clone()).collect();
    let (first, site) = {
        let found = sim.state.population.groups.iter().find(|(_, g)| {
            let e = &g.entity;
            e.alive && lines.contains(&e.lineage) && !sim.genesis.rules.dormant(e) && e.resident_site().is_some()
        });
        let (first, g) = found.expect("a line with a policy");
        (*first, g.entity.place)
    };
    let mut taught = (*sim.state.population.groups[&first].entity).clone();
    let now = sim.state.tick;
    taught.learned = Some(Learned { settled: now, acts: BTreeMap::from([(road.clone(), 900)]), ..Learned::default() });
    sim.state.population.groups.get_mut(&first).unwrap().entity = Arc::new(taught);
    let read = |sim: &Simulation| {
        let mut plan = compile::plan(&sim.genesis).unwrap();
        let rows = rows::read(sim, &mut plan, &mut HashMap::new(), &rows::residents(sim)[&site], &NOWHERE, now).unwrap();
        rows.into_iter().find(|r| r.first == first).unwrap().knows
    };
    let knows = read(&sim);
    assert!(knows.iter().any(|(name, weight)| *name == road && *weight > 0), "{knows:?}");
    let line = sim.state.population.groups[&first].entity.lineage.clone();
    sim.state.lineages.get_mut(&line).unwrap().policy = None;
    assert!(read(&sim).is_empty(), "a line with no policy chooses as before");
}

#[test]
fn a_band_wakes_near_the_group_shown_before_following_and_settles_again() {
    use crate::spatial::embodiment;
    let mut founding = Founding::starter(3);
    founding.daily = Some(Default::default());
    founding.real_time = true;
    let mut g = founding.generate().unwrap();
    embodiment::declare_site(&mut g).unwrap();
    g.rules.spatial_templates.as_mut().unwrap().version = embodiment::RETRY_STANDS;
    let window = g.rules.spatial_templates.as_ref().unwrap().window.clone();
    let mut sim = Simulation::new(g, Execution::Grouped).unwrap();
    let held = sim.matter();
    sim.advance(1).unwrap();
    let (first, _) = living(&sim, |_| true);
    sim.inspect(first).unwrap();
    sim.advance(59).unwrap();
    let (next, site) = living(&sim, |s| sim.site_tier(s) == Some(SiteTier::Ring(0)));
    let bands = sim.bands(site).unwrap();
    let before = sim.state_hash();
    assert_eq!(sim.bands_in(&BTreeSet::from([site])).unwrap()[&site], bands);
    assert_eq!(before, sim.state_hash());
    sim.inspect(next).unwrap();
    sim.release_watched().unwrap();
    assert_eq!(sim.site_tier(site), Some(SiteTier::Minute));
    let mut supported = 0;
    for b in &bands {
        let anchor = [0,1].map(|k| window.min[k] + (window.max[k] - window.min[k]) * i64::from(b.at[k]) / 65536);
        for id in b.first..b.first+b.count {
            let e = sim.state.population.get(id).unwrap();
            assert_eq!(e.resident_site(), Some(site));
            assert_eq!(e.lineage, b.lineage);
            if let Some(standing) = sim.state.spatial_poses.get(&id) {
                assert_eq!(standing.site, site);
                assert!(e.patch.is_some());
                let near = (0..2).all(|k| standing.pose.at[k*2].abs_diff(anchor[k]) <= embodiment::SEARCH_REACH as u64);
                supported += usize::from(near);
            }
        }
    }
    assert!(supported > 0, "no member stood at a band's position");
    let stands = sim.occupied_stands().unwrap();
    let id = stands.iter().find(|(_, s, _)| *s == site).unwrap().0;
    let known = crate::directing::readings::View { things: [(id, 1)].into(), ..Default::default() };
    let placed = sim.residents_at(site, &known);
    assert_eq!((placed.placed, placed.unplaced), (1, 0));
    assert_eq!(sim.residents_at(site, &Default::default()), Default::default());
    let before = sim.state_hash();
    sim.retry_stands(&stands, sim.state.tick).unwrap();
    assert_eq!(before, sim.state_hash());
    sim.state.spatial_poses.remove(&id);
    sim.state.population.lift(id).unwrap().patch = None;
    let missing = sim.residents_at(site, &known);
    assert_eq!((missing.placed, missing.unplaced), (0, 1));
    sim.retry_stands(&stands, sim.state.tick).unwrap();
    assert_eq!(sim.state.spatial_poses[&id].site, site);
    assert_eq!(sim.matter(), held);
    sim.release(next);
    sim.advance(60).unwrap();
    assert!(sim.settled_places().contains(&site));
    assert_eq!(sim.matter(), held);
}

#[test]
fn the_same_due_turn_sends_members_down_the_same_roads_in_all_three_tiers() {
    cross_tiers(false);
}

#[test]
fn meals_and_roads_due_together_on_the_two_background_clocks() {
    cross_tiers(true);
}

fn cross_tiers(meals: bool) {
    use crate::directing::movement::{Clause, Input, MovementRule, Settings};
    use crate::rules::Query;
    let mut travelled = BTreeSet::new();
    for seed in [0, 1, 3, 42, 1403, 2026] {
        let mut f = Founding::starter(seed);
        f.daily = Some(ringed(2, &[(1, 1)]));
        let mut g = f.generate().unwrap();
        let settings = Settings::default();
        g.rules.directing.as_mut().unwrap().movement = Some(settings.clone());
        for process in g.rules.processes.values_mut() {
            if !meals && process.id.starts_with("ecology:feed-") {
                process.period = Some(g.started + 2);
            }
            for query in &mut process.requires {
                if let Query::MigrationMotive { amount } = query {
                    *amount = 1000;
                }
            }
        }
        for site in g.sites.values_mut() {
            for route in &mut site.routes { route.travel = 1; }
        }
        let roads = MovementRule::written(&settings, &[Clause { when: None, prefer: Input::Stay, weight: -120 }]).unwrap();
        for line in g.lineages.values_mut().filter(|l| l.decides.is_some()) {
            line.movement = Some(roads.clone());
            line.policy = None;
            line.decides = Some(1);
        }
        let mut by_place: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
        for (&id, group) in &g.population.groups {
            let body = &group.entity;
            if body.alive && body.method == Method::Deliberative && !g.rules.dormant(body) {
                by_place.entry(body.place).or_default().extend(id..id + group.count);
            }
        }
        let (&home, ids) = by_place.iter().filter(|(site, _)| {
            g.sites[site].routes.iter().any(|r| by_place.contains_key(&r.to))
        }).max_by_key(|(_, members)| members.len()).unwrap();
        let near = g.sites[&home].routes.iter().find_map(|r| by_place.get(&r.to)).unwrap()[0];
        let remembered = ids[0];
        let across = |tier| {
            let mut source = g.clone();
            if tier == SiteTier::Day {
                source.rules.daily = Some(ringed(1, &[]));
            }
            let mut run = crate::Session::new(source, Execution::Grouped).unwrap();
            let id = run.command(crate::Command::Join).unwrap();
            let host = id.strip_prefix("participant:").unwrap().parse().unwrap();
            let looked = match tier {
                SiteTier::Minute => Some(home),
                SiteTier::Ring(_) => Some(run.sim.state.population.get(near).unwrap().place),
                SiteTier::Day => None,
            };
            run.attach_window(host, "vtt".into(), crate::attention::WindowAttention {
                examined: looked.map(crate::attention::Region::Site), ..Default::default()
            }).unwrap();
            let mut sim = run.sim;
            assert_eq!(sim.daily_refusal(), None);
            if meals && tier == SiteTier::Minute {
                let pressed = ids.iter().filter(|&&id| !sim.minded(id).1.is_empty()).count();
                eprintln!("seed {seed}: {pressed} of {} with a pressing need before the turn", ids.len());
            }
            let mut child = sim.state.population.get(remembered).unwrap().clone();
            sim.inherit_movement(&mut child, remembered);
            let history = child.movement.unwrap();
            sim.state.population.lift(remembered).unwrap().movement = Some(history.clone());
            let matter = sim.matter();
            let born = sim.state.population.get(remembered).unwrap().born;
            sim.advance(1).unwrap();
            assert_eq!(sim.matter(), matter);
            let member = sim.state.population.get(remembered).unwrap();
            assert_eq!(member.born, born);
            assert_eq!(member.movement.as_ref(), Some(&history));
            assert!(ids[1..].iter().all(|&id| sim.state.population.get(id).unwrap().movement.is_none()));
            assert_eq!(sim.site_tier(home), Some(tier), "seed {seed}: {:?}", sim.daily_unread());
            let mut counts = BTreeMap::<Id, usize>::new();
            for &id in ids {
                let e = sim.state.population.get(id).unwrap();
                let destination = e.journey.as_ref().map_or(e.place, |j| j.to);
                *counts.entry(destination).or_default() += 1;
            }
            counts
        };
        let minute = across(SiteTier::Minute);
        let ring = across(SiteTier::Ring(0));
        let day = across(SiteTier::Day);
        eprintln!("movement {seed} at {home}, meals due {meals}: minute {minute:?}, ring {ring:?}, day {day:?}");
        assert_eq!(ring, day, "{seed}");
        if !meals {
            assert_eq!(minute, day, "{seed}");
        }
        travelled.extend(day.keys().copied().filter(|s| *s != home));
    }
    assert!(travelled.len() >= 2);
}
