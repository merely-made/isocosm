use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldRules {
    pub drift: bool, pub draft: bool, pub sheet: bool, pub climate: bool, pub regard: bool, pub exertion: bool,
    pub hosting: bool,
    pub learning: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub absorb: Option<[u32; 2]>,
    pub turn: Option<i32>,
    pub mass_law: bool,
    pub dormancy: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub limits: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rot: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub spoilage: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub repertoire: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub categories: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub guard: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub mutualism: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub detritus: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub nutrients: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub inherit: bool,
    #[serde(skip_serializing_if = "is_zero")]
    pub inherited_variation: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub population_band: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cohort_births: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub foreground_walks: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_refusal_limit: Option<u32>,
}

fn is_zero(value: &u8) -> bool { *value == 0 }

thread_local! {
    static MEASURED: std::cell::RefCell<Option<cosmograph::rules::Climate>> = const { std::cell::RefCell::new(None) };
}

fn measured_climate() -> cosmograph::rules::Climate {
    MEASURED.with(|held| held.borrow().clone()).unwrap_or_default()
}

pub fn with_climate<R>(climate: cosmograph::rules::Climate, body: impl FnOnce() -> R) -> R {
    let before = MEASURED.with(|held| held.replace(Some(climate)));
    let out = body();
    MEASURED.with(|held| *held.borrow_mut() = before);
    out
}

impl WorldRules {
    pub fn is_off(&self) -> bool { *self == Self::default() }

    pub fn generated() -> Self { Self { dormancy: true, limits: true, rot: true, inherit: true,
        spoilage: true, repertoire: true, categories: true, guard: true, mutualism: true,
        detritus: true, nutrients: true,
        learning: true, regard: true, drift: true, draft: true, sheet: true, ..Self::default() } }

    pub fn all() -> Self { Self { drift: true, draft: true, sheet: true, climate: false, regard: false, exertion: false,
        hosting: false, learning: false, absorb: None, turn: None, mass_law: false, dormancy: false, limits: false, rot: false, spoilage: false, repertoire: false, categories: false, guard: false, mutualism: false, detritus: false, nutrients: false, inherit: false, inherited_variation: 0, population_band: None, cohort_births: false, foreground_walks: false, route_refusal_limit: None }
    }

    pub fn apply(&self, genesis: &mut cosmograph::simulation::Genesis) -> Result<(), String> {
        if let Some([n, d]) = self.absorb {
            if d == 0 || n > d {
                return Err("--culture requires a share between zero and one".into());
            }
            if !self.drift || !self.learning {
                return Err("--culture requires learning and drift".into());
            }
        }
        if self.mass_law && genesis.founding.as_ref().is_none_or(|f| f.mass_law.is_none()) {
            return Err("--mass-law is a founding rule: it needs the generated A1 world".into());
        }
        if self.dormancy && genesis.founding.as_ref().is_none_or(|f| f.dormancy.is_none()) {
            return Err("--dormancy is a founding rule: it needs the generated A1 world".into());
        }
        if self.limits && genesis.founding.as_ref().is_none_or(|f| f.limits.is_none()) {
            return Err("--limits is a founding rule: it needs the generated A1 world".into());
        }
        if self.rot && genesis.founding.as_ref().is_none_or(|f| f.rot.is_none()) {
            return Err("--rot is a founding rule: it needs the generated A1 world".into());
        }
        if self.spoilage && genesis.founding.as_ref().is_none_or(|f| f.spoilage.is_none()) {
            return Err("--spoilage is a founding rule: it needs the generated A1 world".into());
        }
        if self.repertoire && genesis.founding.as_ref().is_none_or(|f| f.repertoire.is_none()) {
            return Err("--repertoire is a founding rule: it needs the generated A1 world".into());
        }
        if self.categories && genesis.founding.as_ref().is_none_or(|f| f.categories.is_none()) {
            return Err("--categories is a founding rule: it needs the generated A1 world".into());
        }
        if self.guard && genesis.founding.as_ref().is_none_or(|f| f.guard.is_none()) {
            return Err("--guard is a founding rule: it needs the generated A1 world".into());
        }
        if self.mutualism && genesis.founding.as_ref().is_none_or(|f| f.mutualism.is_none()) {
            return Err("--mutualism is a founding rule: it needs the generated A1 world".into());
        }
        if self.detritus && genesis.founding.as_ref().is_none_or(|f| f.detritus.is_none()) {
            return Err("--detritus is a founding rule: it needs the generated A1 world".into());
        }
        if self.nutrients && genesis.founding.as_ref().is_none_or(|f| f.nutrients.is_none()) {
            return Err("--nutrients is a founding rule: it needs the generated A1 world".into());
        }
        if let Some(age_band) = self.population_band
            && genesis.rules.banding != Some(cosmograph::band::Banding { age_band })
        {
            return Err("--population-band requires a generated A1 world founded with that band width".into());
        }
        if self.cohort_births && !genesis.rules.cohort_births {
            return Err("--cohort-births is a founding rule: it needs generated A1 and --population-band".into());
        }
        if self.inherited_variation != 0
            && genesis.founding.as_ref().is_none_or(|f| f.inherited_variation != self.inherited_variation)
        {
            return Err("--inherited-variation requires a generated A1 world founded with that rate".into());
        }
        if self.inherit && genesis.founding.as_ref().is_none_or(|f| !f.inherit) {
            return Err("--inherit is a founding rule: it needs the generated A1 world".into());
        }
        if self.foreground_walks { genesis.rules.foreground_walks = true; }
        if self.route_refusal_limit.is_some() { genesis.rules.route_refusal_limit = self.route_refusal_limit; }
        if self.turn.is_some() && !self.climate { return Err("--turn needs --climate".into()); }
        if self.climate {
            let climate = cosmograph::rules::Climate { turn: self.turn, ..measured_climate() };
            genesis.rules.climate = Some(climate);
            cosmograph::climate::processes(&mut genesis.rules)?;
        }
        if self.exertion { genesis.rules.exertion = Some(cosmograph::rules::Exertion::default()); }
        if self.hosting { crate::microbe::declare(genesis)?; }
        if self.learning {
            let needs = genesis.rules.mind.as_ref().map_or(0, |m| m.needs.len());
            let directing = genesis.rules.directing.get_or_insert_with(Default::default);
            if directing.policy == Default::default() {
                directing.policy = cosmograph::rules::PolicyVariation { founding: 0, expression: 0, candidates: 1 };
            }
            let learning = directing.learning.get_or_insert_with(Default::default);
            if let Some(share) = self.absorb { learning.absorb = share; }
            for lineage in genesis.lineages.values_mut().filter(|l| l.decides.is_some() && l.policy.is_none()) {
                lineage.policy = Some(cosmograph::directing::policy::LineagePolicy::founding(needs));
            }
        }
        if !(self.drift || self.draft || self.sheet || self.regard) { return Ok(()); }
        let directing = genesis.rules.directing.get_or_insert_with(Default::default);
        if self.drift { directing.drift = true; }
        if self.draft { directing.draft = Some(cosmograph::rules::Draft::default()); }
        if self.sheet { directing.sheet = true; }
        if self.regard { directing.regard = Some(cosmograph::rules::Regard::default()); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn culture_setup_persists_and_only_sets_the_absorption_share() {
        let mut genesis = crate::Founded::generated(9, 256).unwrap().genesis;
        let mut rules = WorldRules { learning: true, ..Default::default() };
        let old = serde_json::to_string(&rules).unwrap();
        assert!(!old.contains("absorb"));
        assert_eq!(serde_json::from_str::<WorldRules>(&old).unwrap(), rules);
        rules.apply(&mut genesis).unwrap();
        let mut expected = cosmograph::rules::Learning::default();
        assert_eq!(genesis.rules.directing().learning, Some(expected));
        expected.pass = [1, 5];
        genesis.rules.directing.as_mut().unwrap().learning = Some(expected);
        rules.drift = true;
        rules.absorb = Some([1, 3]);
        let saved = serde_json::to_string(&rules).unwrap();
        serde_json::from_str::<WorldRules>(&saved).unwrap().apply(&mut genesis).unwrap();
        expected.absorb = [1, 3];
        assert!(genesis.rules.directing().drift);
        assert_eq!(genesis.rules.directing().learning, Some(expected));
        genesis.validate().unwrap();
    }

    #[test]
    fn culture_setup_refuses_invalid_or_inert_shares_before_application() {
        let mut genesis = crate::Founded::generated(9, 256).unwrap().genesis;
        let before = genesis.rules.clone();
        for (learning, drift, share) in [
            (true, true, [1, 0]), (true, true, [2, 1]),
            (false, true, [1, 3]), (true, false, [1, 3]),
        ] {
            let rules = WorldRules { learning, drift, absorb: Some(share), ..Default::default() };
            assert!(rules.apply(&mut genesis).unwrap_err().contains("--culture"));
            assert_eq!(genesis.rules, before);
        }
    }
}
