use super::Founding;
use crate::{directing::Played, ecology, map};

const COMMUNITY: u64 = 4;
const HOME: u64 = 2;
const MEMBERS: u64 = 12;
const COVER: u64 = 6;

impl Founding {
    pub(super) fn founder_site(&self, lineage: u64, group: u64) -> u64 {
        let sites = u64::from(self.sites);
        let draw = |domain: &str, of: u64| crate::draw(self.seed, domain, &[of]);
        if !self.composed() || !self.role(lineage as u32).consumer() {
            return draw("habitat", group) % sites;
        }
        let mut deck: Vec<u32> = (0..self.lineages).filter(|i| self.role(*i).consumer()).collect();
        deck.sort_by_key(|i| (self.kingdom_key(*i), self.role(*i) as u8, draw("community", u64::from(*i)), *i));
        let communities = (deck.len() as u64 / COMMUNITY).clamp(1, sites);
        let dealt = deck.iter().position(|i| u64::from(*i) == lineage).unwrap_or(0) as u64 % communities;
        let home = draw("community-site", dealt) % sites;
        (home + draw("habitat", group) % HOME.min(sites)) % sites
    }
}

impl Founding {
    #[must_use]
    pub fn starter(seed: u64) -> Self {
        let mut draft = Self {
            seed,
            web: ecology::Web::Diets,
            population: 90,
            cohort_size: 2,
            stock_death: Some(crate::rules::Hosting::DIE),
            site_hazards: true,
            daily: Some(Default::default()),
            real_time: true,
            stock_min: 8,
            stock_max: 16,
            ecology: true,
            ecology_rates: ecology::Rates::A1,
            bodies: Some(crate::bodied::Bodies {
                hazard: crate::harm::hazard::RATE,
                wound: crate::harm::hazard::CELLS,
                canopy_growth: true,
                fixing_budget: 4,
                ..Default::default()
            }),
            inherit: true,
            guard: Some(ecology::Guard { rent_cells: 32, ..Default::default() }),
            categories: Some(Default::default()),
            nutrients: Some(Default::default()),
            mutualism: Some(Default::default()),
            detritus: Some(Default::default()),
            limits: Some(Default::default()),
            dormancy: Some(crate::rules::Dormancy::flat()),
            rot: Some(ecology::Rot { decomposer_bites: Some(ecology::DECOMPOSER_BITES), ..Default::default() }),
            spoilage: Some(Default::default()),
            repertoire: Some(crate::repertoire::Repertoire {
                founders: true,
                across_kingdoms: true,
                kingdom_draw: Some(super::KingdomDraw { living: true, ..Default::default() }),
                ..Default::default()
            }),
            place_memory: Some(Default::default()),
            played: Some(Played { lineage: 1, region_sites: 1 }),
            ..Default::default()
        };
        let grid = Self::starter_grid(seed);
        draft.sites = grid.width * grid.height;
        draft.density = Some(super::Density {
            columns: grid.side * grid.side * u64::from(draft.sites),
            ..Default::default()
        });
        draft.map = Some(map::Layout::Grid(grid));
        let drawn = draft.repertoire.as_ref().and_then(|r| r.kingdom_draw.as_ref()).expect("set above");
        let roster = drawn.draw(seed).expect("valid default draw");
        draft.lineages = roster.iter().map(|(_, n)| n).sum();
        let bodied: u32 = roster.iter().filter(|(form, _)| form.bodied()).map(|(_, n)| n).sum();
        draft.population = draft.population.max(MEMBERS * u64::from(bodied)).max(COVER * u64::from(draft.sites));
        draft
    }

    #[must_use]
    pub fn starter_grid(seed: u64) -> map::Grid {
        let mut grid = map::Grid::outline(seed);
        if crate::draw(seed, "world-outline", &[]) % 4 == 0 {
            let face = 1 + (crate::draw(seed, "world-face", &[]) % 6) as u32;
            grid.width = 3 * face;
            grid.height = 2 * face;
            grid.shape = "shape:sphere".into();
        }
        grid.suggest_sea(seed)
    }
}
