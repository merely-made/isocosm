use std::sync::OnceLock;

mod generate;
mod load;
pub mod refs;
mod types;
mod validate;

#[cfg(test)]
mod tests;

pub use generate::{Dropped, generate};
pub use types::{
    Affected, Gate, Kind, Role, Stacking, Strength, Timing, Category, Class, Effect, Good, Kingdom, Mechanic, Need, Model, Origin, Part, ProposedProcess, Site, Status, Trait,
};

#[derive(Clone, Debug)]
pub struct Catalog {
    traits: Vec<Trait>,
    effects: Vec<Effect>,
    parts: Vec<Part>,
    mechanics: Vec<Mechanic>,
    proposed: Vec<ProposedProcess>,
    goods: Vec<Good>,
    kingdoms: Vec<Kingdom>,
    needs: Vec<Need>,
    dropped: Dropped,
}

impl Catalog {
    pub fn goods(&self) -> &[Good] {
        &self.goods
    }

    pub fn needs(&self) -> &[Need] {
        &self.needs
    }

    pub fn kingdom(&self, key: &str) -> Option<&Kingdom> {
        self.kingdoms.iter().find(|k| k.key == key)
    }

    pub fn kingdoms(&self) -> &[Kingdom] {
        &self.kingdoms
    }

    pub fn traits(&self) -> &[Trait] {
        &self.traits
    }

    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    pub fn mechanics(&self) -> &[Mechanic] {
        &self.mechanics
    }

    pub fn proposed_processes(&self) -> &[ProposedProcess] {
        &self.proposed
    }

    pub fn dropped(&self) -> Dropped {
        self.dropped
    }

    pub fn trait_by_key(&self, key: &str) -> Option<&Trait> {
        self.traits.iter().find(|t| t.key == key)
    }

    pub fn effect_by_key(&self, key: &str) -> Option<&Effect> {
        self.effects.iter().find(|e| e.key == key)
    }

    pub fn part_by_key(&self, key: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.key == key)
    }

    pub fn parts_for(&self, kingdom: &str) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(move |p| p.kingdom == kingdom)
    }

    pub fn parts_serving(&self, model: Model) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(move |p| p.models.contains(&model))
    }

    pub fn waiting_on(&self) -> Vec<(String, usize)> {
        let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
        for part in &self.parts {
            for mechanic in &part.waits_on {
                *counts.entry(mechanic).or_default() += 1;
            }
        }
        let mut list: Vec<(String, usize)> =
            counts.into_iter().map(|(k, n)| (k.to_string(), n)).collect();
        list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        list
    }

    pub fn problems(&self) -> Vec<String> {
        validate::problems(self)
    }
}

pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let catalog = load::build().expect("the embedded catalog datasheets parse");
        let problems = catalog.problems();
        assert!(problems.is_empty(), "the embedded catalog is inconsistent: {problems:?}");
        catalog
    })
}

pub fn traits() -> &'static [Trait] {
    catalog().traits()
}

pub fn effects() -> &'static [Effect] {
    catalog().effects()
}

pub fn parts() -> &'static [Part] {
    catalog().parts()
}

pub fn parts_for(kingdom: &str) -> impl Iterator<Item = &'static Part> {
    catalog().parts_for(kingdom)
}

pub fn parts_serving(model: Model) -> impl Iterator<Item = &'static Part> {
    catalog().parts_serving(model)
}
