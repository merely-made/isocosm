use super::*;

const DRAWS: u64 = 2000;
const HIDING: Daily = Daily { day: DAY, groups: 48, refuge: 2, search: 1000, rings: Vec::new() };

fn only(line: &str) -> Arc<BTreeSet<Key>> {
    Arc::new(BTreeSet::from([line.to_string()]))
}

#[test]
fn a_mixed_day_keeps_matter_under_every_draw() {
    let seed = Biology { wake: 300_000, wake_period: DAY, resting_period: DAY, seed: true, ..plant() };
    let hunted = Biology { hazard: 50_000, hazard_period: DAY, child: 3, gate: 12, birth_period: DAY, ..grazer() };
    let plan = plan(vec![seed, hunted], &[((1, 0), [1, 1]), ((1, 1), [0, 1])]);
    let routes = [route(2), route(3)];
    for key in 0..500 {
        let mut rows = [
            row(1, 0, Life::Active, 40, 520),
            row(41, 0, Life::Active, 1, 9),
            row(42, 0, Life::Dormant, 7, 70),
            row(49, 0, Life::Dead, 3, 17),
            row(52, 1, Life::Active, 12, 110),
            row(64, 1, Life::Active, 1, 1),
            row(65, 1, Life::Dead, 2, 5),
        ];
        let (tally, _) = settle(&plan, key, &routes, &mut rows);
        assert!(tally.eaten > 0 && tally.fixed > 0, "draw {key}: {tally:?}");
    }
}

#[test]
fn a_lone_seed_wakes_by_chance_and_is_never_rounded_away() {
    let seed = Biology { wake: 200_000, wake_period: DAY, seed: true, ..plant() };
    let plan = plan(vec![seed], &[]);
    let mut woke = 0;
    for key in 0..DRAWS {
        let mut rows = [row(1, 0, Life::Dormant, 1, 10)];
        settle(&plan, key, &[], &mut rows);
        let r = &rows[0];
        assert_eq!(r.dead, 0, "draw {key} killed a seed that held all it needed");
        assert!((r.count, r.matter, r.woke, r.woke_matter) == (1, 10, 0, 0) || (r.count, r.matter, r.woke, r.woke_matter) == (0, 0, 1, 10));
        woke += r.woke;
    }
    assert!((320..=480).contains(&woke), "one seed in five wakes in a day; {woke} of {DRAWS} did");
}

#[test]
fn a_lone_founder_pays_its_upkeep_and_lives() {
    let plan = plan(vec![grazer()], &[]);
    for key in 0..200 {
        let mut rows = [row(1, 0, Life::Active, 1, 10)];
        let (tally, ground) = settle(&plan, key, &[], &mut rows);
        assert_eq!((rows[0].count, rows[0].matter, rows[0].dead), (1, 7, 0), "three upkeep turns in a day");
        assert_eq!((tally.starved, ground.soil[0]), (0, 10_003));
    }
}

#[test]
fn a_founder_dies_of_what_it_lacks() {
    let plan = plan(vec![grazer()], &[]);
    let mut rows = [row(1, 0, Life::Active, 1, 3)];
    let (tally, _) = settle(&plan, 1, &[], &mut rows);
    assert_eq!((rows[0].count, rows[0].dead, tally.starved), (0, 1, 1), "upkeep took its last unit");
}

#[test]
fn a_lone_adult_meets_its_hazard_at_the_rule_rate() {
    let fed = Biology { hazard: 100_000, hazard_period: DAY, upkeep: 0, ..grazer() };
    let plan = plan(vec![fed], &[]);
    let mut died = 0;
    for key in 0..DRAWS {
        let mut rows = [row(1, 0, Life::Active, 1, 14)];
        settle(&plan, key, &[], &mut rows);
        assert_eq!(rows[0].dead_matter, 14 * rows[0].dead, "the dead keep their tissue");
        died += rows[0].dead;
    }
    assert!((150..=250).contains(&died), "one in ten dies in a day; {died} of {DRAWS} did");
}

#[test]
fn a_lone_eater_among_plenty_eats() {
    let plan = plan(vec![plant(), grazer()], &[((1, 0), [1, 0])]);
    for key in 0..200 {
        let mut rows = [row(1, 0, Life::Active, 50, 900), row(51, 1, Life::Active, 1, 10)];
        let (tally, _) = settle(&plan, key, &[], &mut rows);
        assert!(tally.eaten > 0, "draw {key}: one grazer found nothing among fifty plants");
        assert_eq!(rows[1].count, 1);
    }
}

#[test]
fn a_hiding_world_cannot_find_the_last_of_a_line_at_a_place() {
    let still = Biology { production_period: 0, upkeep: 0, child: 0, ..plant() };
    let plan = plan(vec![still, grazer()], &[((1, 0), [1, 0])]);
    for (plants, reach) in [(1, 0), (2, 0), (10, 80)] {
        let mut most = 0;
        for key in 0..200 {
            let mut rows = [row(1, 0, Life::Active, plants, plants * 10), row(101, 1, Life::Active, 60, 600)];
            let (tally, _) = settle_under(HIDING, &plan, key, &[], &mut rows);
            assert!(rows[0].count == plants && rows[0].matter >= plants * 10 - reach, "{plants} plants, draw {key}");
            most = tally.eaten.max(most);
        }
        assert_eq!(most > 0, reach > 0, "{plants} plants");
    }
}

#[test]
fn the_refuge_is_shared_by_every_body_shape_of_a_line() {
    let still = Biology { production_period: 0, upkeep: 0, child: 0, ..plant() };
    let plan = plan(vec![still.clone(), still, grazer()], &[((2, 0), [1, 0]), ((2, 1), [1, 0])]);
    let mut eaten = 0;
    for key in 0..200 {
        let mut rows = [row(1, 0, Life::Active, 2, 20), row(3, 1, Life::Active, 2, 20), row(101, 2, Life::Active, 60, 600)];
        eaten += settle_under(HIDING, &plan, key, &[], &mut rows).0.eaten;
        assert!(rows[0].matter + rows[1].matter >= 20, "two of the four stay hidden");
    }
    assert!(eaten > 0, "four of one line in two shapes hide two, not four");
}

#[test]
fn the_rules_hide_nobody_unless_the_world_says_so() {
    let still = Biology { production_period: 0, upkeep: 0, child: 0, ..plant() };
    let plan = plan(vec![still, grazer()], &[((1, 0), [1, 0])]);
    let mut rows = [row(1, 0, Life::Active, 2, 20), row(101, 1, Life::Active, 60, 600)];
    let (tally, _) = settle(&plan, 5, &[], &mut rows);
    assert_eq!((tally.eaten, rows[0].matter), (20, 0), "sixty hungry grazers finish two plants");
    assert_eq!((rows[0].count, rows[0].dead), (0, 2), "and a plant eaten whole is dead");
}

#[test]
fn a_daily_brood_spends_the_surplus_of_each_parent_and_stops_at_the_ceiling() {
    for (count, held, cap, want) in [(1, 11, 9, 0), (1, 12, 9, 1), (1, 15, 9, 1), (2, 31, 9, 3), (2, 50, 9, 6), (2, 50, 5, 3)] {
        let kind = Biology { brood: 3, breeds_below: Some(Crowd { among: only("lineage:0"), amount: cap }),
            production_period: 0, upkeep: 0, ..plant() };
        let plan = plan(vec![kind], &[]);
        let mut rows = [row(1, 0, Life::Active, count, held)];
        settle(&plan, 1, &[], &mut rows);
        assert_eq!((rows[0].young, rows[0].matter), (want, held - want * 4));
    }
}

#[test]
fn a_kind_stops_breeding_at_its_ceiling() {
    let kind = Biology { breeds_below: Some(Crowd { among: only("lineage:0"), amount: 60 }), production_period: 0, upkeep: 0, ..plant() };
    let plan = plan(vec![kind], &[]);
    let mut rows = [row(1, 0, Life::Active, 50, 1000)];
    settle(&plan, 1, &[], &mut rows);
    assert_eq!(rows[0].young, 50, "below the ceiling every parent bears at the firing");
    let mut rows = [row(1, 0, Life::Active, 60, 1200)];
    settle(&plan, 1, &[], &mut rows);
    assert_eq!(rows[0].young, 0, "at the ceiling nobody bears");
    let mut rows = [row(1, 0, Life::Active, 50, 1000), row(51, 0, Life::Active, 9, 180)];
    settle(&plan, 1, &[], &mut rows);
    assert_eq!((rows[0].young, rows[1].young), (50, 0), "the first firing carries the place past its ceiling");
}

#[test]
fn seeds_wait_while_their_place_is_crowded() {
    let gate = Some(Crowd { among: only("lineage:0"), amount: 5 });
    let seed = Biology { wake: 1_000_000, wake_period: DAY, wakes_below: gate, seed: true, production_period: 0, upkeep: 0, child: 0, ..plant() };
    let plan = plan(vec![seed], &[]);
    let mut rows = [row(1, 0, Life::Active, 5, 50), row(6, 0, Life::Dormant, 7, 70)];
    settle(&plan, 1, &[], &mut rows);
    assert_eq!(rows[1].woke, 0, "five stand awake, so the seeds wait");
    let mut rows = [row(1, 0, Life::Active, 4, 40), row(5, 0, Life::Dormant, 7, 70)];
    settle(&plan, 1, &[], &mut rows);
    assert_eq!(rows[1].woke, 7, "below the gate one firing wakes every seed it reaches");
}

#[test]
fn a_birth_that_scatters_lands_young_next_door_at_the_chance_the_place_gives() {
    let windy = BTreeMap::from([("site:wind".to_string(), 10)]);
    let plan = plan(vec![Biology { scatter: Some("site:wind".into()), ..plant() }], &[]);
    let routes = [route(7), route(9)];
    let mut rows = [row(1, 0, Life::Active, 50, 1000)];
    let (tally, _) = settle_in(&windy, Daily::default(), &plan, 3, &routes, &mut rows);
    let sown: u64 = rows[0].sown.iter().map(|(_, young)| young).sum();
    assert_eq!((rows[0].young, sown, tally.sown), (50, 5, 5), "a tenth of fifty young is scattered");
    assert!(rows[0].sown.iter().all(|(to, young)| [7, 9].contains(to) && (2..=3).contains(young)), "the routes tie: {:?}", rows[0].sown);
    let mut sown = 0;
    for key in 0..DRAWS {
        let mut rows = [row(1, 0, Life::Active, 1, 20)];
        settle_in(&windy, Daily::default(), &plan, key, &routes, &mut rows);
        assert_eq!(rows[0].young, 1);
        sown += rows[0].sown.iter().map(|(_, young)| young).sum::<u64>();
    }
    assert!((150..=250).contains(&sown), "one lone seedling in ten lands next door; {sown} of {DRAWS} did");
    for (conditions, routes, kind) in [(&windy, &[][..], plan.forms[0].clone()), (&CALM, &routes[..], plan.forms[0].clone()), (&windy, &routes[..], plant())] {
        let plan = self::plan(vec![kind], &[]);
        let mut rows = [row(1, 0, Life::Active, 50, 1000)];
        settle_in(conditions, Daily::default(), &plan, 3, routes, &mut rows);
        assert!(rows[0].sown.is_empty(), "no way out, still air or a birth that does not scatter keeps the young");
    }
}

#[test]
fn a_late_arrival_is_stepped_only_for_the_time_it_stood_there() {
    let plan = plan(vec![grazer()], &[]);
    let mut rows = [row(1, 0, Life::Active, 1, 10), Row { from: NOW - 480, ..row(2, 0, Life::Active, 1, 10) }, Row { from: NOW, ..row(3, 0, Life::Active, 1, 10) }];
    settle(&plan, 1, &[], &mut rows);
    let held: Vec<u64> = rows.iter().map(|r| r.matter).collect();
    assert_eq!(held, [7, 9, 10], "upkeep every eight hours: three turns in a day, one in eight hours, none on arrival");
}

fn walker() -> Biology {
    Biology { lineage: "lineage:2".into(), line: 2, tissue: "matter:2-0".into(), held: 10, decides: 360, ..Biology::default() }
}

fn moody(r: Row) -> Row {
    Row { mood: Mood { base: 0, below: Arc::from(vec![(10, -10)]) }, ..r }
}

fn crossers(first: Id, members: u64, born: Tick, pace: Tick, travel: Tick) -> u64 {
    let due = |t: Tick| travel <= 1 || (t > born && (t - born).is_multiple_of(travel));
    (first..first + members).filter(|id| (NOW - DAY + 1..=NOW).any(|t| (t + id) % pace == 0 && due(t))).count() as u64
}

#[test]
fn a_member_in_a_low_mood_crosses_on_its_own_turn_by_a_route_that_is_due() {
    let moving = Plan { motive: Some(0), ..plan(vec![walker()], &[]) };
    let routes = [route(4)];
    let mut rows = [moody(row(1, 0, Life::Active, 1, 5))];
    let (tally, _) = settle(&moving, 1, &routes, &mut rows);
    assert_eq!((tally.moved, rows[0].count, rows[0].left.clone()), (1, 0, vec![(4, 1, 5)]), "it arrives with what it holds");
    let mut rows = [moody(row(1, 0, Life::Active, 1, 12))];
    assert_eq!(settle(&moving, 1, &routes, &mut rows).0.moved, 0, "a member holding its ten is content");
    let mut rows = [row(1, 0, Life::Active, 1, 5)];
    assert_eq!(settle(&moving, 1, &routes, &mut rows).0.moved, 0, "no need presses a body the rules give none");
    let mut rows = [moody(row(1, 0, Life::Active, 1, 5))];
    assert_eq!(settle(&plan(vec![walker()], &[]), 1, &routes, &mut rows).0.moved, 0, "rules without moves move nobody");
    let mut rows = [moody(row(1, 0, Life::Active, 1, 5))];
    assert_eq!(settle(&moving, 1, &[], &mut rows).0.moved, 0, "a place with no way out keeps its members");
    let slow = Plan { motive: Some(0), ..plan(vec![Biology { decides: 2 * DAY, ..walker() }], &[]) };
    for (first, turn) in [(1, 1), (DAY + 1, 0)] {
        let mut rows = [moody(row(first, 0, Life::Active, 1, 5))];
        assert_eq!(settle(&slow, 1, &routes, &mut rows).0.moved, turn, "identity {first}");
    }
    for (born, travel, members) in [(0, 7, 400), (3, 7, 400), (NOW - 100, 3, 50), (0, 4, 1), (0, 1, 1000)] {
        let far = [crate::schema::Route { travel, ..route(4) }];
        let mut rows = [Row { born, ..moody(row(20, 0, Life::Active, members, members * 5)) }];
        let (tally, _) = settle(&moving, 1, &far, &mut rows);
        assert_eq!(tally.moved, crossers(20, members, born, 360, travel), "born {born}, travel {travel}, {members} members");
    }
}

#[test]
fn a_member_s_upkeep_falls_on_its_own_clock_before_or_after_its_turn() {
    let kind = Biology { decides: 2 * DAY, upkeep: 2, upkeep_period: DAY, ..walker() };
    let moving = Plan { motive: Some(0), ..plan(vec![kind], &[]) };
    let routes = [route(4)];
    for first in [1, 400, 900, 1300, 1400] {
        for born in [0, 100, 500, 1000, 1439, NOW - 700] {
            let mut rows = [Row { born, ..moody(row(first, 0, Life::Active, 1, 10)) }];
            let (tally, _) = settle(&moving, 1, &routes, &mut rows);
            let turn = (NOW - DAY + 1..=NOW).find(|t| (t + first) % (2 * DAY) == 0).expect("a turn this day");
            let paid = |by: Tick| (NOW - DAY + 1..=by).filter(|&t| t > born && (t - born) % DAY == 0).count() as u64 * 2;
            let held = rows[0].matter + rows[0].gone().1;
            assert_eq!((tally.moved, held), (u64::from(paid(turn) > 0), 10 - paid(NOW)), "identity {first}, born {born}");
        }
    }
}

#[test]
fn tied_routes_share_a_crowd_and_an_eater_crosses_only_when_its_turn_found_nothing() {
    let moving = Plan { motive: Some(0), ..plan(vec![walker()], &[]) };
    let routes = [route(4), route(6), route(8)];
    let mut rows = [moody(row(1, 0, Life::Active, 999, 999 * 5))];
    let (tally, _) = settle(&moving, 1, &routes, &mut rows);
    assert_eq!((tally.moved, rows[0].gone()), (999, (999, 999 * 5)));
    assert!(rows[0].left.iter().all(|(_, members, _)| (283..=383).contains(members)), "three tied routes: {:?}", rows[0].left);
    let fed = Plan { motive: Some(0), ..plan(vec![plant(), grazer()], &[((1, 0), [1, 0])]) };
    let mut rows = [row(1, 0, Life::Active, 100, 2000), moody(row(200, 1, Life::Active, 30, 150))];
    assert_eq!(settle(&fed, 1, &routes, &mut rows).0.moved, 0);
    let bare = Plan { motive: Some(0), ..plan(vec![plant(), grazer()], &[((1, 0), [1, 0])]) };
    let mut rows = [moody(row(200, 1, Life::Active, 30, 150))];
    assert_eq!(settle(&bare, 1, &routes, &mut rows).0.moved, 30);
}

#[test]
fn a_body_clock_counts_the_minute_scheduler_s_firings() {
    let plan = plan(vec![], &[]);
    let place = Place { plan: &plan, rules: rules(), daily: &Daily::default(), key: 0, from: NOW - DAY, now: NOW, habitable: true, conditions: &CALM, routes: &[], ways: &[], seed: 0, credit: 0, around: None, lit: &[] };
    let by_minute = |from: Tick, now: Tick, born: Tick, every: Tick| {
        (from + 1..=now).filter(|&t| if every == 1 { true } else { t > born && (t - born).is_multiple_of(every) }).count() as u64
    };
    for (born, every) in [(0, 1), (0, 7), (5, 7), (NOW - 100, 30), (NOW - DAY, 1440), (NOW - DAY + 1, 1440), (NOW + 5, 3), (17, 2880)] {
        assert_eq!(firings(NOW - DAY, NOW, born, every), by_minute(NOW - DAY, NOW, born, every), "born {born}, every {every}");
        for cut in [NOW - DAY, NOW - 1000, NOW - 719, NOW - 1, NOW] {
            let parts = firings(NOW - DAY, cut, born, every) + firings(cut, NOW, born, every);
            assert_eq!(parts, firings(NOW - DAY, NOW, born, every), "born {born}, every {every}, cut {cut}");
        }
    }
    for every in [1, 3, 72, 1440, 5000] {
        let by_minute = (NOW - DAY + 1..=NOW).filter(|t| t % every == 0).count() as u64;
        assert_eq!(place.fired(every), by_minute, "every {every}");
    }
}

#[test]
fn a_bite_takes_one_part_and_a_fed_eater_stops() {
    let prey = Biology { production_period: 0, birth_period: 0, ..plant() };
    let plan = plan(vec![prey, grazer()], &[((1, 0), [1, 0])]);
    let rows = || [row(1, 0, Life::Active, 40, 400), row(41, 1, Life::Active, 1, 10), row(42, 1, Life::Active, 1, 16), row(43, 1, Life::Active, 1, 20)];
    for key in 0..50 {
        let mut small = rows();
        let (tally, _) = settle(&plan, key, &[], &mut small);
        assert_eq!((small[1].matter, small[2].matter, small[3].matter, tally.eaten), (13, 14, 17, 7), "draw {key}");
        let mut large = rows();
        large[0].bite = [3, 10];
        let (tally, _) = settle(&plan, key, &[], &mut large);
        assert_eq!((large[1].matter, large[2].matter, large[3].matter, tally.eaten), (15, 15, 17, 10), "draw {key}");
    }
}

#[test]
fn a_canopy_fixes_on_the_turns_the_minute_scheduler_would() {
    let plan = plan(vec![], &[]);
    let place = Place { plan: &plan, rules: rules(), daily: &Daily::default(), key: 0, from: NOW - DAY, now: NOW, habitable: true, conditions: &CALM, routes: &[], ways: &[], seed: 0, credit: 0, around: None, lit: &[] };
    for (projected, budget, full) in [(true, 4u32, 256u64), (false, 5, 5)] {
        for (born, every) in [(0, 576), (0, 1), (391, 576), (NOW - 700, 96), (NOW + 5, 3)] {
            for lit in [0, 1, 3, 64, 192, 256, 300] {
                let due = |turn: Tick| match projected {
                    true => crate::trophic::canopy_light::due(lit, budget, turn),
                    false => crate::trophic::fixes_this_turn(lit, budget, turn),
                };
                let by_minute =
                    (NOW - DAY + 1..=NOW).filter(|&t| every == 1 || (t > born && (t - born) % every == 0)).filter(|&t| due(t / every)).count() as u64;
                let u = Uptake { fixing: (lit.min(full), full), canopy: Some((projected, budget)), ..Uptake::default() };
                let mut r = row(1, 0, Life::Active, 3, 30);
                r.born = born;
                assert_eq!(place.fixing(&u, every, &r), 3 * by_minute, "lit {lit} of {full}, born {born}, every {every}");
            }
        }
    }
    let u = Uptake { fixing: (64, 256), canopy: Some((true, 4)), ..Uptake::default() };
    let mut r = row(1, 0, Life::Active, 5, 48);
    r.lit = Some(Canopy::known((0..=10).map(|held| if held == 10 { 256 } else { 0 })));
    assert_eq!(place.fixing(&u, 360, &r), 3 * firings(NOW - DAY, NOW, 0, 360));
    let plain = Uptake { fixing: (1, 1), ..Uptake::default() };
    assert_eq!(place.fixing(&plain, 360, &r), 5 * firings(NOW - DAY, NOW, 0, 360));
}

#[test]
fn a_plant_followed_through_its_day_grows_as_the_minute_scheduler_would() {
    let curve: Vec<u64> = (0..=40u64).map(|held| [0, 48, 64, 192][usize::from(held > 5) + usize::from(held > 9) + usize::from(held > 14)]).collect();
    let cases = [(0, 576, 1440, 2, 10), (391, 576, 1440, 2, 10), (NOW - 700, 96, 240, 1, 7), (5, 360, 360, 1, 12), (17, 576, 720, 3, 6), (0, 576, 1440, 2, 2)];
    for (born, every, upkeep_period, upkeep, holds) in cases {
        let production = Uptake { light: 1, cost: [1, 2, 0, 0], fixing: (64, 256), full: 256, canopy: Some((true, 4)) };
        let plan = plan(vec![Biology { production_period: every, upkeep_period, upkeep, production, ..plant() }], &[]);
        let place = Place { plan: &plan, rules: rules(), daily: &Daily::default(), key: 0, from: NOW - DAY, now: NOW, habitable: true, conditions: &CALM, routes: &[], ways: &[], seed: 0, credit: 0, around: None, lit: &[] };
        let mut r = row(1, 0, Life::Active, 3, 3 * holds);
        (r.born, r.lit) = (born, Some(Canopy::known(curve.iter().copied())));
        let (mut level, mut acts) = (holds, 0u64);
        for t in (NOW - DAY + 1..=NOW).filter(|&t| t > born) {
            if level == 0 {
                break;
            }
            if (t - born) % every == 0 && crate::trophic::canopy_light::due(curve[level.min(40) as usize], 4, t / every) {
                (level, acts) = (level + 3, acts + 1);
            }
            if (t - born) % upkeep_period == 0 {
                level -= upkeep.min(level);
            }
        }
        assert_eq!(place.grows(&plan.forms[0], &r, 0), 3 * acts, "born {born}, every {every}, upkeep {upkeep} per {upkeep_period}, holding {holds}");
    }
}

#[test]
fn a_member_alone_takes_the_road_the_schedulers_tie_draws_it() {
    let moving = Plan { motive: Some(0), ..plan(vec![walker()], &[]) };
    let ways: Vec<Way> = [4, 6, 9].iter().enumerate().map(|(side, to)| Way { name: format!("move:side-{side}"), to: *to, every: 1 }).collect();
    let names: Vec<Key> = ways.iter().map(|w| w.name.clone()).collect();
    let set = u64::from_str_radix(&crate::digest(&names)[..16], 16).unwrap();
    let mut taken = BTreeSet::new();
    for first in 1..=60 {
        let mut rows = [moody(row(first, 0, Life::Active, 1, 5))];
        let place = Place { plan: &moving, rules: rules(), daily: &Daily::default(), key: first, from: NOW - DAY, now: NOW, habitable: true, conditions: &CALM, routes: &[], ways: &ways, seed: 77, credit: 0, around: None, lit: &[] };
        let (mut ground, mut tally, mut room) = (ground(), Tally::default(), u64::MAX);
        place.settle(&mut ground, &mut rows, &mut room, &mut tally).unwrap();
        let turn = (NOW - DAY + 1..=NOW).find(|t| (t + first) % walker().decides == 0).unwrap();
        let road = ways[(crate::draw(77, "directing:movement-tie", &[first, turn, set]) % 3) as usize].to;
        assert_eq!(rows[0].left, vec![(road, 1, 5)], "identity {first}");
        taken.insert(road);
    }
    assert_eq!(taken.len(), 3, "the tie sends members down every road");
    let plain = Rules { directing: None, ..rules().clone() };
    let mut rows = [moody(row(1, 0, Life::Active, 3, 15))];
    let place = Place { plan: &moving, rules: &plain, daily: &Daily::default(), key: 0, from: NOW - DAY, now: NOW, habitable: true, conditions: &CALM, routes: &[], ways: &ways, seed: 77, credit: 0, around: None, lit: &[] };
    let (mut ground, mut tally, mut room) = (ground(), Tally::default(), u64::MAX);
    place.settle(&mut ground, &mut rows, &mut room, &mut tally).unwrap();
    assert_eq!(rows[0].left.iter().map(|(to, n, _)| (*to, *n)).collect::<Vec<_>>(), vec![(4, 3)]);
}

#[test]
fn a_group_takes_the_due_road_its_line_has_learned_to_favour() {
    let moving = Plan { motive: Some(0), ..plan(vec![walker()], &[]) };
    let ways: Vec<Way> = [4, 6, 9].iter().enumerate().map(|(side, to)| Way { name: format!("move:side-{side}"), to: *to, every: 1 }).collect();
    let went = |knows: &[(&str, i64)]| -> BTreeSet<Id> {
        let mut taken = BTreeSet::new();
        for first in (1..=2000).step_by(100) {
            let mut mover = moody(row(first, 0, Life::Active, 90, 450));
            mover.knows = knows.iter().map(|(name, weight)| ((*name).to_string(), *weight)).collect();
            let mut rows = [mover];
            let place = Place { plan: &moving, rules: rules(), daily: &Daily::default(), key: first, from: NOW - DAY, now: NOW, habitable: true, conditions: &CALM, routes: &[], ways: &ways, seed: 77, credit: 0, around: None, lit: &[] };
            let (mut ground, mut tally, mut room) = (ground(), Tally::default(), u64::MAX);
            place.settle(&mut ground, &mut rows, &mut room, &mut tally).unwrap();
            assert_eq!(rows[0].gone().0, 90, "knowing a road changes where they go and not whether");
            taken.extend(rows[0].left.iter().map(|(to, ..)| *to));
        }
        taken
    };
    assert_eq!(went(&[]), BTreeSet::from([4, 6, 9]));
    assert_eq!(went(&[("move:side-1", 5)]), BTreeSet::from([6]));
    assert_eq!(went(&[("move:side-1", -5)]), BTreeSet::from([4, 9]), "a road that went badly is left alone");
    assert_eq!(went(&[("move:side-0", 5), ("move:side-2", 5)]), BTreeSet::from([4, 9]), "even weights fall to the tie");
    assert_eq!(went(&[("ecology:feed-1", 5)]), BTreeSet::from([4, 6, 9]));
}

#[test]
fn a_settled_place_uses_the_same_rule_after_narrowing_its_roads() {
    use crate::directing::movement::{Clause, Input, MovementRule, Roads, Step, To};
    let moving = Plan { motive: Some(0), ..plan(vec![walker()], &[]) };
    let routes = [route(4), route(6)];
    let options = vec![Step::new(To::Stay),
        Step::new(To::Road { process:"move:side-0".into(), site:4 }).read(Input::Food,0),
        Step::new(To::Road { process:"move:side-1".into(), site:6 }).read(Input::Food,1)];
    for prefer in [Input::Food,Input::Stay] {
        let rule = MovementRule::written(&Default::default(), &[Clause{prefer,when:None,weight:120}]).unwrap();
        let mut rows = [moody(row(1,0,Life::Active,300,1500))];
        rows[0].movement=Some(Roads{rule,choices:options.clone()});
        settle(&moving,1,&routes,&mut rows);
        if prefer==Input::Stay {assert_eq!(rows[0].count,300);}
        else {assert_eq!(rows[0].left,vec![(6,300,1500)]);}
    }
}
