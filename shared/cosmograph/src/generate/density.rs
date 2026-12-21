use super::Founding;
use crate::{
    Result, draw,
    ecology::{self, Rates, Web},
    schema::Id,
    simulation::Genesis,
    terrain::View,
};
use isometer_space::Atlas;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Density {
    pub columns: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub edits: BTreeMap<String, Adaptations>,
}

use crate::spatial::BirthMedium;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adaptations {
    pub exchange: BirthMedium,
    pub needs_buoyancy: bool,
    pub tolerates_immersion: bool,
}

impl Adaptations {
    pub fn draw(seed: u64, lineage: u32) -> Self {
        let roll = |axis| draw(seed, "lineage:adaptation", &[u64::from(lineage), axis]);
        let exchange = match roll(0) % 3 {
            0 => BirthMedium::Air,
            1 => BirthMedium::Water,
            _ => BirthMedium::AirOrWater,
        };
        let needs_buoyancy = exchange != BirthMedium::Air && roll(1) % 2 == 1;
        let tolerates_immersion =
            needs_buoyancy || exchange == BirthMedium::Water || roll(2) % 2 == 1;
        Self {
            exchange,
            needs_buoyancy,
            tolerates_immersion,
        }
    }

    pub fn suitable(self, submerged: bool) -> bool {
        if submerged {
            self.tolerates_immersion && self.exchange != BirthMedium::Air
        } else {
            !self.needs_buoyancy && self.exchange != BirthMedium::Water
        }
    }

    pub fn from_traits(traits: &std::collections::BTreeSet<String>) -> Option<Self> {
        let exchange = match (
            traits.contains("exchange:air"),
            traits.contains("exchange:water"),
        ) {
            (true, true) => BirthMedium::AirOrWater,
            (false, true) => BirthMedium::Water,
            (true, false) => BirthMedium::Air,
            _ => return None,
        };
        Some(Self {
            exchange,
            needs_buoyancy: traits.contains("support:buoyancy"),
            tolerates_immersion: traits.contains("tolerance:immersion"),
        })
    }

    fn traits(self) -> impl Iterator<Item = &'static str> {
        [
            (self.exchange != BirthMedium::Water).then_some("exchange:air"),
            (self.exchange != BirthMedium::Air).then_some("exchange:water"),
            self.needs_buoyancy.then_some("support:buoyancy"),
            self.tolerates_immersion.then_some("tolerance:immersion"),
        ]
        .into_iter()
        .flatten()
    }
}

impl Founding {
    pub fn adaptations(&self, lineage: u32) -> Option<Adaptations> {
        let density = self.density.as_ref()?;
        Some(
            density
                .edits
                .get(&format!("lineage:{lineage}"))
                .copied()
                .unwrap_or_else(|| Adaptations::draw(self.seed, lineage)),
        )
    }

    fn share(&self, index: u32) -> u64 {
        match (self.web, self.ecology_rates) {
            (_, Rates::WorldTime) => ecology::world_time::founders(self.role(index)),
            (Web::Levels, _) => 1,
            _ => self.role(index).founders(),
        }
    }

    pub(super) fn settle(&self, g: &mut Genesis) -> Result<Vec<(u64, Id, u64)>> {
        let Some(density) = &self.density else {
            return Ok(Vec::new());
        };
        if density.columns == 0 || self.map.is_none() {
            return Err("founding density needs a positive area and a terrain grid".into());
        }
        if self.lineages == 0 {
            return Ok(Vec::new());
        }
        let regions = survey(g)?;
        let mut weights = vec![];
        let mut available = [0u64; 2];
        for i in 0..self.lineages {
            let body = self.adaptations(i).ok_or("missing habitat traits")?;
            let key = format!("lineage:{i}");
            let line = g.lineages.get_mut(&key).ok_or("missing habitat lineage")?;
            for tag in body.traits() {
                g.rules.traits.insert(tag.into());
                line.traits.insert(tag.into());
            }
            if self.unstocked_lineages.contains(&i) {
                continue;
            }
            let share = self.share(i);
            for (wet, total) in available.iter_mut().enumerate() {
                if body.suitable(wet == 1) {
                    *total += share;
                }
            }
            weights.push((i, body, share));
        }
        let suitable_columns: u64 = regions
            .iter()
            .flat_map(|(_, a)| a.iter().enumerate())
            .filter(|(medium, _)| available[*medium] > 0)
            .map(|(_, columns)| *columns)
            .sum();
        let budget = u64::try_from(
            u128::from(suitable_columns) * u128::from(self.population)
                / u128::from(density.columns),
        )
        .map_err(|_| "founding density exceeds available identities")?;
        let representatives = self.population.max(regions.len() as u64);
        let mut lots = BTreeMap::new();
        let mut area = 0u128;
        let mut total = 0u64;
        for (medium, pool) in available.into_iter().enumerate() {
            if pool == 0 {
                continue;
            }
            let before = total;
            let columns: u64 = regions.iter().map(|(_, a)| a[medium]).sum();
            if columns == 0 {
                continue;
            }
            area += u128::from(columns);
            total = u64::try_from(area * u128::from(self.population) / u128::from(density.columns))
                .map_err(|_| "founding density exceeds available identities")?;
            let mut assigned = 0;
            let mut sum = 0u64;
            for &(i, body, share) in &weights {
                if !body.suitable(medium == 1) {
                    continue;
                }
                sum += share;
                let end = portion(total - before, sum, pool);
                let count = end - assigned;
                assigned = end;
                if count == 0 {
                    continue;
                }
                let offset = draw(
                    self.seed,
                    "habitat:distribution",
                    &[u64::from(i), medium as u64],
                ) % columns;
                let draws = if budget <= representatives {
                    count
                } else {
                    portion(representatives, count, budget).max(1)
                };
                let mut cumulative = 0;
                let mut placed = 0;
                for &(site, areas) in &regions {
                    cumulative += areas[medium];
                    let through = ((u128::from(draws) * u128::from(cumulative)
                        + u128::from(offset))
                        / u128::from(columns)) as u64;
                    let next = portion(count, through, draws);
                    if next > placed {
                        *lots.entry((u64::from(i), site)).or_insert(0u64) += next - placed;
                    }
                    placed = next;
                }
            }
        }
        g.rules.limits.entities = g
            .rules
            .limits
            .entities
            .checked_add(total)
            .ok_or("population limit overflow")?;
        let mut groups = Vec::new();
        let target_groups = self.population.div_ceil(self.cohort_size).min(1_000_000);
        let cohort = self.cohort_size.max(total.div_ceil(target_groups));
        for ((lineage, site), mut count) in lots {
            while count != 0 {
                let size = count.min(cohort);
                groups.push((lineage, site, size));
                count -= size;
            }
        }
        Ok(groups)
    }
}

fn portion(count: u64, part: u64, all: u64) -> u64 {
    (u128::from(count) * u128::from(part) / u128::from(all)) as u64
}

fn survey(g: &Genesis) -> Result<Vec<(Id, [u64; 2])>> {
    let atlas = View::of(g)?;
    let grid = g.grid().ok_or("density requires a grid")?;
    let [width, height] = [grid.width, grid.height].map(u64::from);
    let side = grid.side;
    let mut areas = Vec::new();
    let bins = |extent: u64| {
        let count = extent.min(16);
        (0..count).map(move |n| {
            let start = extent * n / count;
            let len = extent * (n + 1) / count - start;
            (start, len)
        })
    };
    for (row, rows) in bins(height) {
        for (column, columns) in bins(width) {
            let select = |axis, size| draw(g.seed, "density:site", &[row, column, axis]) % size;
            let site = (row + select(0, rows)) * width + column + select(1, columns);
            let lattice = atlas.lattice(site)?;
            let level = atlas.water(site)?;
            let mut wet = 0;
            let threshold = i128::from(level) * lattice.denominator();
            for (z, depth) in bins(side) {
                for (x, span) in bins(side) {
                    let pick =
                        |axis, size| draw(g.seed, "density:column", &[site, x, z, axis]) % size;
                    if lattice.numerator(x + pick(0, span), z + pick(1, depth)) < threshold {
                        wet += span * depth;
                    }
                }
            }
            areas.push((site, [side * side - wet, wet].map(|n| n * rows * columns)));
        }
    }
    Ok(areas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Execution, Session,
        map::{GRID_SIDE, Grid, Layout, SITE_SIDE, Sea},
    };
    #[test]
    fn a_support_or_gas_change_changes_the_habitat_without_a_second_label() {
        let mut body = Adaptations {
            exchange: BirthMedium::AirOrWater,
            ..land()
        };
        let fit = |b: Adaptations| [false, true].map(|wet| b.suitable(wet));
        assert_eq!(fit(body), [true, false]);
        body.tolerates_immersion = true;
        assert_eq!(fit(body), [true, true]);
        body.needs_buoyancy = true;
        assert_eq!(fit(body), [false, true]);
        body.exchange = BirthMedium::Air;
        assert_eq!(fit(body), [false, false]);
        for i in 0..256 {
            let inherited = Adaptations::draw(1418, i);
            assert_ne!(fit(inherited), [false, false]);
            let traits = inherited.traits().map(str::to_owned).collect();
            assert_eq!(Adaptations::from_traits(&traits), Some(inherited));
        }
    }

    fn land() -> Adaptations {
        Adaptations {
            exchange: BirthMedium::Air,
            needs_buoyancy: false,
            tolerates_immersion: false,
        }
    }
    fn flat(width: u32, side: u64, water: i64) -> Founding {
        let grid = Grid {
            width,
            height: width,
            side,
            shape: "shape:plane".into(),
            elevation: [0; 2],
            relief: [0; 2],
            sea: Sea::Height { sea_height: water },
        };
        Founding {
            sites: width * width,
            map: Some(Layout::Grid(grid)),
            population: 6,
            cohort_size: 2,
            lineages: 1,
            density: Some(Density {
                columns: 256 * 256,
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    fn count(g: &Genesis, line: &str) -> u64 {
        g.population
            .groups
            .values()
            .filter(|p| p.entity.lineage == line)
            .map(|p| p.count)
            .sum()
    }

    #[test]
    fn one_area_one_budget_even_when_repartitioned() {
        let mut f = flat(2, 256, 0);
        f.density
            .as_mut()
            .unwrap()
            .edits
            .insert("lineage:0".into(), land());
        let a = f.generate().unwrap();
        assert_eq!(count(&a, "lineage:0"), 24);
        f.map = flat(2, 512, 0).map;
        let b = f.generate().unwrap();
        assert_eq!(count(&b, "lineage:0"), 96);
        f.sites = 16;
        f.map = flat(4, 256, 0).map;
        assert_eq!(count(&f.generate().unwrap(), "lineage:0"), 96);
        f.population = 1;
        f.density.as_mut().unwrap().columns = 11 * 256 * 256;
        assert_eq!(count(&f.generate().unwrap(), "lineage:0"), 1);
    }

    #[test]
    fn large_populations_are_real_counted_cohorts_not_a_map_multiplier() {
        let mut f = flat(GRID_SIDE, SITE_SIDE, 0);
        f.period_max = 1;
        let d = f.density.as_mut().unwrap();
        d.columns = SITE_SIDE.pow(2);
        d.edits.insert("lineage:0".into(), land());
        let now = std::time::Instant::now();
        let mut g = f.generate().unwrap();
        let expected = 6 * u64::from(f.sites);
        assert_eq!(count(&g, "lineage:0"), expected);
        assert!(g.population.groups.len() <= 768);
        let last = g.population.next_id - 1;
        g.population.lift(last).unwrap().disposition[0] = 1;
        assert_eq!(count(&g, "lineage:0"), expected);
        let world = Session::new(g, Execution::Grouped).unwrap();
        let save = serde_json::to_vec(&world.save()).unwrap();
        eprintln!(
            "{expected} lives: {} groups, {} bytes, founded and saved in {:?}",
            world.sim.state().population.groups.len(),
            save.len(),
            now.elapsed()
        );
        let mut tight = world.sim.genesis().clone();
        tight.rules.limits.events_per_advance = 1;
        let mut refused = Session::new(tight, Execution::Grouped).unwrap();
        let before = refused.sim.witness();
        assert!(refused.advance(1).unwrap_err().contains("operation budget"));
        assert_eq!(refused.sim.witness(), before);
        let mut loaded = Session::load_json(&save, Execution::Grouped).unwrap();
        assert_eq!(loaded.sim.witness(), world.sim.witness());
        assert_eq!(
            loaded.sim.state().population.get(last).unwrap().disposition[0],
            1
        );
        assert!(
            loaded
                .sim
                .genesis()
                .rules
                .processes
                .values()
                .filter(|p| p.period.is_some() && p.causation != crate::rules::Causation::Agentless)
                .all(|p| p.bulk_safe())
        );
        let start = std::time::Instant::now();
        let work = loaded.advance(1).unwrap();
        eprintln!("one native grouped tick: {work:?} in {:?}", start.elapsed());
        assert!(work.represented >= expected);
        assert!(work.evaluations < 10_000);
        let advanced = serde_json::to_vec(&loaded.save()).unwrap();
        let replay = Session::load_json(&advanced, Execution::Grouped).unwrap();
        assert_eq!(replay.sim.witness(), loaded.sim.witness());
    }

    #[test]
    fn inundation_changes_the_members_not_the_inherited_requirements() {
        let mut f = flat(2, 256, 0);
        f.lineages = 2;
        let edits = &mut f.density.as_mut().unwrap().edits;
        edits.insert("lineage:0".into(), land());
        edits.insert(
            "lineage:1".into(),
            Adaptations {
                exchange: BirthMedium::Water,
                needs_buoyancy: true,
                tolerates_immersion: true,
            },
        );
        let dry = f.generate().unwrap();
        f.map = flat(2, 256, 1).map;
        let wet = f.generate().unwrap();
        for key in ["lineage:0", "lineage:1"] {
            assert_eq!(dry.lineages[key].traits, wet.lineages[key].traits);
        }
        assert_eq!(
            [count(&dry, "lineage:0"), count(&dry, "lineage:1")],
            [24, 0]
        );
        assert_eq!(
            [count(&wet, "lineage:0"), count(&wet, "lineage:1")],
            [0, 24]
        );
        assert!(
            wet.population
                .groups
                .values()
                .filter(|p| p.entity.lineage == "lineage:1")
                .all(|p| p.entity.traits.contains("exchange:water"))
        );
        f.lineages = 1;
        let empty = f.generate().unwrap();
        assert_eq!(count(&empty, "lineage:0"), 0);
    }

    #[test]
    fn the_generated_community_founds_at_full_span_before_any_visit() {
        let mut recipe = Founding::starter(1403);
        let Some(Layout::Grid(grid)) = recipe.map.as_mut() else {
            unreachable!()
        };
        grid.width = GRID_SIDE;
        grid.height = GRID_SIDE;
        grid.side = SITE_SIDE;
        grid.shape = "shape:plane".into();
        recipe.sites = GRID_SIDE.pow(2);
        let now = std::time::Instant::now();
        let g = recipe.generate().unwrap();
        let world = Session::new(g, Execution::Grouped).unwrap();
        let n = crate::directing::rhythm::living_members(&world.sim).unwrap();
        let state = world.sim.state();
        eprintln!(
            "starter 1403: {n} lives, {} groups across {} held sites, founded in {:?}",
            state.population.groups.len(),
            state.sites.len(),
            now.elapsed()
        );
        assert!(n > 1_000_000);
        assert!(state.sites.len() < 1024);
        assert!(state.population.groups.len() < 65536);
        assert!(
            state
                .population
                .groups
                .values()
                .any(|g| g.count > 1 && g.entity.body.is_some())
        );
    }
}
