use super::*;
use mesocosm_runtime::world_rules::WorldRules;

fn found_and_run(rules: WorldRules, seed: u64, steps: u64) -> (Runtime, u64) {
    let authored = mesocosm_runtime::Authored::load(&pack_root()).unwrap();
    let config = HostConfig { seed, world_rules: rules, ecology_rates: Some(cosmograph::ecology::Rates::A1),
        ..Default::default() };
    let mut runtime = startup::configured(&config, &authored)
        .unwrap_or_else(|why| panic!("seed {seed} with {rules:?} did not found: {why}"));
    assert!(runtime.spatial().ecology.is_some(), "founded through the ecology admission, not the bench");
    for step in 0..steps { crate::played::demo_step(&mut runtime, step); }
    let tick = runtime.sim().state().tick;
    (runtime, tick)
}

fn runs_120(rules: WorldRules, seed: u64) -> Runtime {
    let (runtime, tick) = found_and_run(rules, seed, 120);
    assert!(tick >= 180, "{rules:?} on seed {seed} stopped at tick {tick}");
    runtime
}

#[test] fn regard_founds_and_runs() { runs_120(WorldRules { regard: true, ..WorldRules::generated() }, 9); }
#[test] fn exertion_founds_and_runs() { runs_120(WorldRules { exertion: true, ..WorldRules::generated() }, 3); }
#[test] fn drift_founds_and_runs() { runs_120(WorldRules { drift: true, ..WorldRules::generated() }, 9); }
#[test] fn draft_founds_and_runs() { runs_120(WorldRules { draft: true, ..WorldRules::generated() }, 9); }
#[test] fn sheet_founds_and_runs() { runs_120(WorldRules { sheet: true, ..WorldRules::generated() }, 9); }
#[test] fn the_rounds_rules_found_and_run() { runs_120(WorldRules { dormancy: true, ..WorldRules::all() }, 9); }
#[test] fn learning_founds_and_runs() { runs_120(WorldRules { learning: true, ..WorldRules::generated() }, 9); }
#[test] fn mass_law_founds_and_runs() { runs_120(WorldRules { mass_law: true, ..WorldRules::generated() }, 9); }
#[test] fn dormancy_founds_and_runs() { runs_120(WorldRules { dormancy: true, ..WorldRules::generated() }, 9); }

#[test]
fn limits_found_and_run() {
    let runtime = runs_120(WorldRules { limits: true, ..WorldRules::generated() }, 9);
    let sim = runtime.sim();
    let g = sim.genesis();
    assert!(g.founding.as_ref().unwrap().limits.is_some());
    for i in 1..=2 {
        assert!(g.rules.processes[&format!("ecology:feed-{i}")].requires.iter().any(|q| matches!(q, cosmograph::rules::Query::Below { .. })), "feed-{i}");
        assert!(g.rules.processes[&format!("ecology:birth-{i}")].requires.iter().any(|q| matches!(q, cosmograph::rules::Query::MembersBelow { .. })), "birth-{i}");
    }
}

#[test]
fn the_generated_rules_turn_limits_on_and_no_limits_turns_them_off_and_default_stays_nothing() {
    assert!(WorldRules::generated().limits && WorldRules::generated().dormancy && WorldRules::generated().rot);
    assert!(HostConfig::default().world_rules.rot);
    assert!(WorldRules::generated().inherit && HostConfig::default().world_rules.inherit);
    assert!(!WorldRules::default().inherit && !WorldRules::all().inherit);
    assert!(!serde_json::from_str::<WorldRules>(r#"{"dormancy":true,"limits":true,"rot":true}"#).unwrap().inherit);
    assert!(!serde_json::to_string(&WorldRules { inherit: false, ..WorldRules::generated() }).unwrap().contains("inherit"));
    assert!(!WorldRules::default().rot && !WorldRules::all().rot);
    assert!(!serde_json::from_str::<WorldRules>(r#"{"dormancy":true,"limits":true}"#).unwrap().rot);
    assert!(HostConfig::default().world_rules.limits);
    assert!(!WorldRules::default().limits && !WorldRules::all().limits);
    assert!(WorldRules::default().is_off());
    assert!(!serde_json::from_str::<WorldRules>(r#"{"dormancy":true}"#).unwrap().limits);
}

#[test]
fn hosting_founds_with_its_microbe_and_runs() {
    let runtime = runs_120(WorldRules { hosting: true, ..WorldRules::generated() }, 9);
    assert!(runtime.sim().is_surface(mesocosm_runtime::microbe::KEY));
}

#[test]
fn the_climate_founds_and_the_played_line_lives_on() {
    for (turn, seed) in [(None, 9), (Some(5), 9)] {
        let (runtime, tick) = found_and_run(WorldRules { climate: true, turn, ..WorldRules::generated() }, seed, 120);
        assert!(tick >= 180, "the admitted world runs on from the witness's tick, stopped at {tick}");
        assert!(runtime.sim().genesis().rules.climate.is_some());
        assert_eq!(runtime.sim().genesis().rules.climate.as_ref().and_then(|c| c.turn), turn);
        let played = runtime.sim().state().population.groups.values()
            .filter(|g| g.entity.alive && g.entity.lineage == "lineage:1").map(|g| g.count).sum::<u64>();
        assert!(played > 0, "the played line is alive at tick {tick}");
    }
}

fn all_rules() -> WorldRules {
    WorldRules { regard: true, exertion: true, hosting: true, learning: true, mass_law: true, dormancy: true, limits: true, rot: true, inherit: true,
        ..WorldRules::all() }
}

#[test]
fn every_flag_but_the_climate_founds_and_runs() { runs_120(all_rules(), 5); }

#[test]
fn every_flag_with_the_climate_founds_and_runs() {
    let rules = WorldRules { climate: true, turn: Some(5), ..all_rules() };
    let (_, tick) = found_and_run(rules, 3, 120);
    assert!(tick >= 180);
}

#[test]
fn an_undeclared_rule_still_fails_the_extra_noun_evidence() {
    let mut founded = mesocosm_runtime::Founded::generated(9, 256).unwrap();
    founded.genesis.founding.as_mut().unwrap().ecology_rates = cosmograph::ecology::Rates::A1;
    let rules = WorldRules { hosting: true, ..Default::default() };
    let mut setup = startup::a1_setup_with_for_tests(founded, rules).unwrap();
    assert!(!setup.rules.is_off());
    setup.rules = WorldRules::default();
    let why = setup.offer(10).err().expect("an undeclared hosting rule is refused");
    assert!(why.contains("extra-noun evidence"), "{why}");
}

fn found_default(rules: WorldRules, seed: u64) -> Runtime {
    let authored = mesocosm_runtime::Authored::load(&pack_root()).unwrap();
    startup::configured(&HostConfig { seed, world_rules: rules, ..Default::default() }, &authored)
        .unwrap_or_else(|why| panic!("seed {seed} with {rules:?} did not found: {why}"))
}

fn digest_of(runtime: &Runtime) -> String { cosmograph::digest(&runtime.founded().genesis) }

#[test]
#[cfg_attr(debug_assertions, ignore = "founds dormant worlds through the 60-tick witness; slow in debug, run with --release")]
fn a_new_generated_world_founds_with_the_crowding_brake_by_default() {
    assert!(HostConfig::default().world_rules.dormancy);
    let runtime = found_default(HostConfig::default().world_rules, 9);
    let genesis = &runtime.founded().genesis;
    assert!(genesis.founding.as_ref().unwrap().dormancy.is_some());
    assert!(genesis.rules.dormancy.is_some());
    assert!(runtime.spatial().ecology.is_some(), "founded through the ecology admission");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "founds dormant worlds through the 60-tick witness; slow in debug, run with --release")]
fn no_dormancy_founds_the_world_the_old_default_founded_and_dormancy_is_the_default() {
    let off = found_default(WorldRules { dormancy: false, limits: false, rot: false, inherit: false, ..HostConfig::default().world_rules }, 9);
    let genesis = &off.founded().genesis;
    assert!(genesis.founding.as_ref().unwrap().dormancy.is_none() && genesis.rules.dormancy.is_none());
    let json = serde_json::to_string(genesis).unwrap();
    assert!(!json.contains("dormancy") && !json.contains("ecology:wake"), "an unset world never mentions it");
    let authored = mesocosm_runtime::Authored::load(&pack_root()).unwrap();
    let founded = mesocosm_runtime::Founded::generated_with_affinity(9, HostConfig::default().population,
        authored.affinity().cloned()).unwrap();
    let before = startup::a1_setup_with_for_tests(founded, WorldRules::default()).unwrap();
    assert_eq!(digest_of(&off), cosmograph::digest(&before.founded.genesis));
    let on = found_default(WorldRules { dormancy: true, limits: true, rot: true, inherit: true, ..Default::default() }, 9);
    assert_eq!(digest_of(&on), digest_of(&found_default(HostConfig::default().world_rules, 9)));
    assert_ne!(digest_of(&on), digest_of(&off));
    let braked = found_default(WorldRules { limits: false, rot: false, ..HostConfig::default().world_rules }, 9);
    assert!(braked.founded().genesis.founding.as_ref().unwrap().limits.is_none());
    assert_ne!(digest_of(&braked), digest_of(&on));
    let rotless = found_default(WorldRules { rot: false, ..HostConfig::default().world_rules }, 9);
    assert!(rotless.founded().genesis.founding.as_ref().unwrap().rot.is_none());
    assert!(on.founded().genesis.founding.as_ref().unwrap().rot.is_some());
    assert_ne!(digest_of(&rotless), digest_of(&on));
    let copying = found_default(WorldRules { inherit: false, ..HostConfig::default().world_rules }, 9);
    assert!(!copying.founded().genesis.founding.as_ref().unwrap().inherit && !copying.founded().genesis.rules.inherit);
    assert!(on.founded().genesis.founding.as_ref().unwrap().inherit && on.founded().genesis.rules.inherit);
    assert_ne!(digest_of(&copying), digest_of(&on));
    let rotted = found_default(WorldRules { dormancy: true, limits: true, rot: true, ..Default::default() }, 9);
    assert_eq!(digest_of(&copying), digest_of(&rotted));
    assert!(!WorldRules::generated().spoilage && !WorldRules::all().spoilage);
    assert!(on.founded().genesis.founding.as_ref().unwrap().spoilage.is_none());
    let spoiled = found_default(WorldRules { spoilage: true, ..HostConfig::default().world_rules }, 9);
    assert!(spoiled.founded().genesis.founding.as_ref().unwrap().spoilage.is_some());
    assert_ne!(digest_of(&spoiled), digest_of(&on));
    assert!(!serde_json::to_string(&WorldRules::generated()).unwrap().contains("spoilage"));
    assert!(!WorldRules::generated().repertoire && !WorldRules::all().repertoire);
    assert!(on.founded().genesis.founding.as_ref().unwrap().repertoire.is_none());
    let reached = found_default(WorldRules { repertoire: true, ..HostConfig::default().world_rules }, 9);
    let founded = reached.founded();
    assert!(founded.genesis.founding.as_ref().unwrap().repertoire.is_some());
    assert!(founded.genesis.rules.repertoire.as_ref().is_some_and(|r| !r.kinds.is_empty()));
    assert!(!serde_json::to_string(&WorldRules::generated()).unwrap().contains("repertoire"));
    assert!(!WorldRules::generated().categories && !WorldRules::all().categories);
    assert!(on.founded().genesis.founding.as_ref().unwrap().categories.is_none());
    let classed = found_default(WorldRules { categories: true, ..HostConfig::default().world_rules }, 9);
    let founded = classed.founded();
    assert!(founded.genesis.founding.as_ref().unwrap().categories.is_some());
    assert!(founded.genesis.rules.categories.is_some());
    assert_ne!(digest_of(&classed), digest_of(&on));
    assert!(!serde_json::to_string(&WorldRules::generated()).unwrap().contains("categories"));
    assert!(!WorldRules::generated().guard && !WorldRules::all().guard);
    assert!(on.founded().genesis.founding.as_ref().unwrap().guard.is_none());
    let guarded = found_default(WorldRules { guard: true, ..HostConfig::default().world_rules }, 9);
    let founded = guarded.founded();
    assert!(founded.genesis.founding.as_ref().unwrap().guard.is_some());
    assert!(founded.genesis.rules.guard.is_some());
    assert!(founded.genesis.rules.processes.keys().any(|k| k.starts_with("guard:rent-")));
    assert_ne!(digest_of(&guarded), digest_of(&on));
    assert!(!serde_json::to_string(&WorldRules::generated()).unwrap().contains("guard"));
    assert!(!WorldRules::generated().mutualism && !WorldRules::all().mutualism);
    assert!(on.founded().genesis.founding.as_ref().unwrap().mutualism.is_none());
    let trading = found_default(WorldRules { mutualism: true, ..HostConfig::default().world_rules }, 9);
    let founded = trading.founded();
    assert!(founded.genesis.founding.as_ref().unwrap().mutualism.is_some());
    assert!(founded.genesis.rules.mutualism.is_some());
    assert!(founded.genesis.rules.processes.keys().any(|k| k.starts_with("mutualism:nutrient-")));
    assert_ne!(digest_of(&trading), digest_of(&on));
    assert!(!serde_json::to_string(&WorldRules::generated()).unwrap().contains("mutualism"));
    assert!(!WorldRules::generated().detritus && !WorldRules::all().detritus);
    assert!(on.founded().genesis.founding.as_ref().unwrap().detritus.is_none());
    let authored = mesocosm_runtime::Authored::load(&pack_root()).unwrap();
    let alone = HostConfig { seed: 9, world_rules: WorldRules { detritus: true, ..HostConfig::default().world_rules }, ..Default::default() };
    assert!(startup::configured(&alone, &authored).is_err(), "dung needs the classes");
    let leaving = found_default(WorldRules { detritus: true, categories: true, ..HostConfig::default().world_rules }, 9);
    let founded = leaving.founded();
    assert!(founded.genesis.founding.as_ref().unwrap().detritus.is_some());
    assert!(founded.genesis.rules.detritus.is_some() && founded.genesis.rules.accounts.contains_key("world:dung"));
    assert!(founded.genesis.rules.processes.contains_key("detritus:rot"));
    assert_ne!(digest_of(&leaving), digest_of(&on));
    assert!(!serde_json::to_string(&WorldRules::generated()).unwrap().contains("detritus"));
    assert!(!WorldRules::generated().nutrients && !WorldRules::all().nutrients);
    assert!(on.founded().genesis.founding.as_ref().unwrap().nutrients.is_none());
    assert!(!on.founded().genesis.rules.accounts.contains_key("world:soil-1"));
    let scarce = found_default(WorldRules { nutrients: true, ..HostConfig::default().world_rules }, 9);
    let founded = scarce.founded();
    assert!(founded.genesis.founding.as_ref().unwrap().nutrients.is_some() && founded.genesis.rules.nutrients.is_some());
    assert!(founded.genesis.rules.accounts.contains_key("world:soil-1") && founded.genesis.rules.processes.contains_key("nutrients:sort-1-1"));
    assert_ne!(digest_of(&scarce), digest_of(&on));
    assert!(!serde_json::to_string(&WorldRules::generated()).unwrap().contains("nutrients"));
}

#[test]
fn an_older_setup_and_older_rules_mean_no_brake_and_the_default_is_a_choice_of_the_host() {
    assert_eq!(serde_json::from_str::<WorldRules>("{}").unwrap(), WorldRules::default());
    assert!(!serde_json::from_str::<WorldRules>(r#"{"drift":true}"#).unwrap().dormancy);
    assert!(HostConfig::default().world_rules == WorldRules::generated() && WorldRules::generated().dormancy);
    assert!(!WorldRules::default().dormancy && !WorldRules::all().dormancy);
    let authored = mesocosm_runtime::Authored::load(&pack_root()).unwrap();
    let founded = mesocosm_runtime::Founded::generated_with_affinity(9, 256, authored.affinity().cloned()).unwrap();
    let off = startup::a1_setup_with_for_tests(founded.clone(), WorldRules::default()).unwrap();
    let value: serde_json::Value = serde_json::to_value(&off).unwrap();
    assert!(value.get("rules").is_none(), "a setup with no rule chosen saves as older files did");
    let loaded: mesocosm_runtime::runtime::ecology::Setup = serde_json::from_value(value).unwrap();
    assert!(!loaded.rules.dormancy && loaded.founded.genesis.founding.as_ref().unwrap().dormancy.is_none());
    let on = startup::a1_setup_with_for_tests(founded, WorldRules::generated()).unwrap();
    let back: mesocosm_runtime::runtime::ecology::Setup = serde_json::from_str(&serde_json::to_string(&on).unwrap()).unwrap();
    assert!(back.rules.dormancy && back == on);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "founds dormant worlds through the 60-tick witness; slow in debug, run with --release")]
fn a_setup_saved_without_the_brake_still_loads_admits_and_a_world_saved_without_it_carries_on() {
    assert_eq!(serde_json::from_str::<WorldRules>("{}").unwrap(), WorldRules::default());
    let authored = mesocosm_runtime::Authored::load(&pack_root()).unwrap();
    let founded = mesocosm_runtime::Founded::generated_with_affinity(9, 256, authored.affinity().cloned()).unwrap();
    let setup = startup::a1_setup_with_for_tests(founded, WorldRules::default()).unwrap();
    let json = serde_json::to_string(&setup).unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(value.get("rules").is_none(), "a setup with no rule chosen saves as older files did");
    let loaded: mesocosm_runtime::runtime::ecology::Setup = serde_json::from_str(&json).unwrap();
    assert!(!loaded.rules.dormancy && loaded.founded.genesis.founding.as_ref().unwrap().dormancy.is_none());
    let mut runtime = loaded.offer(10).expect("an older setup is admitted without the brake");
    runtime.step(5);
    let saved = runtime.save_world().unwrap();
    let mut resumed = Runtime::resume_world(saved, 10, None).unwrap();
    resumed.step(5);
    assert!(resumed.sim().genesis().founding.as_ref().unwrap().dormancy.is_none());
    let on = startup::a1_setup_with_for_tests(
        mesocosm_runtime::Founded::generated_with_affinity(9, 256, authored.affinity().cloned()).unwrap(),
        WorldRules::generated()).unwrap();
    let back: mesocosm_runtime::runtime::ecology::Setup = serde_json::from_str(&serde_json::to_string(&on).unwrap()).unwrap();
    assert!(back.rules.dormancy && back == on);
}

#[test]
#[ignore = "a measurement: 240 founding witnesses"]
fn witness_census() {
    let authored = mesocosm_runtime::Authored::load(&pack_root()).unwrap();
    let count = |rules: WorldRules| {
        let found = std::sync::atomic::AtomicU64::new(0);
        let next = std::sync::atomic::AtomicU64::new(0);
        std::thread::scope(|scope| for _ in 0..8 { scope.spawn(|| loop {
            let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if seed >= 120 { break; }
            let config = HostConfig { seed, world_rules: rules, ..Default::default() };
            if startup::configured(&config, &authored).is_ok() { found.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
        }); });
        found.into_inner()
    };
    let (on, off) = (count(WorldRules::generated()), count(WorldRules::default()));
    eprintln!("CENSUS founded of 120: default (brake, limits) {on}, --no-dormancy --no-limits {off}");
}

#[test]
#[ignore = "a measurement: five worlds to tick 600"]
fn the_default_world_lives_to_tick_600() {
    let ticks: u64 = std::env::var("PLAY_TICKS").ok().and_then(|v| v.parse().ok()).unwrap_or(600);
    for seed in [3, 5, 9, 11, 17] {
        let mut runtime = match std::panic::catch_unwind(|| found_default(HostConfig::default().world_rules, seed)) {
            Ok(runtime) => runtime,
            Err(_) => { eprintln!("SURVIVAL seed {seed}: did not found by default"); continue; }
        };
        let mut step = 0;
        while runtime.sim().state().tick < ticks { crate::played::demo_step(&mut runtime, step); step += 1; }
        let mut living: std::collections::BTreeMap<String, u64> = Default::default();
        for group in runtime.sim().state().population.groups.values().filter(|g| g.entity.alive) {
            *living.entry(group.entity.lineage.to_string()).or_default() += group.count;
        }
        eprintln!("SURVIVAL seed {seed}: tick {} living {living:?}", runtime.sim().state().tick);
    }
}
