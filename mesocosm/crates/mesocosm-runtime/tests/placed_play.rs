use mesocosm_runtime::{Founded, Runtime};

fn founded(seed: u64) -> Founded {
    let mut founded = Founded::generated(seed, 60).unwrap();
    let mut domain = founded.genesis.founding.clone().unwrap();
    domain.ecology_rates = cosmograph::ecology::Rates::A1;
    founded.genesis = domain.generate().unwrap();
    founded.genesis.rules.epoch_ticks = 60;
    founded
}

#[test]
fn placed_play_binds_generator_poses_and_keeps_them_through_save_and_clock() {
    let mut runtime = Runtime::bench_placed(founded(7), 2).unwrap();
    assert!(!runtime.spatial().members.is_empty());
    let templates = runtime
        .founded()
        .genesis
        .rules
        .spatial_templates
        .as_ref()
        .unwrap();
    for at in runtime.spatial().members.values() {
        assert!(
            templates.stands[&at.site.0]
                .iter()
                .any(|stand| stand.at == at.pose.at && stand.yaw == at.pose.yaw)
        );
        at.realized(&runtime.session().sim).unwrap();
    }
    let saved = runtime.save_world().unwrap();
    let mut restored = Runtime::resume_world(saved.clone(), 2, None).unwrap();
    assert_eq!(restored.save_world().unwrap(), saved);
    assert_eq!(restored.spatial(), runtime.spatial());
    assert_eq!(restored.step(1), runtime.step(1));
    assert_eq!(restored.state_hash(), runtime.state_hash());
    assert_eq!(restored.spatial(), runtime.spatial());
    runtime
        .spatial()
        .validate_replay(&runtime.session())
        .unwrap();
}

#[test]
fn placed_play_refuses_missing_templates_and_does_not_invent_water_stands() {
    let mut missing = founded(7);
    missing.genesis.rules.spatial_templates = None;
    assert!(
        Runtime::bench_placed(missing, 2)
            .err()
            .unwrap()
            .contains("physical templates")
    );
    let mut water = founded(2_814_468_213_915_169_548);
    for site in water.genesis.sites.values_mut() {
        for (key, value) in [("terrain:elevation", 0), ("terrain:relief", 0), ("terrain:water", 8)] {
            site.conditions.insert(key.into(), value);
        }
    }
    let flooded = Runtime::bench_placed(water, 2).unwrap();
    let played = flooded.critter().unwrap();
    assert!(!flooded.spatial().members.contains_key(&played));
    assert!(flooded.spatial().driver.is_some());
}

#[test]
fn authored_roster_enters_through_native_development() {
    let mut founded = founded(7);
    let mut domain = founded.genesis.founding.clone().unwrap();
    domain.bodies.as_mut().unwrap().roster = true;
    founded.genesis = domain.generate().unwrap();
    let runtime = Runtime::bench_placed(founded, 2).unwrap();
    let sim = runtime.sim();
    assert!(
        sim.genesis()
            .founding
            .as_ref()
            .unwrap()
            .bodies
            .as_ref()
            .unwrap()
            .roster
    );
    assert!(
        sim.state()
            .population
            .groups
            .values()
            .filter_map(|group| group.entity.body.as_ref())
            .any(|body| body.parts.len() > 20)
    );
}

#[test]
#[cfg_attr(debug_assertions, ignore = "full placed starter sweep")]
fn every_placed_starter_has_a_daily_form() {
    for seed in 0..48 {
        let draft = cosmograph::Founding::starter(seed);
        assert!(draft.daily.is_some() && draft.real_time);
        let founded = Founded::of(draft).unwrap_or_else(|why| panic!("seed {seed}: {why}"));
        assert!(founded.genesis.rules.spatial_templates.is_some());
        let mut sim = cosmograph::Simulation::new(founded.genesis, cosmograph::Execution::Grouped).unwrap();
        assert_eq!(sim.daily_refusal(), None, "seed {seed}");
    }
}

#[test]
fn a_stand_waits_for_a_follower_in_a_daily_world() {
    use cosmograph::{Execution, Founding, Session, directing::interim::Interim};
    let mut draft = Founding::starter(1);
    draft.real_time = true;
    draft.daily = Some(Default::default());
    let founded = Founded::of(draft.clone()).unwrap();
    let genesis = &founded.genesis;
    let stands = &genesis.rules.spatial_templates.as_ref().unwrap().stands;
    let sites = genesis.sites.len();
    assert!(stands.values().filter(|s| !s.is_empty()).count() > 1);
    let mut world = Session::new(genesis.clone(), Execution::Grouped).unwrap();
    let initial = world.sim.matter();
    assert!(world.sim.state().spatial_poses.is_empty());
    assert_eq!(world.sim.daily_refusal(), None);
    let mut played = Interim::found_session(world.clone(), founded.start, founded.mode, founded.pace).unwrap();
    let actor = played.critter().unwrap();
    let site = played.session.sim.state().population.get(actor).unwrap().place;
    let poses = &played.session.sim.state().spatial_poses;
    assert_eq!(poses.len(), stands[&site].len());
    assert!(poses.values().all(|r| r.site == site));
    assert_eq!(poses[&actor].pose.at, stands[&site].iter().find(|s| s.actor == Some(actor)).unwrap().at);
    played.session.advance(1).unwrap();
    assert_eq!(played.session.sim.settled_places().len(), sites - 1);
    assert!(!played.session.sim.settled_places().contains(&site));
    use cosmograph::population::dynamics::SiteTier;
    let tiers = played.session.sim.site_tiers();
    assert_eq!(tiers[&site], SiteTier::Minute);
    assert!(tiers.values().any(|tier| matches!(tier, SiteTier::Ring(_))));
    assert!(tiers.values().any(|tier| *tier == SiteTier::Day));
    assert_eq!(played.session.sim.matter(), initial);
    world.advance(1).unwrap();
    assert_eq!(world.sim.settled_places().len(), sites);
    assert_eq!(world.sim.matter(), initial);
    draft.daily = None;
    let old = Founded::of(draft).unwrap();
    let old = Session::new(old.genesis, Execution::Grouped).unwrap();
    assert_eq!(old.sim.state().spatial_poses.len(), stands.values().map(Vec::len).sum::<usize>());
}

#[test]
fn watching_a_daily_founding_follows_the_selected_site_and_only_discloses_it() {
    use cosmograph::{Execution, Founding, Session, population::dynamics::SiteTier};
    let draft = Founding::starter(1403);
    assert!(draft.daily.is_some() && draft.real_time);
    let founded = Founded::of(draft).unwrap();
    let session = Session::new(founded.genesis, Execution::Grouped).unwrap();
    let chosen = *session.sim.state().sites.keys().next_back().unwrap();
    let bytes = serde_json::to_vec(&session.save()).unwrap();
    let mut runtime = Runtime::enter_founding_at(&bytes, 10, None, Some(chosen)).unwrap();
    runtime.step(1);
    assert_eq!(runtime.fault(), None);
    assert_eq!(runtime.view().sites, std::collections::BTreeSet::from([chosen]));
    let tiers = runtime.sim().site_tiers();
    assert_eq!(tiers[&chosen], SiteTier::Minute);
    assert_eq!(tiers.values().filter(|&&tier| tier == SiteTier::Minute).count(), 1);
    assert!(tiers.values().any(|tier| matches!(tier, SiteTier::Ring(_))));
    assert!(tiers.values().any(|tier| *tier == SiteTier::Day));
}

#[test]
fn taking_a_life_after_a_projection_step_wakes_it_before_play_checks_its_stand() {
    use cosmograph::{Execution, Founding, Session, directing::interim::Interim};
    let founded = Founded::of(Founding::starter(3)).unwrap();
    let mut world = Session::new(founded.genesis, Execution::Grouped).unwrap();
    let initial = world.sim.matter();
    world.advance(1).unwrap();
    assert_eq!(world.sim.settled_places().len(), world.sim.state().sites.len());
    assert!(world.sim.state().spatial_poses.is_empty());
    let play = Interim::found_session(world, founded.start, founded.mode, founded.pace).unwrap();
    let actor = play.critter().unwrap();
    let sim = &play.session.sim;
    let site = sim.state().population.get(actor).unwrap().resident_site().unwrap();
    assert!(!sim.settled_places().contains(&site));
    assert_eq!(sim.state().spatial_poses[&actor].site, site);
    assert_eq!(sim.matter(), initial);
}
