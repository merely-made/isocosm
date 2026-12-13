// Copyright 2026 Mark Alan Boykin
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// SPDX-License-Identifier: MPL-2.0

//! Runs Mesocosm in a window over a native Cosmograph session.
//!
//! ```text
//! cargo run -p mesocosm-genet
//! cargo run -p mesocosm-genet -- --replay <trace>
//! cargo run -p mesocosm-genet -- --watch <trace>
//! cargo run -p mesocosm-genet -- --scenario <scenario>
//! ```
//!
//! E or a click points out a site or a body. Right click or Q opens directions
//! and the critter's current alternative acts. S speciates its line.
//! At a checkpoint the keys narrow to Enter
//! (carry on) and T (take the body on offer); at the boundary the board's Tab
//! and R pick and commit an offer. See `--help` for the rest.
//!
//! `--replay` is headless: it loads a recorded save, replays it through the
//! runtime, and exits 1 when the hash it lands on differs from the recorded
//! one. `--watch` takes the save up where it stands and plays on in the
//! window (786). With nothing named, the trace, receipt and capture go to scratch
//! names under `<Code>/testing/mesocosm/`, never the golden fixture.

use std::path::PathBuf;

use mesocosm_genet::section::{BodyMode, CameraMode, TerrainStyle};
use mesocosm_genet::{Host, HostConfig, WorldRules, played};

fn main() {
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
                // An optional third field picks the start site (case 1211).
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
            "--draft" => config.world_rules.draft = true,
            "--sheet" => config.world_rules.sheet = true,
            "--climate" => config.world_rules.climate = true,
            "--regard" => config.world_rules.regard = true,
            "--exertion" => config.world_rules.exertion = true,
            "--hosting" => config.world_rules.hosting = true,
            "--learning" => config.world_rules.learning = true,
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
            "--spoilage" => config.world_rules.spoilage = true,
            "--repertoire" => config.world_rules.repertoire = true,
            "--categories" => config.world_rules.categories = true,
            "--guard" => config.world_rules.guard = true,
            "--mutualism" => config.world_rules.mutualism = true,
            "--detritus" => config.world_rules.detritus = true,
            "--nutrients" => config.world_rules.nutrients = true,
            "--turn" => config.world_rules.turn = Some(args.next().and_then(|v| v.parse::<i32>().ok())
                .filter(|bound| *bound >= 0)
                .unwrap_or_else(|| fail("--turn wants a bound in degrees, from 0 up"))),
            // Only the three rules of the rounds: flags given before it stay set.
            "--rounds-rules" => config.world_rules = WorldRules { drift: true, draft: true, sheet: true, ..config.world_rules },
            "--mode" => config.mode = Some(match args.next().as_deref() {
                Some("survival") => cosmograph::directing::readings::Mode::Survival,
                Some("creative") => cosmograph::directing::readings::Mode::Creative,
                _ => fail("--mode wants survival or creative"),
            }),
            "--population" => {
                founding_explicit = true;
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
            "--epoch" => config.play_epoch = args.next().and_then(|v| v.parse().ok())
                .filter(|ticks: &u64| *ticks > 0).unwrap_or_else(|| fail("--epoch wants a tick count above zero")),
            "--help" | "-h" => {
                println!("{HELP}");
                return;
            },
            other => eprintln!("ignoring unknown argument: {other}"),
        }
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
    if !bench && !no_trace {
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

const HELP: &str = "\
mesocosm-genet: run Mesocosm in a window over a native Cosmograph session

  --frames N      run N frames and exit
  --render-scale N  draw the viewport at 1/N resolution, nearest scaled (1..8, default 1)
  --size WxH      initial window size in logical pixels (default 960x540)
  --seed N        world seed
  --play          a playable world: founds at once, no ecology witness
  --body-roster   use the historical authored roster for a new play world
  --body-founding NAME  new-play body roster (default SpacedRoster; Drawn uses random recipes)
  --body-proportions varied|fixed  native proportions (ordinary play: varied; explicit presets: fixed)
  --habitat site|patch  new-play territory (default: the whole native site)
  Camera: +/- zoom; O whole-site overview/return; Z/V turn; C section view;
          Y cycles overview, over the shoulder and first person
  --epoch N       play epoch ticks (default 60)
  --hour H        play world's starting hour, 0 to 23 (default 7)
  --soil P        play world's founding soil, percent (default 100)
  --candidate-attempts N  cap unchosen A1 structural candidates (default 128, max 128)
  --unchosen-seed use the native clock-sourced new-world seed (ordinary default)
  --curve N       run N headless demo steps; save explicit --trace and --receipt outputs
  --start W:E     wait at most W epochs for habitability, then add E epochs
                  W:E:SITE also picks the start site, in the lineage's
                  range or one route step beyond it
  --rounds MODE   capped (default), waiting for a call, or continuous: how a round runs past its span
  --condition     each epoch's par is the matter the line left alone would hold; beat it to end the round
  --drift         world rule: a lineage's template moves to its members' average at a boundary
  --draft         world rule: the player drafts one pick a round within a budget
  --sheet         world rule: show what a grown body would be beside each offer
  --rounds-rules  --drift, --draft and --sheet together
  --climate       world rule: temperature, and upkeep that rises outside a body's comfort band
  --regard        world rule: lineages you come to know, and their regard for you, which starts a bond
  --exertion      world rule: chosen acts past a body's ease in a span spend matter
  --hosting       world rule: a microbe lineage you can hold; it rots dead matter and enters bodies
  --culture N/D   enable learning and drift; absorb N/D of new practice once per boundary
  --learning      world rule: members learn (it founds each deciding lineage a policy)
  --mass-law      world rule: upkeep, meals, life and breeding scale with a body's adult mass (3/4 and 1/4 powers)
  --dormancy      the default for a new generated A1 world, accepted as a no-op alias: producers' young lie dormant as
                  seeds, waking by season where the site is not crowded (a crowding brake)
  --no-dormancy   found a new generated A1 world without the crowding brake
  --limits        the default for a new generated A1 world, accepted as a no-op alias: consumers (grazers, predators,
                  omnivores and decomposers) feed only while not full and breed only below a per-site ceiling
  --no-limits     found a new generated A1 world without the consumers' limits
  --rot           the default for a new generated A1 world, accepted as a no-op alias: dead bodies give a slow
                  share of their matter to the site's soil, without a decomposer
  --no-rot        found a new generated A1 world without rot
  --inherit       the default for a new generated A1 world, accepted as a no-op alias: young grow from their line's
                  current recipe, so a revision or drift the line took passes down to its young
  --inherited-variation PERCENT   vary inherited body regions in a new generated A1 world
  --cohort-births                count routine far births in their cohorts (requires --population-band)
  --foreground-walks             the round's foreground walks bodies in view; the tick does not (E10)
  --route-refusal-limit COUNT    a food route search ends with no route after this many refused edges (E10)
  --population-band TICKS        fold the far population by age bands in a new generated A1 world
  --no-inherit    found a new generated A1 world whose young copy their parent, as before
  --spoilage      world rule (off unless asked): a dead body's flesh is fresh, then aged, then toxic with time since
                  death, and a mouth that eats what it does not tolerate (toxic flesh, decomposer flesh) takes harm
                  instead of being refused
  --repertoire    world rule (off unless asked): runnable catalog parts that act at the meal (mouths, tolerance organs)
                  become kinds the world declares, which lines reach by editing and drift; no line is founded with one
  --categories    world rule (off unless asked): tough plant matter (stalk, trunk, root) harms a mouth with no grinding
                  instead of being refused, and dead matter is classed litter, wood or carrion, each taken by the
                  mouths that take it; wood rots as fast as the rest
  --guard         world rule (off unless asked): defence and counter-defence. A part's armour resists a bite by the
                  mouth's attack, a spined part wounds its eater, a body with glands harms what eats it, unless the
                  eater tolerates it; each costs cells and a standing rent of matter. Lowered catalog parts carry them
  --mutualism     world rule (off unless asked): a producer line and a decomposer line at one site trade soil for
                  tissue, each paying only while the other does; a line that stops giving stops receiving. Lowered
                  catalog exchange parts carry it (a decomposer line has no recipe to edit yet, so only plants take one)
  --detritus      world rule (off unless asked; needs --categories): an animal's meal leaves a share of what it took at
                  its site as dung, a dead stock of its own that a dead-stock mouth not limited to other classes (a
                  decomposer's root, a lowered dung mouth) takes and that rot returns to the soil
  --nutrients     world rule (off unless asked): the ground holds two nutrients, a producer needs both in a fixed
                  proportion that differs by line and fixes only as far as the scarcer allows, and what returns to
                  the ground is sorted back in the proportion it was drawn; a producer short of one declines by
                  upkeep. Lowered scarce-uptake organs draw the nutrient a site holds least of
  --turn N        let a holder of the world turn its temperature up to N degrees (needs --climate)
                  (the round flags apply to an ordinary new generated world, like --start)
  --mode MODE     survival or creative, using the native view
  --population N  founding population (default: the founding's own)
  --ecology-rates RATE  a1 (ordinary default) or stock (requires an authored witness)
  --bodies MODE   smooth (default, contact gait), voxels, hybrid (live near, images far), boxes or capsules
  --body-budget N maximum detailed bodies in the section
  --body-light N  body light scale, sun and ambient (default 1 matches terrain, zero is dark)
  --light-step Q  hybrid sun quantum, 0 for exact (default 1/32)
  --body-display E  default body style: srgb (baseline) or neutral (Neutral tonemap, 2.2 curve)
  --sun S         sky light: fixed (bench default), sim (play default) or a tick number
  --terrain-style MODE  auto (habitat), classic or habitat
  --camera MODE   dimetric (default), dimetric-south/west/north, isometric, isometric-south/west/north, oblique, side, across, terrarium-east/south/west/north
  --slab H        view half-height in voxels (automatic at world entry)
  --view-depth D  visible depth, 1..1024 voxels (default: surface frame or 16 for sections)
  --capture PATH  write the final frame as a PNG
  --trace PATH    write the session's save as the trace
  --no-trace      omit the session save (default behavior remains enabled)
  --receipt PATH  write the run's receipt
  --replay PATH   replay a recorded save headlessly and check its hash
  --enter-world PATH  join an unplayed Cosmograph save as a watcher at its saved tick
  --watch-site ID  select the starting site with --enter-world
  --watch PATH    take a recorded save up and play on in the window
  --spatial PATH  load explicit authored poses and operation geometry
  --graft PATH    apply an explicit native Carry input after spatial admission
  --spread PATH   found from explicit native stocks/rules and logged author spread steps
  --ecology-witness PATH  require one authored joint native witness before a new-world offer
  --ecology-candidate PATH  supply complete authored generated rules, lifecycle and joint witness
  --scenario PATH drive the run from a text scenario and exit 1 if it fails
  --founding-editor  open the native world and lineage editor (default without arguments)
  --bench         open the bench over a native session (1280x900)
  --bench-world   play an explicit dev world through the core and Assembly
  --component-scene compare native component scene storage; requires --dev
  --bench-epoch N dev-world epoch ticks (default 60); requires --bench-world
  --dev           enable the dev lane and its keys (DT1, DT2, DT3)
  --paused        start the dev clock paused before window warmup; requires --dev
  --follow ID     start the camera on this body (presentation only)

--capture, --trace and --receipt default to scratch names under
<Code>/testing/mesocosm/, never the golden ps1_played.* fixture.
--no-trace omits the save output; it cannot be combined with --trace.

controls: click or E/Space point out, right click or Q direct the creature,
  S speciate, arrows pan, Z/V rotate, C surface/section, Esc quit
in the direction panel: Up/Down select, Enter or click the panel confirms,
  Escape closes it. Suggest an act shows the creature's available alternatives.
at a checkpoint the keys narrow:
  Enter  carry on (keep the parent, take the first heir, close the boundary)
  T      take the body on offer
  Tab    at a loss with several heirs, move among them; Enter takes the chosen one
at any time in a round (a refusal shows in the vitals notice):
  W      stop directing and watch the critter while the world runs
  D      call the round (waiting or continuous, once the span has passed)
  A      extend a capped round past its span, once
  H      forfeit the round when no body of the line is left
at the boundary the trait board comes up:
  Tab    move among the offers
  R      commit the selected offer
when the lineage or authored global world ends, or while watching:
  Up/Down or Tab select a visible body, a start (a lineage and a
  site; a fringe one is a journey), Watch, or New World
  Enter or click the pane applies the selected choice; W watches, N requests
  a new world. At New World, E opens the lineage editor. Esc saves the configured trace and quits; a new run starts
  separately through the startup flags, and --watch PATH resumes this world.
  At a pending new-world request, W cancels the request and keeps watching.
with --dev, host-only keys (none reaches the session's log):
  P pause, . step, , step ten, [ ] speed, N/B follow next/previous, M follow
  the played body, I inspect parts, J/L walk them, U clear
and four dev intents, which do enter the log and mark the run assisted:
  X end the epoch, F force a birth, K kill, G place matter
  (the runtime refuses F and K until native has a command for them)

a scenario is one verb a line (blank lines and # comments skipped):
  act NAME        a key letter above, or follow ID, follow-nearest, demo STEPS,
                  view-overview, view-over-the-shoulder, view-first-person
  settle N        pump N frames
  wait [CAP]      hold until the host reports quiet
  assert text S   S is on a chrome lane that is on screen
  assert snap F OP V   hash, mode, camera, view, eye, tick, steps, frames, dev,
                  dev-intents, assisted, queued, controlled, follow, site,
                  living, checkpoint, boundary, fault, paused, inspecting
  assert event S  S is in what the runtime answered
  capture NAME    a PNG, at NAME if it is a path or beside the fixtures if not
  log WORDS       into the run's log";
