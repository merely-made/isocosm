use super::{HostConfig, Runtime};
use mesocosm_runtime::continuation::Rounds;

#[cfg(test)]
fn a1_setup(founded: mesocosm_runtime::Founded,
    affinity: Option<cosmograph::rules::Affinity>)
    -> Result<mesocosm_runtime::runtime::ecology::Setup, mesocosm_runtime::runtime::ecology::GeneratedSetupError> {
    a1_setup_with(founded, affinity, super::config::WorldRules::default())
}

fn a1_setup_with(mut founded: mesocosm_runtime::Founded,
    affinity: Option<cosmograph::rules::Affinity>, rules: super::config::WorldRules)
    -> Result<mesocosm_runtime::runtime::ecology::Setup, mesocosm_runtime::runtime::ecology::GeneratedSetupError> {
    if affinity.is_some() {
        return Err(mesocosm_runtime::runtime::ecology::GeneratedSetupError::Invalid("--ecology-rates a1 cannot be combined with the authored pack affinity; remove that affinity before selecting A1".into()));
    }
    let mut founding = founded.genesis.founding.clone()
        .ok_or_else(|| mesocosm_runtime::runtime::ecology::GeneratedSetupError::Invalid("--ecology-rates a1 requires an ordinary generated founding".into()))?;
    founding.ecology_rates = cosmograph::ecology::Rates::A1;
    if rules.mass_law { founding.mass_law = Some(cosmograph::ecology::MassLaw::default()); }
    if rules.dormancy { founding.dormancy = Some(cosmograph::rules::Dormancy::flat()); }
    if rules.limits { founding.limits = Some(cosmograph::ecology::Limits::default()); }
    if rules.rot { founding.rot = Some(cosmograph::ecology::Rot { decomposer_bites: Some(cosmograph::ecology::DECOMPOSER_BITES), ..Default::default() }); }
    if rules.spoilage { founding.spoilage = Some(cosmograph::ecology::Spoilage::default()); }
    if rules.repertoire { founding.repertoire = Some(cosmograph::repertoire::Repertoire::default()); }
    if rules.categories { founding.categories = Some(cosmograph::ecology::Categories::default()); }
    if rules.guard { founding.guard = Some(cosmograph::ecology::Guard::default()); }
    if rules.mutualism { founding.mutualism = Some(cosmograph::ecology::Mutualism::default()); }
    if rules.detritus { founding.detritus = Some(cosmograph::ecology::Detritus::default()); }
    if rules.nutrients { founding.nutrients = Some(cosmograph::ecology::Nutrients::default()); }
    founding.inherit = rules.inherit;
    founding.inherited_variation = rules.inherited_variation;
    founding.cohort_births = rules.cohort_births;
    founding.population_bands = rules.population_band.map(|age_band| cosmograph::band::Banding { age_band });
    founded.genesis = founding.generate().map_err(mesocosm_runtime::runtime::ecology::GeneratedSetupError::Invalid)?;
    rules.apply(&mut founded.genesis).map_err(mesocosm_runtime::runtime::ecology::GeneratedSetupError::Invalid)?;
    let mut setup = mesocosm_runtime::runtime::ecology::Setup::generated_classified(
        founded, cosmograph::Execution::Individuals)?;
    setup.rules = rules;
    Ok(setup)
}

#[cfg(test)]
pub(super) fn a1_setup_with_for_tests(founded: mesocosm_runtime::Founded, rules: super::config::WorldRules)
    -> Result<mesocosm_runtime::runtime::ecology::Setup, mesocosm_runtime::runtime::ecology::GeneratedSetupError> {
    a1_setup_with(founded, None, rules)
}

fn candidate_seed(base: u64, attempt: u32) -> u64 {
    let mut value = base.wrapping_add(u64::from(attempt).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

#[derive(Debug)]
struct SelectedA1<T> { setup: T, seed: u64, attempts: u32 }

fn select_a1_candidate<T>(
    base_seed: u64,
    attempt_cap: u32,
    permit_search: bool,
    population: u64,
    mut prepare: impl FnMut(u64) -> Result<T,
        mesocosm_runtime::runtime::ecology::GeneratedSetupError>,
) -> Result<SelectedA1<T>, mesocosm_runtime::runtime::ecology::GeneratedSetupError> {
    use mesocosm_runtime::runtime::ecology::GeneratedSetupError as CandidateError;
    if permit_search && !(1..=128).contains(&attempt_cap) {
        return Err(CandidateError::Invalid("A1 candidate cap must be from 1 to 128".into()));
    }
    let attempts = if permit_search { attempt_cap } else { 1 };
    for index in 0..attempts {
        let seed = if index == 0 { base_seed } else { candidate_seed(base_seed, index) };
        eprintln!("A1 candidate {}/{attempts}: seed {seed}, population {population}.", index + 1);
        match prepare(seed) {
            Ok(setup) => return Ok(SelectedA1 { setup, seed, attempts: index + 1 }),
            Err(CandidateError::MissingViableConsumerFood) => {
                if !permit_search { return Err(CandidateError::MissingViableConsumerFood); }
                if index + 1 < attempts {
                    eprintln!("A1 candidate seed {seed} lacks a viable consumer and food target; trying the next candidate.");
                } else {
                    eprintln!("A1 candidate seed {seed} lacks a viable consumer and food target; candidate limit reached.");
                }
            }
            Err(CandidateError::MissingPlayedPlacement) => {
                if !permit_search { return Err(CandidateError::MissingPlayedPlacement); }
                eprintln!("A1 candidate seed {seed} has no declared stand for its controlled body.");
            }
            Err(CandidateError::WitnessIncomplete(message)) => {
                if !permit_search { return Err(CandidateError::Invalid(message)); }
                eprintln!("A1 candidate seed {seed} ran its witness but {message}; trying the next candidate.");
            }
            Err(error @ CandidateError::Invalid(_)) => return Err(error),
        }
    }
    Err(CandidateError::Invalid(format!(
        "no A1 candidate met the requested food/placement conditions after {attempts} candidate(s)")))
}

pub(super) fn generated(config: &HostConfig, affinity: Option<cosmograph::rules::Affinity>) -> Result<Runtime, String> {
    let mut runtime = generated_world(config, affinity)?;
    if config.world_rules.hosting { runtime.seed_microbe()?; }
    Ok(runtime)
}

fn generated_world(config: &HostConfig, affinity: Option<cosmograph::rules::Affinity>) -> Result<Runtime, String> {
    if config.ecology_rates.is_some()
        && (config.bench_world || config.ecology_candidate.is_some()
            || config.watch.is_some()
            || config.spread.is_some() || config.spatial.is_some() || config.graft.is_some()) {
        return Err("--ecology-rates requires an ordinary generated world without a bench, candidate, resume, spread, spatial or graft input".into());
    }
    if config.play {
        return play(config, affinity);
    }
    if config.bench_world {
        let mut founded = mesocosm_runtime::Founded::generated_with_affinity(config.seed, config.population, affinity)?;
        founded.genesis.rules.epoch_ticks = config.bench_epoch;
        if let Some(start) = config.start { founded.start = start; }
        if let Some(mode) = config.mode { founded.mode = mode; }
        mesocosm_runtime::world_rules::WorldRules { dormancy: false, limits: false, rot: false, spoilage: false, repertoire: false, categories: false, guard: false, mutualism: false, detritus: false, nutrients: false, inherit: false, ..config.world_rules }.apply(&mut founded.genesis)?;
        return Runtime::bench(founded, config.ticks_per_second);
    }
    if let Some(path) = &config.ecology_candidate {
        let setup = read_setup(path)?;
        return setup.offer(config.ticks_per_second);
    }
    let seed = if config.unchosen_seed {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map_err(|why| why.to_string())?.as_nanos() as u64
    } else { config.seed };
    if config.ecology_witness.is_none()
        && config.ordinary_ecology_rates() == cosmograph::ecology::Rates::A1 {
        let began = std::time::Instant::now();
        let selected = select_a1_candidate(seed, config.candidate_attempts, config.unchosen_seed, config.population,
            |candidate| {
            let mut founded = mesocosm_runtime::Founded::generated_with_affinity(candidate, config.population, affinity.clone())
                .map_err(mesocosm_runtime::runtime::ecology::GeneratedSetupError::Invalid)?;
            if let Some(start) = config.start { founded.start = start; }
            if let Some(mode) = config.mode { founded.mode = mode; }
            let setup = a1_setup_with(founded, affinity.clone(), config.world_rules)?;
            eprintln!("A1 preflight accepted seed {candidate}; running full ecology witness.");
            setup.offer_with_progress(config.ticks_per_second, &mut |tick, horizon| {
                if tick % 10 == 0 || tick == horizon {
                    eprintln!("A1 ecology witness: live tick {tick}/{horizon} completed.");
                }
                if tick == horizon { eprintln!("A1 ecology witness: validating native history."); }
            }).map_err(|message| if message.starts_with("joint ecology witness is incomplete")
                || message.contains("found no habitable site") {
                mesocosm_runtime::runtime::ecology::GeneratedSetupError::WitnessIncomplete(message)
            } else { mesocosm_runtime::runtime::ecology::GeneratedSetupError::Invalid(message) })
        }).map_err(|error| match error {
            mesocosm_runtime::runtime::ecology::GeneratedSetupError::Invalid(message)
                | mesocosm_runtime::runtime::ecology::GeneratedSetupError::WitnessIncomplete(message) => message,
            mesocosm_runtime::runtime::ecology::GeneratedSetupError::MissingViableConsumerFood =>
                "The played creature has no food within reach.".into(),
            mesocosm_runtime::runtime::ecology::GeneratedSetupError::MissingPlayedPlacement =>
                "candidate has no declared physical stand".into(),
        })?;
        let runtime = selected.setup;
        eprintln!("A1 ecology witness accepted seed {} after {} candidate(s) in {:.3}s.",
            selected.seed, selected.attempts, began.elapsed().as_secs_f64());
        return Ok(runtime);
    }
    let mut founded = mesocosm_runtime::Founded::generated_with_affinity(seed, config.population, affinity.clone())?;
    if let Some(start) = config.start { founded.start = start; }
    if let Some(mode) = config.mode { founded.mode = mode; }
    let path = config.ecology_witness.as_ref()
        .ok_or("new generated world requires --ecology-witness with complete authored witness inputs")?;
    let setup = read_setup(path)?;
    if let Some(rates) = config.ecology_rates {
        let mut founding = founded.genesis.founding.clone()
            .ok_or("--ecology-rates requires a generated founding")?;
        founding.ecology_rates = rates;
        founded.genesis = founding.generate()?;
    }
    founded.genesis.rules.ecology_witness = Some(setup.specification.clone());
    if setup.founded != founded {
        return Err("ecology witness names another generated candidate, seed, or lifecycle configuration".into());
    }
    setup.offer(config.ticks_per_second)
}

use mesocosm_runtime::{Founded, runtime::LineageStart};

pub(super) fn play_founding(config: &HostConfig, seed: u64) -> Result<Founded, String> {
    let mut draft = cosmograph::Founding::starter(seed);
    draft.stock_death = config.stock_death;
    if let Some(real_time) = config.real_time { draft.real_time = real_time; }
    if config.daily == Some(false) {
        if config.rings.is_some() { return Err("Rings need daily populations.".into()); }
        draft.daily = None;
    } else if config.daily == Some(true) || config.rings.is_some() {
        let daily = draft.daily.get_or_insert_with(Default::default);
        if let Some(rings) = &config.rings { daily.rings.clone_from(rings); }
    }
    if config.explicit_population || config.population != cosmograph::Founding::default().population {
        draft.population = config.population;
    }
    let rules = config.world_rules;
    if !rules.dormancy { draft.dormancy = None; }
    if !rules.limits { draft.limits = None; }
    if !rules.rot { draft.rot = None; }
    if !rules.spoilage { draft.spoilage = None; }
    if !rules.repertoire { draft.repertoire = None; }
    if !rules.categories { draft.categories = None; }
    if !rules.guard { draft.guard = None; }
    if !rules.mutualism { draft.mutualism = None; }
    if !rules.detritus || !rules.categories { draft.detritus = None; }
    if !rules.nutrients { draft.nutrients = None; }
    draft.mass_law = rules.mass_law.then(Default::default);
    draft.inherit = rules.inherit;
    draft.inherited_variation = rules.inherited_variation;
    draft.cohort_births = rules.cohort_births;
    draft.population_bands = rules.population_band.map(|age_band| cosmograph::band::Banding { age_band });
    if let Some(bodies) = &mut draft.bodies {
        if let Some(selection) = config.body_founding.as_deref() {
            bodies.roster = selection != "Drawn";
            bodies.founding = bodies.roster.then(|| selection.to_string());
        } else if config.body_roster {
            bodies.roster = true;
            bodies.founding = None;
        }
        if let Some(varied) = config.body_proportions {
            bodies.proportions = varied;
            bodies.limb_scale = if varied { [1, 2] } else { [0, 0] };
        }
    }
    let mut founded = Founded::configured(draft, rules, config.habitat_site, config.play_hour, config.play_soil)?;
    if let Some(start) = config.start { founded.start = start; }
    if let Some(mode) = config.mode { founded.mode = mode; }
    if let Some(epoch) = config.play_epoch { founded.genesis.rules.epoch_ticks = epoch; }
    Ok(founded)
}

fn play(config: &HostConfig, affinity: Option<cosmograph::rules::Affinity>) -> Result<Runtime, String> {
    if affinity.is_some() {
        return Err("--play cannot be combined with an authored pack affinity".into());
    }
    let seed = if config.unchosen_seed {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map_err(|why| why.to_string())?.as_nanos() as u64
    } else { config.seed };
    let founded = play_founding(config, seed)?;
    let session = cosmograph::Session::new(founded.genesis.clone(), cosmograph::Execution::Grouped)?;
    let start = LineageStart::prepare(session, founded.start, founded.mode, founded.pace)?;
    let runtime = start.play(founded, config.ticks_per_second)?;
    eprintln!("play: seed {seed}, epoch {} ticks, {} ticks a second, starting at {}:00, soil {}%.",
        runtime.sim().genesis().rules.epoch_ticks, config.ticks_per_second, config.play_hour, config.play_soil);
    if let Some(id) = runtime.critter() {
        let site = runtime.played().and_then(|e| e.resident_site()).ok_or("Missing starting site.")?;
        eprintln!("Member {id} at site {site} detects {} possible food targets.", runtime.local_food().len());
    } else {
        eprintln!("Watching the lineage: nobody has a stand at this home.");
    }
    Ok(runtime.with_max_steps(1).with_background())
}

fn read_setup(path: &std::path::Path) -> Result<mesocosm_runtime::runtime::ecology::Setup, String> {
    let bytes = std::fs::read(path).map_err(|why| why.to_string())?;
    serde_json::from_slice(&bytes).map_err(|why| why.to_string())
}

#[cfg(test)]
#[path = "startup_tests.rs"]
mod tests;

pub(super) fn configured(config: &HostConfig, authored: &mesocosm_runtime::Authored) -> Result<Runtime,String> {
    if config.watch.is_some() && (config.start.is_some() || config.unchosen_seed) {
        return Err("a resumed run already has its native founding and start".into());
    }
    if config.spread.is_some() && (config.start.is_some() || config.mode.is_some() || config.unchosen_seed) {
        return Err("authored spread supplies its own seed, start and viewing mode".into());
    }
    if let Some(why) = config.round_flags_refused(false, false) { return Err(why.into()); }
    let mut runtime = match (&config.watch, &config.spread) {
            (Some(_), Some(_)) => {
                Err("authored spread founding cannot replace a resumed run".into())
            },
            (_, Some(path)) => std::fs::read(path)
                .map_err(|why| why.to_string())
                .and_then(|bytes| {
                    serde_json::from_slice::<mesocosm_runtime::author_spread::Setup>(&bytes)
                        .map_err(|why| why.to_string())
                })
                .and_then(|setup| Runtime::from_authored_spread(&setup, config.ticks_per_second)),
            (Some(path), None) if config.enter_founding => std::fs::read(path)
                .map_err(|why| format!("{}: {why}", path.display()))
                .and_then(|bytes| Runtime::enter_founding_at(&bytes, config.ticks_per_second, config.mode, config.watch_site)),
            (Some(path), None) => {
                if let Some(book) = &config.parent_bookmark {
                    let save = cosmograph_host::history::History::beside(path)?.export(book)?;
                    Runtime::resume_world(save, config.ticks_per_second, config.mode)
                } else {
                    crate::played::resume_with_mode(path, config.ticks_per_second, config.mode)
                }
            },
            (None, None) => generated(config, authored.affinity().cloned()),
        }?;
    if config.play || config.watch.is_some() {
        runtime.configure_passing(config.passing);
    }
    if config.rounds != Rounds::Capped || config.condition { runtime.set_rounds(config.rounds, config.condition); }
    Ok(runtime)
}
