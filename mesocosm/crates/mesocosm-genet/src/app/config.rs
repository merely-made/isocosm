use std::path::PathBuf;

use mesocosm_runtime::continuation::Rounds;

use crate::section::{self, CameraMode};

#[derive(Clone, Debug)]
pub struct HostConfig {
    pub bench_world: bool,
    pub component_scene: bool,
    pub bench_epoch: u64,
    pub play: bool,
    pub body_roster: bool,
    pub body_founding: Option<String>,
    pub body_proportions: Option<bool>,
    pub habitat_site: bool,
    pub play_epoch: Option<u64>,
    pub passing: mesocosm_runtime::Passing,
    pub play_hour: u32,
    pub play_soil: u64,
    pub daily: Option<bool>,
    pub real_time: Option<bool>,
    pub rings: Option<Vec<cosmograph::population::dynamics::Ring>>,
    pub stock_death: Option<[u32; 2]>,
    pub seed: u64,
    pub unchosen_seed: bool,
    pub candidate_attempts: u32,
    pub start: Option<cosmograph::directing::interim::Start>,
    pub mode: Option<cosmograph::directing::readings::Mode>,
    pub population: u64,
    pub explicit_population: bool,
    pub ticks_per_second: u32,
    pub round_speed: cosmograph_host::drive::Speed,
    pub render_scale: u32,
    pub width: u32,
    pub height: u32,
    pub frames: Option<u32>,
    pub capture: Option<PathBuf>,
    pub trace: Option<PathBuf>,
    pub parent_bookmark: Option<cosmograph_host::history::Bookmark>,
    pub bookmark: Option<(PathBuf, String)>,
    pub receipt: Option<PathBuf>,
    pub scenario: Option<String>,
    pub slab_half_height: f32,
    pub camera: CameraMode,
    pub view_depth: Option<f32>,
    pub terrain_style: section::TerrainStyle,
    pub body_mode: section::BodyMode,
    pub body_budget: usize,
    pub body_light: f32,
    pub insides: bool,
    pub shadows: bool,
    pub ambient_occlusion: f32,
    pub light_step: f32,
    pub body_display: isometer::BodyDisplay,
    pub sun: section::SunSource,
    pub dev: bool,
    pub start_paused: bool,
    pub follow: Option<u64>,
    pub watch: Option<PathBuf>,
    pub enter_founding: bool,
    pub watch_site: Option<u64>,
    pub spatial: Option<PathBuf>,
    pub graft: Option<PathBuf>,
    pub spread: Option<PathBuf>,
    pub ecology_witness: Option<PathBuf>,
    pub ecology_candidate: Option<PathBuf>,
    pub ecology_rates: Option<cosmograph::ecology::Rates>,
    pub rounds: Rounds,
    pub condition: bool,
    pub world_rules: WorldRules,
}

pub use mesocosm_runtime::world_rules::WorldRules;

impl HostConfig {
    pub fn round_flags_refused(&self, replay: bool, bench: bool) -> Option<&'static str> {
        let set = self.rounds != Rounds::Capped || self.condition || self.world_rules != WorldRules::generated()
            || self.daily.is_some() || self.real_time.is_some() || self.rings.is_some()
            || self.stock_death != Some(cosmograph::rules::Hosting::DIE);
        (set && (self.watch.is_some() || self.spread.is_some() || self.ecology_candidate.is_some()
            || self.ecology_witness.is_some() || replay || bench)).then_some(
            "--rounds, --condition, --drift, --no-drift, --draft, --no-draft, --sheet, --no-sheet, --climate, --regard, --no-regard, --exertion, --hosting, --daily, --no-daily, --rings, --real-time, --no-real-time, --stock-death, --no-stock-death, --learning, --no-learning, --mass-law, --dormancy, --no-dormancy, --limits, --no-limits, --rot, --no-rot, --inherit, --no-inherit, --inherited-variation, --cohort-births, --foreground-walks, --route-refusal-limit, --population-band, --no-spoilage, --no-repertoire, --no-categories, --no-guard, --no-mutualism, --no-detritus, --no-nutrients and --turn require an ordinary new generated world; \
a resumed save, authored spread, candidate, witness, replay or bench declares its own")
    }

    pub fn parse_rings(value: &str) -> Result<Vec<cosmograph::population::dynamics::Ring>, String> {
        use cosmograph::population::dynamics::Ring;
        if value.trim().is_empty() || value.trim() == "none" {
            return Ok(Vec::new());
        }
        value.split(',').map(|pair| {
            pair.trim().split_once(':').and_then(|(reach, step)| {
                Some(Ring { hops: reach.trim().parse().ok()?, step: step.trim().parse().ok()? })
            }).ok_or_else(|| "Use reach:minutes for each ring, such as 1:15, 3:60, or none.".to_string())
        }).collect()
    }

    pub fn parse_rounds(value: &str) -> Option<Rounds> {
        match value {
            "capped" => Some(Rounds::Capped),
            "waiting" => Some(Rounds::Waiting),
            "continuous" => Some(Rounds::Continuous),
            _ => None,
        }
    }

    pub fn ordinary_ecology_rates(&self) -> cosmograph::ecology::Rates {
        self.ecology_rates.unwrap_or_else(|| {
            if self.ecology_witness.is_some() {
                cosmograph::ecology::Rates::Stock
            } else {
                cosmograph::ecology::Rates::A1
            }
        })
    }

    pub fn parse_ecology_rates(value: &str) -> Option<cosmograph::ecology::Rates> {
        match value {
            "stock" => Some(cosmograph::ecology::Rates::Stock),
            "a1" => Some(cosmograph::ecology::Rates::A1),
            _ => None,
        }
    }
}

impl Default for HostConfig {
    fn default() -> Self {
        Self {
            bench_world: false,
            component_scene: false,
            bench_epoch: 60,
            play: false,
            body_roster: false,
            body_founding: None,
            body_proportions: None,
            habitat_site: true,
            play_epoch: None,
            passing: Default::default(),
            play_hour: 7,
            play_soil: 100,
            daily: None,
            real_time: None,
            rings: None,
            stock_death: Some(cosmograph::rules::Hosting::DIE),
            seed: 0x00A7_7AC4,
            unchosen_seed: false,
            candidate_attempts: 128,
            start: None,
            mode: None,
            population: cosmograph::Founding::default().population,
            explicit_population: false,
            ticks_per_second: 10,
            round_speed: cosmograph_host::drive::Speed::X1,
            render_scale: 1,
            width: 960,
            height: 540,
            frames: None,
            capture: None,
            trace: None,
            parent_bookmark: None,
            bookmark: None,
            receipt: None,
            scenario: None,
            slab_half_height: 0.0,
            camera: CameraMode::default(),
            view_depth: None,
            terrain_style: section::TerrainStyle::Auto,
            body_mode: section::BodyMode::default(),
            body_budget: section::DEFAULT_BODY_BUDGET,
            body_light: 1.0,
            insides: true,
            shadows: true,
            ambient_occlusion: section::DEFAULT_AMBIENT_OCCLUSION,
            light_step: section::DEFAULT_LIGHT_STEP,
            body_display: isometer::BodyDisplay::Srgb,
            sun: section::SunSource::Sim,
            dev: false,
            start_paused: false,
            follow: None,
            watch: None,
            enter_founding: false,
            watch_site: None,
            spatial: None,
            graft: None,
            spread: None,
            ecology_witness: None,
            ecology_candidate: None,
            ecology_rates: None,
            rounds: Rounds::Capped,
            condition: false,
            world_rules: WorldRules::generated(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_a1_default_preserves_explicit_stock_and_authored_witnesses() {
        let mut config = HostConfig::default();
        assert_eq!(config.ecology_rates, None);
        assert_eq!(
            config.ordinary_ecology_rates(),
            cosmograph::ecology::Rates::A1
        );
        assert_eq!(
            cosmograph::Founding::default().ecology_rates,
            cosmograph::ecology::Rates::Stock
        );
        config.ecology_witness = Some("authored-875.json".into());
        assert_eq!(
            config.ordinary_ecology_rates(),
            cosmograph::ecology::Rates::Stock
        );
        config.ecology_rates = Some(cosmograph::ecology::Rates::A1);
        assert_eq!(
            config.ordinary_ecology_rates(),
            cosmograph::ecology::Rates::A1
        );
        config.ecology_rates = Some(cosmograph::ecology::Rates::Stock);
        assert_eq!(
            config.ordinary_ecology_rates(),
            cosmograph::ecology::Rates::Stock
        );
        assert_eq!(
            Some(HostConfig::parse_ecology_rates("stock").unwrap()),
            Some(cosmograph::ecology::Rates::Stock)
        );
        assert_eq!(
            Some(HostConfig::parse_ecology_rates("a1").unwrap()),
            Some(cosmograph::ecology::Rates::A1)
        );
        assert_eq!(HostConfig::parse_ecology_rates("A1"), None);
    }

    #[test]
    fn rings_are_ordered_pairs_and_belong_to_new_worlds_only() {
        let rings = HostConfig::parse_rings("1:15, 3:60").unwrap();
        assert_eq!((rings[0].hops, rings[1].step), (1, 60));
        assert!(HostConfig::parse_rings("none").unwrap().is_empty());
        assert!(HostConfig::parse_rings("1:15,3").is_err());
        let config = HostConfig { rings: Some(rings), ..Default::default() };
        assert!(config.round_flags_refused(true, false).is_some());
    }

    #[test]
    fn round_flags_default_off_and_parse_their_words() {
        let config = HostConfig::default();
        assert_eq!((config.rounds, config.condition, config.world_rules),
            (Rounds::Capped, false, WorldRules::generated()));
        assert_eq!(HostConfig::parse_rounds("waiting"), Some(Rounds::Waiting));
        assert_eq!(HostConfig::parse_rounds("continuous"), Some(Rounds::Continuous));
        assert_eq!(HostConfig::parse_rounds("capped"), Some(Rounds::Capped));
        assert_eq!(HostConfig::parse_rounds("Waiting"), None);
        assert_eq!(WorldRules::all(), WorldRules { drift: true, draft: true, sheet: true, ..Default::default() });
    }

    #[test]
    fn world_rules_set_only_what_is_asked() {
        let mut genesis = mesocosm_runtime::Founded::generated(9, 256).unwrap().genesis;
        let before = genesis.rules.directing().clone();
        WorldRules::default().apply(&mut genesis).unwrap();
        assert_eq!(genesis.rules.directing(), before);
        WorldRules { drift: true, ..Default::default() }.apply(&mut genesis).unwrap();
        let d = genesis.rules.directing();
        assert!(d.drift && d.draft.is_none() && !d.sheet);
        WorldRules::all().apply(&mut genesis).unwrap();
        let d = genesis.rules.directing();
        assert!(d.drift && d.sheet);
        assert_eq!(d.draft, Some(cosmograph::rules::Draft::default()));
        assert!(genesis.rules.climate.is_none(), "the rounds' rules leave the climate alone");
        WorldRules { climate: true, ..Default::default() }.apply(&mut genesis).unwrap();
        assert_eq!(genesis.rules.climate, Some(cosmograph::rules::Climate::default()));
        assert!(genesis.rules.directing().regard.is_none(), "regard is its own flag");
        WorldRules { regard: true, ..Default::default() }.apply(&mut genesis).unwrap();
        assert_eq!(genesis.rules.directing().regard, Some(cosmograph::rules::Regard::default()));
    }

    #[test]
    fn hosting_learning_and_turn_are_off_by_default_and_each_checked() {
        let found = || mesocosm_runtime::Founded::generated(9, 256).unwrap().genesis;
        let plain = found();
        let mut genesis = found();
        WorldRules::default().apply(&mut genesis).unwrap();
        assert!(genesis == plain, "no flag, no change");
        WorldRules { hosting: true, ..Default::default() }.apply(&mut genesis).unwrap();
        let rules = &genesis.rules;
        assert!(rules.hosting.is_some() && ["gene:rot", "gene:feed", "gene:leak", "gene:enter"].iter()
            .all(|gene| rules.traits.contains(*gene)));
        assert!(genesis.lineages.contains_key(mesocosm_runtime::microbe::KEY));
        genesis.validate().unwrap();
        let mut genesis = found();
        assert!(WorldRules { turn: Some(3), ..Default::default() }.apply(&mut genesis).unwrap_err().contains("--climate"));
        WorldRules { climate: true, turn: Some(3), ..Default::default() }.apply(&mut genesis).unwrap();
        assert_eq!(genesis.rules.climate.as_ref().and_then(|c| c.turn), Some(3));
        let learning = WorldRules { learning: true, ..Default::default() };
        assert!(plain.rules.directing().policy == Default::default() && plain.lineages.values().all(|l| l.policy.is_none()));
        let mut learned = found();
        learning.apply(&mut learned).unwrap();
        let d = learned.rules.directing();
        assert_eq!(d.learning, Some(cosmograph::rules::Learning::default()));
        assert_eq!(d.policy, cosmograph::rules::PolicyVariation { founding: 0, expression: 0, candidates: 1 });
        let needs = learned.rules.mind.as_ref().unwrap().needs.len();
        let deciding: Vec<_> = learned.lineages.values().filter(|l| l.decides.is_some()).collect();
        assert!(!deciding.is_empty());
        assert!(deciding.iter().all(|l| l.policy == Some(cosmograph::directing::policy::LineagePolicy::founding(needs))));
        assert!(learned.lineages.values().filter(|l| l.decides.is_none()).all(|l| l.policy.is_none()));
        learned.validate().unwrap();
        let mut gated = found();
        gated.rules.directing.get_or_insert_with(Default::default).policy =
            cosmograph::rules::PolicyVariation { founding: 3, expression: 2, candidates: 4 };
        learning.apply(&mut gated).unwrap();
        assert_eq!(gated.rules.directing().policy.founding, 3);
    }

    #[test]
    fn round_flags_are_refused_where_start_is() {
        let mut config = HostConfig::default();
        assert_eq!(config.round_flags_refused(true, true), None, "nothing set, nothing refused");
        config.rounds = Rounds::Waiting;
        assert_eq!(config.round_flags_refused(false, false), None);
        assert!(config.round_flags_refused(true, false).is_some());
        assert!(config.round_flags_refused(false, true).is_some());
        config.watch = Some("save.json".into());
        assert!(config.round_flags_refused(false, false).is_some());
        let mut config = HostConfig { condition: true, ..Default::default() };
        config.spread = Some("spread.json".into());
        assert!(config.round_flags_refused(false, false).is_some());
        let config = HostConfig { world_rules: WorldRules::all(), ecology_witness: Some("w.json".into()), ..Default::default() };
        assert!(config.round_flags_refused(false, false).is_some());
    }
}
