use crate::{Result, rules::AccountKind, simulation::Genesis};
use std::collections::BTreeSet;

impl Genesis {
    pub fn validate(&self) -> Result<()> {
        if self.version != crate::VERSION {
            return Err("unsupported world version".into());
        }
        self.rules.validate()?;
        crate::directing::movement::validate(self)?;
        if self.lineages.values().any(|l| l.registry.is_some())
            || self.population.groups.values().any(|g| g.entity.work.is_some() || g.entity.ancestry.is_some())
        {
            return Err("genesis cannot supply runtime descent or work records".into());
        }
        if let Some(policy) = &self.rules.global_collapse {
            policy.validate_genesis(self)?;
        }
        if let Some(templates) = &self.rules.spatial_templates {
            templates.validate(self)?;
        }
        if let Some(spec) = &self.rules.ecology_witness {
            spec.validate_genesis(self)?;
        }
        crate::ecology::validate_material_provenance(self)?;
        if self.rules.cohort_births && (self.rules.banding.is_none()
            || self.founding.as_ref().is_none_or(|f| !f.cohort_births
                || !f.ecology || f.ecology_rates != crate::ecology::Rates::A1))
        {
            return Err("cohort births require a generated A1 founding with population bands".into());
        }
        self.population.validate(self.rules.limits.entities)?;
        crate::spread::validate(&self.spreads, &self.rules, &self.population,
            &self.sites, &self.lineages)?;
        if self.spreads.transit.iter().any(|t| t.departed != 0) {
            return Err("founding spread transit must depart at tick zero".into());
        }
        if let Some(grid) = self.regional_grid() {
            let founding = self.founding.as_ref().ok_or("missing region recipe")?;
            grid.validate(founding.sites)?;
            if !matches!(grid.sea, crate::map::Sea::Height { .. })
                || self.seed != founding.seed || self.world.shape != grid.shape
                || self.world.footprint.is_none_or(|f| f.sides != 4 || f.side != grid.side)
                || self.sites.keys().any(|id| grid.at(*id).is_none())
            {
                return Err("map and founding recipe disagree".into());
            }
            let reserved = u64::from(founding.sites);
            if self.population.next_id < reserved {
                return Err("regional ground identities are not reserved".into());
            }
            for &id in self.sites.keys() {
                if !self.population.groups.get(&id).is_some_and(|group| {
                    let body = &group.entity;
                    group.count == 1 && body.place == id && body.alive
                        && body.method == crate::schema::Method::Inert
                        && body.lineage == "world:ground" && body.kingdom == "kingdom:world"
                }) {
                    return Err(format!("regional site {id} lacks its reserved ground actor"));
                }
            }
            if self.population.groups.range(..reserved).count() != self.sites.len() {
                return Err("regional ground identity used outside a held site".into());
            }
        }
        if self.sites.is_empty()
            || self.sites.len() > self.rules.limits.sites
            || self.world.base_unit_micrometres == 0
        {
            return Err("invalid world extent".into());
        }
        wing_glyphs::Canon::new(self.world.canon.clone())?;
        if let Some(capacity) = &self.rules.spread_capacity {
            capacity.validate_world(&self.world)?;
        }
        for kind in self.rules.accounts.values() {
            if let AccountKind::Matter { lineage, .. } = kind
                && !self.lineages.contains_key(lineage)
            {
                return Err("matter has an absent provenance lineage".into());
            }
        }
        for (key, lineage) in &self.lineages {
            crate::validation::key(key)?;
            let mut seen = BTreeSet::from([key]);
            let mut parent = lineage.parent.as_ref();
            while let Some(p) = parent {
                if !seen.insert(p) {
                    return Err("cyclic lineage".into());
                }
                parent = self
                    .lineages
                    .get(p)
                    .ok_or("absent parent lineage")?
                    .parent
                    .as_ref();
            }
            if lineage
                .traits
                .iter()
                .any(|t| !self.rules.traits.contains(t))
            {
                return Err("unknown lineage trait".into());
            }
        }
        crate::validation::conversions(&self.rules, &self.lineages)?;
        crate::validation::development(&self.rules, &self.lineages)?;
        for material in self.rules.material_recipes.values() {
            material.validate_lineages(&self.lineages)?;
        }
        for process in self.rules.processes.values() {
            process.validate_feeding_sources(&self.lineages)?;
            if process.target.as_ref().is_some_and(|t| {
                (t.lineage.iter().chain(&t.among)).any(|l| !self.lineages.contains_key(l))
            }) {
                return Err("target selector names an absent lineage".into());
            }
        }
        for (id, site) in &self.sites {
            for route in &site.routes {
                if !self.contains_site(route.to)
                    || route.to == *id
                    || route.travel == 0
                    || route.transmission > 1_000_000
                {
                    return Err("invalid site route".into());
                }
            }
            for condition in site.conditions.keys() {
                if !self.rules.conditions.contains(condition) {
                    return Err("unknown site condition".into());
                }
            }
            for account in site.accounts.keys() {
                if !self.rules.accounts.contains_key(account) && !self.spreads.owns(account) {
                    return Err("unknown site account".into());
                }
            }
        }
        for group in self.population.groups.values() {
            let e = &group.entity;
            if e.born > self.started || e.arrived != self.started || !e.visits.is_empty() || e.journey.is_some() {
                return Err("founding bodies must arrive as the world starts".into());
            }
            if !self.sites.contains_key(&e.place) || !self.lineages.contains_key(&e.lineage) {
                return Err("entity references an absent place or lineage".into());
            }
            crate::lineage::branch::validate(e, &self.lineages)?;
            for key in e.accounts.keys() {
                if !self.rules.accounts.contains_key(key) && !self.spreads.identities.contains(
                    &crate::spread::Identity::Surface(key.clone())) {
                    return Err("unknown entity account".into());
                }
            }
            for key in &e.traits {
                if !self.rules.traits.contains(key) {
                    return Err("unknown entity trait".into());
                }
            }
            for (&id, part) in &e.parts {
                if part.traits.iter().any(|t| !self.rules.traits.contains(t)) {
                    return Err("unknown part trait".into());
                }
                crate::validation::part(&self.rules, e, id)?;
                crate::graft::validate_origin(part, &self.rules, &self.lineages)?;
                if !part.tracts.is_empty() {
                    crate::mosaic::agrees(part, e.extent(id))?;
                }
                if e.bodied(id) {
                    let own = e.accounts.keys().find(|k| {
                        matches!(self.rules.accounts.get(*k),
                            Some(AccountKind::Matter { lineage, .. }) if *lineage == e.lineage)
                    });
                    if let Some(k) = own.filter(|k| e.accounts[*k] > 0) {
                        return Err(format!("a body with parts holds {k} outside them"));
                    }
                }
                let declared = e.declared(id);
                if e.bodied(id) && !declared.is_empty() {
                    let read = crate::anatomy::name(e, id);
                    if read != Some(declared) {
                        return Err(format!("a part declared {declared} reads as {read:?}"));
                    }
                }
                if e.body.as_ref().is_some_and(|d| d.part(id).is_none()) {
                    return Err("a part outside its body's document".into());
                }
                if e.body.as_ref().is_some_and(|d| d.depth(id).is_none()) {
                    return Err("cyclic anatomy".into());
                }
            }
        }
        crate::map::validate(self)
    }
}
