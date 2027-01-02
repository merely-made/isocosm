use super::Founding;
use std::collections::{BTreeMap, BTreeSet};

impl Default for Founding {
    fn default() -> Self {
        Self {
            seed: 1,
            sites: 6,
            population: 256,
            density: None,
            lineages: 4,
            cohort_size: 32,
            stock_min: 8,
            stock_max: 64,
            period_max: 5,
            base_unit_micrometres: 1000,
            ecology: false,
            map: None,
            preset: None,
            bodies: None,
            played: None,
            movement: None,
            place_memory: None,
            affinity: None,
            ecology_rates: Default::default(),
            web: Default::default(),
            experimental_food_contract: false,
            dormancy: None,
            mass_law: None,
            limits: None,
            rot: None,
            spoilage: None,
            repertoire: None,
            categories: None,
            guard: None,
            genome: None,
            inherit: false,
            inherited_variation: 0,
            local_reserve: None,
            population_bands: None,
            cohort_births: false,
            mutualism: None,
            pocket: None,
            detritus: None,
            nutrients: None,
            body_maps: BTreeMap::new(),
            unstocked_lineages: BTreeSet::new(),
            daily: None,
            stock_death: None,
            site_hazards: false,
            real_time: false,
        }
    }
}

pub(super) fn canon() -> wing_glyphs::CanonSpec {
    wing_glyphs::CanonSpec {
        version: 1,
        id: "world:canon".into(),
        revision: 1,
        glyphs: vec![wing_glyphs::GlyphDefinition {
            id: "glyph:cycle".into(),
            display: "↻".into(),
            effect: "effect:cycle".into(),
        }],
        variants: vec![],
        limits: Default::default(),
    }
}
