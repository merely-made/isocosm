use cosmograph::spatial::{Pose, embodiment as body};
use cosmograph_overlay::mesocosm::{MesocosmIntent, Nudge, NudgeMeaning, NudgeTarget};
use cosmograph_overlay::{EntityHandle, PlaceHandle};
use std::collections::{BTreeMap, BTreeSet};
use isometer_space::places::Places;
use mesocosm_runtime::{Founded, Runtime};

fn ordinary(seed: u64, sea_height: i64, proportions: bool) -> Runtime {
    placed_world(seed, proportions, |grid| {
        grid.sea = cosmograph::map::Sea::Height { sea_height };
    })
}

fn placed_world(seed: u64, proportions: bool, terrain: impl FnOnce(&mut cosmograph::map::Grid)) -> Runtime {
    let mut founded = Founded::generated(seed, 60).unwrap();
    let mut domain = founded.genesis.founding.clone().unwrap();
    let Some(cosmograph::map::Layout::Grid(grid)) = &mut domain.map else {
        panic!("the walking fixture needs a terrain grid")
    };
    terrain(grid);
    domain.ecology_rates = cosmograph::ecology::Rates::A1;
    let b = domain.bodies.as_mut().unwrap();
    b.roster = true;
    b.founding = Some("SpacedRoster".into());
    b.proportions = proportions;
    founded.genesis = domain.generate().unwrap();
    for l in founded.genesis.lineages.values_mut() {
        l.decides = None;
    }
    founded.genesis.rules.directing.as_mut().unwrap().sway = 5000;
    founded.genesis.rules.epoch_ticks = 60;
    let sun = founded.genesis.rules.sun.clone().unwrap_or_default();
    founded.genesis.rules.sun = Some(cosmograph::light::SunRules {
        start_hour: 7,
        ..sun
    });
    Runtime::bench_placed(founded, 2).unwrap()
}

#[test]
fn unchosen_hungry_starter_can_take_a_supported_food_step() {
    let mut runtime = ordinary(175_745_444_879_347_014, 179, false);
    {
        let sim = runtime.sim();
        let game = runtime.spatial();
        let id = runtime.critter().unwrap();
        let at = &game.members[&id];
        let doc = sim
            .state()
            .population
            .get(id)
            .unwrap()
            .body
            .as_ref()
            .unwrap();
        let profile = &sim.genesis().rules.step_profiles["body:walk:ability:cycle-1"];
        let t = sim.genesis().rules.spatial_templates.as_ref().unwrap();
        let v = sim
            .volume(at.site.0, t.window.min, t.window.max, t.window.depth)
            .unwrap();
        let places = Places::derive(&v, profile.places).unwrap();
        let blocked: Vec<_> = game
            .members
            .iter()
            .filter(|(i, p)| **i != id && p.site == at.site)
            .flat_map(|(i, p)| {
                body::boxes(
                    sim.state()
                        .population
                        .get(*i)
                        .unwrap()
                        .body
                        .as_ref()
                        .unwrap(),
                    &p.pose,
                )
                .unwrap()
            })
            .collect();
        let swings: Vec<_> = body::neighbours(&v, &places, profile, doc, &at.pose)
            .into_iter()
            .map(|next| body::sweep_clear(&v, doc, &at.pose, &next, &blocked))
            .collect();
        assert!(
            swings.iter().any(Result::is_ok),
            "no supported swing: {swings:?}"
        );
    }
    runtime.step(1);
    let game = runtime.spatial();
    let records = &game.driver.as_ref().unwrap().records;
    assert!(
        records.iter().flat_map(|r| &r.changes).any(|c| matches!(
            c.admission,
            mesocosm_runtime::spatial::Admission::Step { .. }
        )),
        "hungry starter should take an admitted food step"
    );
    let id = runtime.critter().unwrap();
    let to = {
        let sim = runtime.sim();
        let site = sim.state().population.get(id).unwrap().resident_site().unwrap();
        sim.state().sites[&site].routes[0].to
    };
    let nudge = Nudge { sighting: None, entity: EntityHandle(id), target: NudgeTarget::Place(PlaceHandle(to)),
        meaning: NudgeMeaning::Attend };
    runtime.offer(MesocosmIntent::Nudge(nudge)).unwrap();
    for _ in 0..4 {
        runtime.step(1);
        let resident = runtime.sim().state().population.get(id).unwrap().resident_site();
        if resident != Some(runtime.spatial().members[&id].site.0) {
            break;
        }
    }
    let sim = runtime.sim();
    let game = runtime.spatial();
    let e = sim.state().population.get(id).unwrap();
    assert!(e.alive && e.body.is_some());
    assert_ne!(e.resident_site(), Some(game.members[&id].site.0));
    assert!(game.members[&id].realized(&sim).is_err());
}

#[test]
fn varied_unchosen_starter_walks_on_ordinary_needs_and_keeps_its_feet() {
    let mut runtime = ordinary(15_301_219_037_052_331_983, 411, true);
    let walked = |runtime: &Runtime| runtime.spatial().driver.as_ref().unwrap().records.iter().flat_map(|r|&r.changes)
        .filter(|c|matches!(c.admission, mesocosm_runtime::spatial::Admission::Step { .. })).count();
    for _ in 0..2 {
        runtime.step(1);
        if walked(&runtime) > 0 {
            break;
        }
    }
    assert!(walked(&runtime) > 0, "ordinary needs must admit a physical food step");
    let game = runtime.spatial();
    let id = runtime.critter().unwrap();
    assert_eq!(game.members[&id].pose.feet.len(), 6);
    let sim = runtime.sim();
    let resident = sim.state().population.get(id).unwrap().resident_site() == Some(game.members[&id].site.0);
    assert_eq!(game.members[&id].realized(&sim).is_ok(), resident);
}

#[test]
fn a_drawn_member_whose_food_is_crowded_takes_the_ordinary_search() {
    let runtime = placed_world(175_745_444_879_347_014, false, |grid| {
        grid.elevation = [64; 2];
        grid.relief = [0; 2];
        grid.sea = cosmograph::map::Sea::Height { sea_height: 0 };
    });
    let sim = runtime.sim();
    let grazer = 39;
    let member = sim.state().population.get(grazer).unwrap();
    let site = member.resident_site().unwrap();
    let t = sim.genesis().rules.spatial_templates.as_ref().unwrap();
    let volume = sim.site_volume(site, &t.window).unwrap();
    let mut placed = BTreeMap::new();
    let mut occupied = Vec::new();
    let mut stage = |id, x, z, stands: &mut BTreeMap<u64, Pose>| {
        let resident = sim.state().population.get(id).unwrap();
        assert_eq!(resident.resident_site(), Some(site));
        let doc = resident.body.as_ref().unwrap();
        let pose = body::Grounding::new(&volume)
            .with_articulation(true)
            .with_walking(t.walking)
            .with_balance(body::balance_for(&sim, resident).unwrap())
            .at(doc, x, z, Pose::default().yaw)
            .unwrap();
        body::check_member(&sim, &volume, resident, &pose).unwrap();
        let boxes = body::boxes(doc, &pose).unwrap();
        assert!(!body::intersects(&boxes, &occupied));
        occupied.extend(boxes);
        assert!(stands.insert(id, pose).is_none());
    };
    let plants = [6, 7, 8, 9];
    for (id, x) in plants.into_iter().zip([350, 360, 370, 380]) {
        stage(id, x, 321, &mut placed);
    }
    let clear = body::place_within(&sim, t, grazer, site, &t.window, &placed).unwrap();
    let neighbours = [(315, 269), (315, 309), (315, 349), (335, 269),
        (335, 309), (335, 349), (355, 281), (375, 281)];
    for (id, (x, z)) in (40..).zip(neighbours) {
        stage(id, x, z, &mut placed);
    }
    let food: Vec<_> = sim.placement_food_among(grazer, site, placed.keys().copied()).into_keys().collect();
    assert_eq!(food, plants);
    let doc = member.body.as_ref().unwrap();
    assert!(body::intersects(&body::boxes(doc, &clear).unwrap(), &occupied));
    let mut crowded = BTreeSet::new();
    let drawn = body::draw_within(&sim, t, grazer, site, &t.window, &placed, &mut crowded).unwrap();
    assert_eq!(crowded, BTreeSet::from([food]), "its food is found crowded");
    assert_ne!(clear.at, drawn.at);
    body::check_member(&sim, &volume, member, &drawn).unwrap();
    assert!(!body::intersects(&body::boxes(doc, &drawn).unwrap(), &occupied));
    let skipped = body::draw_within(&sim, t, grazer, site, &t.window, &placed, &mut crowded).unwrap();
    assert_eq!(skipped, drawn, "crowded food goes straight to the same search");
}
