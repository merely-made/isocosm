use std::path::PathBuf;

mod help;
use help::HELP;
use mesocosm_genet::section::{BodyMode, CameraMode, TerrainStyle};
use mesocosm_genet::{Host, HostConfig, WorldRules, played};

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--history") {
        if let Err(why) = played::history::manage(&std::env::args().skip(2).collect::<Vec<_>>()) {
            fail(&why);
        }
        return;
    }
    let mut config = HostConfig::default();
    let mut args = std::env::args().skip(1);
    let mut curve: Option<u64> = None;
    let (mut replay, mut trace, mut receipt, mut capture) = (None, None, None, None);
    let mut no_trace = false;
    let mut founding_editor = std::env::args_os().len() == 1;
    let mut bench = founding_editor;
    let mut bench_epoch_explicit = false;
    let mut sun_explicit = false;
    let mut size_explicit = false;
    let mut founding_explicit = false;
    let mut seed_explicit = false;
    let mut unchosen_explicit = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bench" => bench = true,
            "--founding-editor" => { bench = true; founding_editor = true; },
            "--bench-world" => config.bench_world = true,
            "--component-scene" => config.component_scene = true,
            "--bench-epoch" => { bench_epoch_explicit=true; config.bench_epoch = args.next().and_then(|v|v.parse().ok())
                .filter(|v|*v>0).unwrap_or_else(||fail("--bench-epoch wants positive ticks")); },
            "--frames" => config.frames = args.next().and_then(|v| v.parse().ok()),
            "--render-scale" => config.render_scale = args.next().and_then(|v|v.parse().ok())
                .filter(|scale: &u32| (1..=8).contains(scale))
                .unwrap_or_else(|| fail("--render-scale wants 1 to 8")),
            "--size" => {
                let size = args.next().unwrap_or_default();
                let parsed = size
                    .split_once('x')
                    .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)));
                let Some((width, height)) = parsed.filter(|(w, h)| *w > 0 && *h > 0) else {
                    fail("--size wants positive WIDTHxHEIGHT in logical pixels");
                };
                config.width = width;
                config.height = height;
                size_explicit = true;
            },
            "--bodies" => {
                config.body_mode = BodyMode::parse(&args.next().unwrap_or_default())
                    .unwrap_or_else(|| fail("--bodies wants smooth, voxels, hybrid, boxes or capsules"));
            },
            "--body-budget" => {
                config.body_budget = args
                    .next()
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|v| *v > 0)
                    .unwrap_or_else(|| fail("--body-budget wants a positive integer"));
            },
            "--body-light" => {
                config.body_light = args
                    .next()
                    .and_then(|v| v.parse::<f32>().ok())
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .unwrap_or_else(|| fail("--body-light wants a finite nonnegative intensity"));
            },
            "--insides" => config.insides = true,
            "--no-insides" => config.insides = false,
            "--no-shadows" => config.shadows = false,
            "--ambient-occlusion" => {
                config.ambient_occlusion = args
                    .next()
                    .and_then(|v| v.parse::<f32>().ok())
                    .filter(|v| (0.0..=1.0).contains(v))
                    .unwrap_or_else(|| fail("--ambient-occlusion wants a number from 0 to 1"));
            },
            "--light-step" => {
                config.light_step = args
                    .next()
                    .and_then(|v| v.parse::<f32>().ok())
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .unwrap_or_else(|| fail("--light-step wants a finite nonnegative quantum"));
            },
            "--body-display" => {
                config.body_display = match args.next().as_deref() {
                    Some("srgb") => isometer::BodyDisplay::Srgb,
                    Some("neutral") => isometer::BodyDisplay::NeutralGamma22,
                    _ => fail("--body-display wants srgb or neutral"),
                };
            },
            "--sun" => {
                sun_explicit = true;
                config.sun = args.next().as_deref().and_then(mesocosm_genet::section::SunSource::parse)
                    .unwrap_or_else(|| fail("--sun wants fixed, sim, or a tick number"));
            },
            "--terrain-style" => {
                config.terrain_style = TerrainStyle::parse(&args.next().unwrap_or_default())
                    .unwrap_or_else(|| fail("--terrain-style wants auto, classic or habitat"));
            },
            "--camera" => {
                config.camera = CameraMode::parse(&args.next().unwrap_or_default())
                    .unwrap_or_else(|| {
                        fail("--camera wants dimetric, dimetric-south/west/north, isometric, isometric-south/west/north, oblique, side, across or terrarium-east/south/west/north")
                    });
            },
            "--view-depth" => {
                let depth: f32 = args.next().unwrap_or_default().parse()
                    .unwrap_or_else(|_| fail("--view-depth wants 1 to 1024 voxels"));
                if !depth.is_finite() || !(1.0..=1024.0).contains(&depth) {
                    fail("--view-depth wants 1 to 1024 voxels");
                }
                config.view_depth = Some(depth);
            },
            "--slab" => {
                if let Some(half) = args.next().and_then(|v| v.parse::<f32>().ok()) {
                    config.slab_half_height = half;
                }
            },
            "--seed" => {
                founding_explicit = true;
                seed_explicit = true;
                config.seed = args.next().and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| fail("--seed wants an explicit unsigned world seed"));
            },
            "--unchosen-seed" => unchosen_explicit = true,
            "--candidate-attempts" => {
                config.candidate_attempts = args.next().and_then(|v| v.parse::<u32>().ok())
                    .filter(|v| (1..=128).contains(v))
                    .unwrap_or_else(|| fail("--candidate-attempts wants an integer from 1 to 128"));
            },
            "--start" => {
                let value = args.next().unwrap_or_default();
                let mut fields = value.split(':').map(|field| field.parse::<u64>().ok());
                let (within, epochs, pick) = match (fields.next(), fields.next(), fields.next(), fields.next()) {
                    (Some(Some(within)), Some(Some(epochs)), None, _) => (within, epochs, None),
                    (Some(Some(within)), Some(Some(epochs)), Some(Some(site)), None) => (within, epochs, Some(site)),
                    _ => fail("--start wants WITHIN:EPOCHS or WITHIN:EPOCHS:SITE, all unsigned"),
                };
                let (Ok(within), Ok(epochs)) = (within.try_into(), epochs.try_into()) else {
                    fail("--start wants WITHIN:EPOCHS or WITHIN:EPOCHS:SITE, all unsigned")
                };
                config.start = Some(cosmograph::directing::interim::Start { within, epochs, pick });
            },
            "--rounds" => config.rounds = HostConfig::parse_rounds(&args.next().unwrap_or_default())
                .unwrap_or_else(|| fail("--rounds wants capped, waiting or continuous")),
            "--condition" => config.condition = true,
            "--drift" => config.world_rules.drift = true,
            "--no-drift" => config.world_rules.drift = false,
            "--draft" => config.world_rules.draft = true,
            "--no-draft" => config.world_rules.draft = false,
            "--sheet" => config.world_rules.sheet = true,
            "--no-sheet" => config.world_rules.sheet = false,
            "--climate" => config.world_rules.climate = true,
            "--regard" => config.world_rules.regard = true,
            "--no-regard" => config.world_rules.regard = false,
            "--exertion" => config.world_rules.exertion = true,
            "--daily" => config.daily = Some(true),
            "--no-daily" => config.daily = Some(false),
            "--real-time" => config.real_time = Some(true),
            "--no-real-time" => config.real_time = Some(false),
            "--rings" => {
                let value = args.next().unwrap_or_else(|| fail("--rings needs reach:minutes pairs or none"));
                config.rings = Some(HostConfig::parse_rings(&value)
                    .unwrap_or_else(|why| fail(&why)));
            }
            "--no-stock-death" => config.stock_death = None,
            "--stock-death" => {
                let share = args.next().unwrap_or_default();
                config.stock_death = Some(share.split_once('/').and_then(|(n, d)| {
                    let ratio: [u32; 2] = [n.parse().ok()?, d.parse().ok()?];
                    (ratio[1] > 0 && ratio[0] <= ratio[1]).then_some(ratio)
                }).unwrap_or_else(|| fail("--stock-death wants a share from 0 to 1, such as 1/20")));
            }
            "--hosting" => config.world_rules.hosting = true,
            "--learning" => config.world_rules.learning = true,
            "--no-learning" => config.world_rules.learning = false,
            "--culture" => {
                let share = args.next().and_then(|arg| {
                    let (n, d) = arg.split_once('/')?;
                    Some([n.parse::<u32>().ok()?, d.parse::<u32>().ok()?])
                }).filter(|[n, d]| *d > 0 && n <= d)
                    .unwrap_or_else(|| fail("--culture wants a share N/D from zero to one"));
                config.world_rules.learning = true;
                config.world_rules.drift = true;
                config.world_rules.absorb = Some(share);
            }
            "--mass-law" => config.world_rules.mass_law = true,
            "--dormancy" => config.world_rules.dormancy = true,
            "--no-dormancy" => config.world_rules.dormancy = false,
            "--limits" => config.world_rules.limits = true,
            "--no-limits" => config.world_rules.limits = false,
            "--rot" => config.world_rules.rot = true,
            "--no-rot" => config.world_rules.rot = false,
            "--inherit" => config.world_rules.inherit = true,
            "--no-inherit" => config.world_rules.inherit = false,
            "--inherited-variation" => {
                config.world_rules.inherited_variation = args.next()
                    .and_then(|v| v.parse::<u8>().ok()).filter(|n| *n <= 100)
                    .unwrap_or_else(|| fail("--inherited-variation wants a percent from 0 to 100"));
            }
            "--cohort-births" => config.world_rules.cohort_births = true,
            "--foreground-walks" => config.world_rules.foreground_walks = true,
            "--route-refusal-limit" => {
                config.world_rules.route_refusal_limit = Some(args.next()
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or_else(|| fail("--route-refusal-limit wants a count of refused edges")));
            }
            "--population-band" => {
                config.world_rules.population_band = Some(args.next()
                    .and_then(|v| v.parse::<u64>().ok()).filter(|&n| n > 0)
                    .unwrap_or_else(|| fail("--population-band wants a positive age width in ticks")));
            }
            "--no-spoilage" => config.world_rules.spoilage = false,
            "--no-repertoire" => config.world_rules.repertoire = false,
            "--no-categories" => config.world_rules.categories = false,
            "--no-guard" => config.world_rules.guard = false,
            "--no-mutualism" => config.world_rules.mutualism = false,
            "--no-detritus" => config.world_rules.detritus = false,
            "--no-nutrients" => config.world_rules.nutrients = false,
            "--turn" => config.world_rules.turn = Some(args.next().and_then(|v| v.parse::<i32>().ok())
                .filter(|bound| *bound >= 0)
                .unwrap_or_else(|| fail("--turn wants a bound in degrees, from 0 up"))),
            "--rounds-rules" => config.world_rules = WorldRules { drift: true, draft: true, sheet: true, ..config.world_rules },
            "--mode" => config.mode = Some(match args.next().as_deref() {
                Some("survival") => cosmograph::directing::readings::Mode::Survival,
                Some("creative") => cosmograph::directing::readings::Mode::Creative,
                _ => fail("--mode wants survival or creative"),
            }),
            "--population" => {
                founding_explicit = true;
                config.explicit_population = true;
                config.population = args
                    .next()
                    .and_then(|v| v.parse::<u64>().ok())
                    .filter(|v| *v > 0)
                    .unwrap_or_else(|| fail("--population wants a positive integer"));
            },
            "--ecology-rates" => {
                config.ecology_rates = Some(mesocosm_genet::HostConfig::parse_ecology_rates(
                    &args.next().unwrap_or_default())
                    .unwrap_or_else(|| fail("--ecology-rates wants stock or a1")));
            },
            "--capture" => capture = args.next().map(PathBuf::from),
            "--bookmark" => {
                let path = args.next().unwrap_or_else(|| fail("--bookmark requires a path and stretch name"));
                let name = args.next().unwrap_or_else(|| fail("--bookmark requires a stretch name"));
                if name.trim().is_empty() || config.bookmark.is_some() { fail("choose one named bookmark"); }
                config.bookmark = Some((PathBuf::from(path), name));
            }
            "--trace" => {
                let Some(path) = args.next().filter(|path| !path.starts_with("--")) else {
                    fail("--trace wants a path");
                };
                trace = Some(PathBuf::from(path));
            },
            "--no-trace" => no_trace = true,
            "--receipt" => receipt = args.next().map(PathBuf::from),
            "--replay" => replay = args.next().map(PathBuf::from),
            "--watch-site" => config.watch_site = Some(args.next().and_then(|s| s.parse().ok())
                .unwrap_or_else(|| fail("--watch-site needs a numeric site ID"))),
            "--watch" | "--enter-world" => {
                if config.watch.is_some() { fail("select a single world to enter or resume"); }
                config.enter_founding = arg == "--enter-world";
                config.watch = Some(args.next().map(PathBuf::from).unwrap_or_else(|| fail("missing saved world path")));
            },
            "--spatial" => match args.next().map(PathBuf::from) {
                Some(path) => config.spatial = Some(path),
                None => fail("--spatial wants authored physical input for admitted native bodies"),
            },
            "--spread" => match args.next().map(PathBuf::from) {
                Some(path) => config.spread = Some(path),
                None => fail("--spread wants explicit authored founding and spread steps"),
            },
            "--ecology-witness" => match args.next().map(PathBuf::from) {
                Some(path) => config.ecology_witness = Some(path),
                None => fail("--ecology-witness wants complete authored joint native witness inputs"),
            },
            "--ecology-candidate" => match args.next().map(PathBuf::from) {
                Some(path) => config.ecology_candidate = Some(path),
                None => fail("--ecology-candidate wants a complete explicit generated candidate and joint witness"),
            },
            "--graft" => match args.next().map(PathBuf::from) {
                Some(path) => config.graft = Some(path),
                None => fail("--graft wants a complete native Carry input for the played normative body"),
            },
            "--scenario" => {
                let path = args
                    .next()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| fail("--scenario wants a path"));
                match std::fs::read_to_string(&path) {
                    Ok(text) => config.scenario = Some(text),
                    Err(error) => fail(&format!("scenario: {}: {error}", path.display())),
                }
            },
            "--dev" => config.dev = true,
            "--paused" => config.start_paused = true,
            "--follow" => config.follow = args.next().and_then(|v| v.parse().ok()),
            "--play" => config.play = true,
            "--body-roster" => config.body_roster = true,
            "--habitat" => { founding_explicit = true; config.habitat_site = match args.next().as_deref() {
                Some("site") => true,
                Some("patch") => false,
                _ => fail("--habitat wants site or patch"),
            }; },
            "--body-proportions" => config.body_proportions = Some(match args.next().as_deref() {
                Some("varied") => true,
                Some("fixed") => false,
                _ => fail("--body-proportions wants varied or fixed"),
            }),
            "--body-founding" => config.body_founding = Some(args.next()
                .unwrap_or_else(|| fail("--body-founding wants a name or Drawn"))),
            "--curve" => curve = args.next().and_then(|v| v.parse().ok()),
            "--hour" => config.play_hour = args.next().and_then(|v| v.parse().ok())
                .filter(|hour: &u32| *hour < 24).unwrap_or_else(|| fail("--hour wants 0 to 23")),
            "--soil" => config.play_soil = args.next().and_then(|v| v.parse().ok())
                .filter(|percent: &u64| *percent > 0).unwrap_or_else(|| fail("--soil wants a percent above zero")),
            "--epoch" => config.play_epoch = Some(args.next().and_then(|v| v.parse().ok())
                .filter(|ticks: &u64| *ticks > 0).unwrap_or_else(|| fail("--epoch wants a tick count above zero"))),
            "--passing" => config.passing.enabled = true,
            "--no-passing" => config.passing.enabled = false,
            "--pass-ticks" => config.passing.max_ticks = args.next().and_then(|v| v.parse().ok())
                .filter(|ticks: &u64| *ticks > 0).unwrap_or_else(|| fail("--pass-ticks needs a positive tick limit")),
            "--pass-stretch-ms" => config.passing.stretch_ms = args.next().and_then(|v| v.parse().ok())
                .unwrap_or_else(|| fail("--pass-stretch-ms needs milliseconds")),
            "--input-hold-ms" => config.passing.hold_ms = args.next().and_then(|v| v.parse().ok())
                .unwrap_or_else(|| fail("--input-hold-ms needs milliseconds")),
            "--pass-through" => {
                let skip = args.next().unwrap_or_else(|| fail("--pass-through needs comma-separated reasons"));
                let stops = &mut config.passing.stop;
                for case in skip.split(',') {
                    match case {
                        "threat" => stops.threat = false,
                        "fight" => stops.fight = false,
                        "meal" => stops.meal = false,
                        "birth" => stops.birth = false,
                        "request" => stops.request = false,
                        "wound" => stops.wound = false,
                        "hunger" => stops.hunger = false,
                        _ => fail("unknown reason for --pass-through"),
                    }
                }
            },
            "--help" | "-h" => {
                println!("{HELP}");
                return;
            },
            other => eprintln!("ignoring unknown argument: {other}"),
        }
    }

    if !bench && !config.bench_world && config.watch.is_none() && config.spread.is_none()
        && config.ecology_candidate.is_none() && config.ecology_witness.is_none()
        && config.ecology_rates.is_none() && config.spatial.is_none() && config.graft.is_none()
        && replay.is_none() && curve.is_none()
    {
        config.play = true;
    }
    if let Some((out, name)) = &config.bookmark {
        if name.trim().is_empty() || out.exists() || trace.as_ref() == Some(out) || receipt.as_ref() == Some(out)
            || capture.as_ref() == Some(out) || bench || replay.is_some() {
            fail("save played history to a new bookmark path distinct from its trace");
        }
        if !config.enter_founding {
            config.parent_bookmark = config.watch.as_deref().map(played::history::input)
                .transpose().unwrap_or_else(|why| fail(&why)).flatten();
        }
    }
    if let Some(source) = &config.watch
        && [trace.as_ref(), receipt.as_ref(), capture.as_ref()].contains(&Some(source))
        && played::history::input(source).unwrap_or_else(|why| fail(&why)).is_some()
    {
        fail("choose a separate output file to preserve the original bookmark");
    }
    if config.watch_site.is_some() && !config.enter_founding { fail("--watch-site requires --enter-world"); }
    if seed_explicit && unchosen_explicit { fail("choose --seed or --unchosen-seed"); }
    if config.component_scene && !config.dev {
        fail("--component-scene is a --dev comparison backend");
    }
    if config.start_paused && !config.dev { fail("--paused requires --dev"); }
    if (config.body_roster || config.body_founding.is_some() || config.body_proportions.is_some()) && (!config.play || config.watch.is_some() || config.spread.is_some()
        || config.bench_world || config.ecology_candidate.is_some() || config.ecology_witness.is_some()
        || config.spatial.is_some() || config.graft.is_some() || replay.is_some() || bench) {
        fail("body founding options require a new --play world without another startup input");
    }
    if config.play && config.watch.is_none() && (config.spread.is_some() || config.bench_world
        || config.ecology_candidate.is_some() || config.ecology_witness.is_some()
        || config.spatial.is_some() || config.graft.is_some() || replay.is_some() || bench) {
        fail("--play uses generated physical placement and cannot combine with another startup input");
    }
    if no_trace && trace.is_some() { fail("--trace and --no-trace cannot be combined"); }
    if config.ecology_rates.is_some()
        && (config.bench_world || config.spread.is_some() || config.watch.is_some()
            || config.ecology_candidate.is_some()
            || config.spatial.is_some() || config.graft.is_some() || replay.is_some() || bench) {
        fail("--ecology-rates requires an ordinary generated world without a bench, candidate, resume, spread, replay, spatial or graft input");
    }
    if unchosen_explicit && (config.watch.is_some() || config.spread.is_some() || replay.is_some() || bench) {
        fail("--unchosen-seed requires an ordinary new generated world");
    }
    if config.ecology_candidate.is_some() && (config.watch.is_some() || config.spread.is_some()
        || config.ecology_witness.is_some() || config.spatial.is_some() || replay.is_some() || bench
        || founding_explicit || unchosen_explicit || config.start.is_some() || config.mode.is_some()) {
        fail("--ecology-candidate supplies its full founding, lifecycle and physical provider; competing startup inputs refuse");
    }
    if config.start.is_some() && (config.watch.is_some() || config.spread.is_some() || replay.is_some() || bench) {
        fail("--start requires an ordinary new generated world; authored spread declares its own start");
    }
    if let Some(why) = config.round_flags_refused(replay.is_some(), bench) { fail(why); }
    if config.mode.is_some() && (config.spread.is_some() || replay.is_some() || bench) {
        fail("--mode applies to ordinary new or watched worlds; authored spread declares its own mode");
    }
    if founding_editor && !seed_explicit {
        config.seed=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_else(|error|fail(&format!("world seed clock: {error}"))).as_nanos() as u64;
    }
    config.unchosen_seed = unchosen_explicit || (!seed_explicit && config.watch.is_none()
        && config.spread.is_none() && config.ecology_candidate.is_none() && replay.is_none() && !bench && !config.bench_world);
    if config.spread.is_some()
        && (config.watch.is_some() || replay.is_some() || bench || founding_explicit) {
        fail("--spread supplies its founding and cannot combine with --watch, --replay, --bench, --seed or --population");
    }
    if config.ecology_witness.is_some() && (config.watch.is_some() || config.spread.is_some()
        || config.spatial.is_some() || replay.is_some() || bench) {
        fail("--ecology-witness requires a new generated world and contains its own complete spatial provider");
    }
    if let Some(ticks) = curve {
        config.trace = trace;
        config.receipt = receipt;
        std::process::exit(match mesocosm_genet::app::curve(&config, ticks, 20) {
            Ok(()) => 0,
            Err(why) => { eprintln!("curve: {why}"); 1 },
        });
    }
    if let Some(path) = replay {
        std::process::exit(match played::replay(&path) {
            Ok((recorded, replayed)) if recorded == replayed => {
                println!("replay: hash {replayed:016x} (matches the recorded hash)");
                0
            },
            Ok((recorded, replayed)) => {
                println!(
                    "replay: hash {replayed:016x} (MISMATCH: the trace recorded {recorded:016x})"
                );
                1
            },
            Err(error) => {
                eprintln!("replay: {error}");
                1
            },
        });
    }

    if (bench || config.bench_world) && !sun_explicit { config.sun = mesocosm_genet::section::SunSource::Fixed; }
    if config.bench_world && (bench || config.spread.is_some() || config.ecology_candidate.is_some()
        || config.ecology_witness.is_some() || unchosen_explicit || replay.is_some()) {
        fail("--bench-world is an explicit dev world or watched save; it cannot combine with another founding path");
    }
    if bench_epoch_explicit && !config.bench_world { fail("--bench-epoch requires --bench-world"); }
    let stem = |default: PathBuf, bench_name: &str| {
        if bench {
            default.with_file_name(bench_name)
        } else {
            default
        }
    };
    config.capture =
        Some(capture.unwrap_or_else(|| stem(played::default_capture_path(), "scratch_bench.png")));
    config.receipt =
        Some(receipt.unwrap_or_else(|| stem(played::default_receipt_path(), "scratch_bench.json")));
    if !bench && !no_trace && (config.bookmark.is_none() || trace.is_some()) {
        config.trace = Some(trace.unwrap_or_else(played::default_trace_path));
    }
    if bench && !size_explicit {
        config.width = 1280;
        config.height = 900;
    }
    let result = if bench {
        mesocosm_genet::app::bench::run(config, founding_editor)
    } else {
        Host::run(config).map_err(Into::into)
    };
    match result {
        Ok(code) => std::process::exit(code),
        Err(error) => fail(&format!("host failed: {error}")),
    }
}

fn fail(why: &str) -> ! {
    eprintln!("{why}");
    std::process::exit(1);
}
