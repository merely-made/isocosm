// SPDX-License-Identifier: MPL-2.0
use super::{UiState, Child};
use cambium::TextInput;
use cosmograph::{Execution, Founding, Session, bodied::BodyMap, preset::Preset, rules::Rule};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

mod comparison;
mod extent;
mod entry;
pub(super) mod diagram;
pub(super) mod fields;
mod outlook;
#[cfg(test)]
mod catalogue_tests;
#[cfg(test)]
mod tests;
mod view;
pub(super) use view::view;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry { Save, Watch, Play }

enum Version {
    Original,
    Edited,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    World,
    Body,
    Watch,
    Play,
}

pub(super) const ATLAS: u64 = 0x4d435f4d4150;

pub(crate) struct Panel {
    draft: Founding,
    generated_maps: BTreeMap<String, BodyMap>,
    habitats: BTreeMap<String, cosmograph::generate::WorldBody>,
    seed: TextInput,
    sea_height: TextInput,
    columns: TextInput,
    rows: TextInput,
    flooded: String,
    population: TextInput,
    cohort: TextInput,
    stock_min: TextInput,
    stock_max: TextInput,
    rings: TextInput,
    stock_death: TextInput,
    path: TextInput,
    page: Page,
    lineage: String,
    run: usize,
    bank_page: usize,
    lineage_page: usize,
    world_body_slot: usize,
    show_atlas: bool,
    site_number: TextInput,
    kingdom_min: TextInput,
    kingdom_max: TextInput,
    richness_min: TextInput,
    richness_max: TextInput,
    site: u64,
    session: Session,
    original: Option<Session>,
    flows: Vec<cosmograph::flows::Flow>,
    specimen_id: Option<u64>,
    part_id: Option<usize>,
    transfers: BTreeMap<u64, BTreeMap<String, u128>>,
    pub(super) notice: String,
    entry: entry::Choice,
    next_tick: Option<std::time::Instant>,
    outlook: outlook::Outlook,
}

mod sea;
use sea::{flooded, sea_height};

impl Panel {
    fn starter(seed: u64) -> Founding {
        Founding::starter(seed)
    }

    fn world_grid(seed: u64) -> cosmograph::map::Grid {
        Founding::starter_grid(seed)
    }

    fn generate(draft: &Founding) -> Result<Session, String> {
        let founded = mesocosm_runtime::Founded::of(draft.clone())?;
        Session::new(founded.genesis, Execution::Grouped)
    }

    pub(super) fn new(draft: Founding) -> Result<Self, String> {
        let session = Self::generate(&draft)?;
        Self::from_session(draft, session)
    }

    pub(super) fn from_session(draft: Founding, session: Session) -> Result<Self, String> {
        let generated_maps = draft.catalogue_body_maps()?;
        let lineage = draft
            .body_maps
            .keys()
            .next()
            .cloned()
            .or_else(|| {
                let played = session.sim.genesis().founding.as_ref()?.played?;
                let key = format!("lineage:{}", played.lineage);
                generated_maps.contains_key(&key).then_some(key)
            })
            .or_else(|| generated_maps.keys().next().cloned())
            .or_else(|| {
                session
                    .sim
                    .genesis()
                    .lineages
                    .keys()
                    .find(|k| k.starts_with("lineage:"))
                    .cloned()
            })
            .ok_or("no founding lineage")?;
        let site = *session.sim.state().sites.keys().next().ok_or("no founding sites")?;
        let distribution=draft.repertoire.as_ref().and_then(|r|r.kingdom_draw.as_ref()).cloned().unwrap_or_default();
        let extent = session.sim.genesis().grid().map(|g| [g.width, g.height]).unwrap_or_default();
        Ok(Self {
            columns: field(extent[0].into()),
            rows: field(extent[1].into()),
            lineage_page: 0,
            world_body_slot: 0,
            show_atlas: false,
            site_number: field(site),
            kingdom_min: field(distribution.kingdoms[0].into()),
            kingdom_max: field(distribution.kingdoms[1].into()),
            richness_min: field(distribution.per_kingdom[0].into()),
            richness_max: field(distribution.per_kingdom[1].into()),
            habitats: draft.world_body_recipes()?,
            generated_maps,
            seed: field(draft.seed),
            sea_height: TextInput::new(sea_height(&session).to_string()),
            flooded: flooded(&session),
            population: field(draft.population),
            cohort: field(draft.cohort_size),
            stock_min: field(draft.stock_min),
            stock_max: field(draft.stock_max),
            rings: TextInput::new(draft.daily.clone().unwrap_or_default().rings.iter()
                .map(|r| format!("{}:{}", r.hops, r.step)).collect::<Vec<_>>().join(", ")),
            stock_death: TextInput::new({
                let [n, d] = draft.stock_death.unwrap_or(cosmograph::rules::Hosting::DIE);
                format!("{n}/{d}")
            }),
            path: TextInput::new(""),
            draft,
            page: Page::World,
            lineage,
            run: 0,
            bank_page: 0,
            site,
            entry: entry::Choice::new(&session),
            session,
            original: None,
            specimen_id: None,
            part_id: None,
            flows: Vec::new(),
            transfers: BTreeMap::new(),
            notice: String::new(),
            next_tick: None,
            outlook: Default::default(),
        })
    }

    fn recipe(&self) -> Result<Founding, String> {
        let seed = self.seed.text().trim().parse().map_err(|_| "Seed must be a whole nonnegative number.")?;
        self.recipe_for_seed(seed)
    }

    fn recipe_for_seed(&self, seed: u64) -> Result<Founding, String> {
        let mut draft = self.draft.clone();
        let number = |name, value: &TextInput| {
            value
                .text()
                .trim()
                .parse::<u64>()
                .map_err(|_| format!("{name} must be a whole nonnegative number."))
        };
        draft.seed = seed;
        draft.population = number("Population", &self.population)?;
        draft.cohort_size = number("Cohort size", &self.cohort)?;
        draft.stock_min = number("Minimum stock", &self.stock_min)?;
        draft.stock_max = number("Maximum stock", &self.stock_max)?;
        if let Some(daily) = &mut draft.daily {
            daily.rings = mesocosm_runtime::parse_rings(self.rings.text().trim())?;
        }
        if draft.stock_death.is_some() {
            draft.stock_death = Some(self.stock_death.text().trim().split_once('/').and_then(|(n, d)| {
                let ratio: [u32; 2] = [n.parse().ok()?, d.parse().ok()?];
                (ratio[1] > 0 && ratio[0] <= ratio[1]).then_some(ratio)
            }).ok_or("Microbe deaths must be a share from 0 to 1, such as 1/20.")?);
        }
        self.read_extent(&mut draft)?;
        if let Some(dist)=draft.repertoire.as_mut().and_then(|r|r.kingdom_draw.as_mut()) {
            let bounds=|name,field| u32::try_from(number(name,field)?).map_err(|_|format!("{name} exceeds the founding range"));
            dist.kingdoms=[bounds("Minimum kingdoms",&self.kingdom_min)?,bounds("Maximum kingdoms",&self.kingdom_max)?];
            dist.per_kingdom=[bounds("Minimum lineages",&self.richness_min)?,bounds("Maximum lineages",&self.richness_max)?];
            draft.lineages=dist.draw(draft.seed)?.iter().map(|(_,n)|n).sum();
            if draft.seed != self.draft.seed
                && let Some(cosmograph::map::Layout::Grid(grid)) = &mut draft.map
            {
                let previous = Self::starter(self.draft.seed);
                let mut original = Self::world_grid(self.draft.seed);
                let custom_sea = original.sea != grid.sea;
                original.sea = grid.sea;
                if *grid == original {
                    let next = Self::starter(draft.seed);
                    *grid = Self::world_grid(draft.seed);
                    if custom_sea { grid.sea = original.sea; }
                    draft.sites = next.sites;
                    if draft.population == previous.population { draft.population = next.population; }
                    if let (Some(old), Some(new), Some(density)) =
                        (previous.density, next.density, &mut draft.density)
                        && density.columns == old.columns
                    {
                        density.columns = new.columns;
                    }
                }
            }
        }
        if let Some(cosmograph::map::Layout::Grid(grid)) = &mut draft.map {
            let height = self.sea_height.text().trim().parse::<i64>()
                .map_err(|_| "Sea height must be a signed whole number of cells.")?;
            if height != sea_height(&self.session) {
                grid.sea = cosmograph::map::Sea::Height { sea_height: height };
            }
        }
        if let Some(previous)=self.session.sim.genesis().founding.as_ref() {
            draft.carry_body_edits(previous)?;
        }
        Ok(draft)
    }

    fn project(&mut self) -> Result<(), String> {
        let draft = self.recipe()?;
        let session = Self::generate(&draft)?;
        if !session.sim.state().sites.contains_key(&self.site) {
            self.site = *session
                .sim
                .state()
                .sites
                .keys()
                .next()
                .ok_or("no founding sites")?;
        }
        self.habitats = draft.world_body_recipes()?;
        self.generated_maps = draft.catalogue_body_maps()?;
        self.population = field(draft.population);
        self.draft = draft;
        self.show_extent();
        if !session.sim.genesis().lineages.contains_key(&self.lineage) { self.lineage="lineage:0".into(); }
        self.lineage_page=0;
        self.run = self.map().map_or(0, |m| self.run.min(m.grammar.seed.len().saturating_sub(1)));
        self.sea_height = TextInput::new(sea_height(&session).to_string());
        self.flooded = flooded(&session);
        self.entry = entry::Choice::new(&session);
        self.session = session;
        self.outlook.invalidate();
        self.original = None;
        self.transfers.clear();
        self.flows.clear();
        self.specimen_id = None;
        self.part_id = None;
        self.page = Page::Watch;
        self.next_tick = None;
        Ok(())
    }

    pub(super) fn atlas(&self) -> Option<&Session> {
        (self.show_atlas && self.page == Page::Watch && self.session.sim.genesis().grid().is_some())
            .then_some(&self.session)
    }

    pub(super) fn playing(&self) -> bool {
        self.page == Page::Watch && self.next_tick.is_some()
    }

    pub(super) fn advance_clock(&mut self) {
        let now = std::time::Instant::now();
        if self.playing() && self.next_tick.is_some_and(|t| t <= now) {
            self.next_tick = Some(now + std::time::Duration::from_millis(350));
            if let Err(e) = self.seek(self.session.sim.state().tick.saturating_add(1)) {
                self.notice = e;
                self.next_tick = None;
            }
        }
    }

    pub(super) fn open_watch(&mut self) { self.page=Page::Watch; }

    fn seek(&mut self, tick: u64) -> Result<(), String> {
        let mut tick = tick.max(self.session.sim.genesis().started);
        if let Some(original) = &self.original {
            tick = tick.max(original.sim.genesis().started);
        }
        let current = self.session.sim.state().tick;
        if current == tick {
            return Ok(());
        }
        self.outlook.invalidate();
        self.flows = if let Some(original) = &self.original {
            let mut original = original.clone();
            let mut edited = self.session.clone();
            if tick < current {
                original = original.prefix(original.entries.partition_point(|e|e.tick<=tick),tick)?;
            } else {
                original.advance(tick - current)?;
            }
            let flows = Self::flows_at(&mut edited, tick)?;
            self.original = Some(original);
            self.session = edited;
            flows
        } else {
            Self::flows_at(&mut self.session, tick)?
        };
        self.transfers.clear();
        let state = self.session.sim.state();
        for flow in &self.flows {
            use cosmograph::flows::{Holder, MadeBy};
            let MadeBy::Process(process) = &flow.made_by else {
                continue;
            };
            let site = |holder: Holder| match holder {
                Holder::Site(id) => Some(id),
                other => other
                    .body()
                    .and_then(|id| state.population.get(id))?
                    .resident_site(),
            };
            let from = site(flow.from.0);
            let to = site(flow.to.0);
            for id in from
                .into_iter()
                .chain(to.filter(|dest| Some(*dest) != from))
            {
                *self
                    .transfers
                    .entry(id)
                    .or_default()
                    .entry(process.clone())
                    .or_default() += u128::from(flow.count) * u128::from(flow.amount);
            }
        }
        self.entry = entry::Choice::new(&self.session);
        Ok(())
    }

    fn flows_at(session: &mut Session, tick: u64) -> Result<Vec<cosmograph::flows::Flow>, String> {
        let current = session.sim.state().tick;
        let start = session.sim.genesis().started;
        let before = tick.saturating_sub(1).max(start);
        if current > before {
            *session = session.prefix(session.entries.partition_point(|e|e.tick<=before),before)?;
        } else {
            session.advance(before - current)?;
        }
        if tick == start {
            return Ok(Vec::new());
        }
        Ok(session.advance_tick_with_flows()?.flows)
    }

    fn add_map(&mut self) {
        self.draft
            .body_maps
            .entry(self.lineage.clone())
            .or_insert_with(BodyMap::single_run);
        self.run = 0;
    }

    fn map(&self) -> Option<&BodyMap> {
        self.draft
            .body_maps
            .get(&self.lineage)
            .or_else(|| self.generated_maps.get(&self.lineage))
    }

    fn map_mut(&mut self) -> &mut BodyMap {
        self.draft
            .body_maps
            .entry(self.lineage.clone())
            .or_insert_with(|| self.generated_maps[&self.lineage].clone())
    }

    fn bind(&mut self, tissue: String) {
        let idx = self.run;
        let map = self.map_mut();
        let run = &mut map.grammar.seed[idx];
        if let Some(region) = run.bears.as_ref().filter(|key| key.starts_with("region:")) {
            map.regions.insert(region.clone(), tissue);
        } else {
            run.bears = Some(tissue);
        }
        run.per_segment = run.per_segment.max(1);
    }

    fn repeat(&mut self, more: bool) {
        let tagma = self.run as u8;
        let rules = &mut self.map_mut().grammar.rules;
        let pos = rules
            .iter()
            .position(|rule| matches!(rule, Rule::Repeat { tagma: r, .. } if *r == tagma));
        if let Some(i) = pos {
            if let Rule::Repeat { by, .. } = &mut rules[i] {
                if more {
                    *by = by.saturating_add(1);
                } else if *by > 1 {
                    *by -= 1;
                } else {
                    rules.remove(i);
                }
            }
        } else if more {
            rules.push(Rule::Repeat { tagma, by: 1 });
        }
    }

    fn next_preset(&mut self) {
        self.draft.preset = match self.draft.preset {
            None => Some(Preset::TidalShelf),
            Some(Preset::TidalShelf) => Some(Preset::HeavyDeep),
            Some(Preset::HeavyDeep) => Some(Preset::LongYear),
            Some(Preset::LongYear) => None,
        };
    }

    fn load(&mut self) -> Result<(), String> {
        let path = self.path.text().trim();
        let source = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let mut loaded = Self::new(toml::from_str(&source).map_err(|e| format!("{e}"))?)?;
        loaded.path = self.path.clone();
        *self = loaded;
        Ok(())
    }

    fn load_map(&mut self) -> Result<(), String> {
        let source = std::fs::read_to_string(self.path.text().trim()).map_err(|e| e.to_string())?;
        let map: BodyMap = source.parse().map_err(|e| format!("{e}"))?;
        let mut draft = self.recipe()?;
        draft.body_maps.insert(self.lineage.clone(), map);
        self.draft = Self::new(draft)?.draft;
        self.run = 0;
        self.bank_page = 0;
        self.page = Page::Body;
        Ok(())
    }

    fn reopen(&mut self) -> Result<(), String> {
        let bytes = std::fs::read(self.path.text().trim()).map_err(|e| e.to_string())?;
        let save = cosmograph_host::save::WorldSave::decode(&bytes)?;
        let session = Session::load(save.native, Execution::Grouped)?;
        if !session.entries.is_empty() {
            return Err(
                "This save has player commands. Resume it in Mesocosm with --watch.".into(),
            );
        }
        let recipe = session
            .sim
            .genesis()
            .founding
            .clone()
            .ok_or("Save has no founding template")?;
        let tick = session.sim.state().tick;
        let hash = session.sim.state_hash();
        let mut loaded = Self::from_session(recipe, session)?;
        if tick > 0 {
            loaded.seek(tick - 1)?;
            loaded.seek(tick)?;
        }
        if loaded.session.sim.state_hash() != hash {
            return Err("Reopened projection differs from its saved state".into());
        }
        loaded.path = self.path.clone();
        loaded.page = Page::Watch;
        *self = loaded;
        Ok(())
    }

    pub(super) fn save(session: &Session, base: &Path) -> Result<PathBuf, String> {
        let g = session.sim.genesis();
        let root = g.founding.as_ref().ok_or("world has no founding recipe")?;
        let source = toml::to_string_pretty(root).map_err(|e| e.to_string())?;
        let tick = session.sim.state().tick;
        std::fs::create_dir_all(base).map_err(|e| e.to_string())?;
        for n in 1u64.. {
            let dir = base.join(format!("seed-{}-tick-{tick}-{n}", root.seed));
            match std::fs::create_dir(&dir) {
                Ok(()) => {
                    let result = (|| {
                        std::fs::write(dir.join("founding.toml"), &source)
                            .map_err(|e| e.to_string())?;
                        let mut maps = root.catalogue_body_maps()?;
                        maps.extend(root.body_maps.clone());
                        for (key, map) in &maps {
                            if let Some(id) = key
                                .strip_prefix("lineage:")
                                .and_then(|s| s.parse::<u32>().ok())
                            {
                                let data =
                                    toml::to_string_pretty(map).map_err(|e| e.to_string())?;
                                std::fs::write(dir.join(format!("lineage-{id}.toml")), data)
                                    .map_err(|e| e.to_string())?;
                            }
                        }
                        let save = cosmograph_host::save::WorldSave {
                            format: cosmograph_host::save::FORMAT_VERSION,
                            native: session.save(), sections: Default::default(),
                        };
                        cosmograph_host::file_save::create(&dir.join("world.cosm"), &save.encode()?)
                            .map_err(|e| e.to_string())
                    })();
                    if let Err(why) = result {
                        return Err(format!("Could not finish saving {}: {why}", dir.display()));
                    }
                    return Ok(dir);
                },
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        unreachable!()
    }
}

fn organ_reading(port: cosmograph::process::IntakePort, goods: &[cosmograph::process::Good]) -> Vec<String> {
    use cosmograph::process::{NisKind, Trade};
    let mut words = Vec::new();
    for (kind, food) in [
        (NisKind::Producer, "plant tissue"),
        (NisKind::Consumer, "animal tissue"),
        (NisKind::Decomposer, "decomposer tissue"),
    ] {
        if port.admits_live(kind) {
            words.push(format!("Can eat {food}"));
        }
    }
    for (enabled, label) in [
        (port.admits_deadstock(), "Can eat dead tissue"),
        (
            port.trades(Trade::Draws),
            "Draws the scarcest soil nutrient",
        ),
        (port.trades(Trade::Gives), "Can supply a trading partner"),
        (
            port.trades(Trade::Takes),
            "Can receive from a trading partner",
        ),
    ] {
        if enabled {
            words.push(label.into());
        }
    }
    for (index, good) in goods.iter().enumerate() {
        if port.emitted() & (1 << index) != 0 {
            words.push(format!("Gives off {}", good.key));
        }
        if port.admitted() & (1 << index) != 0 {
            words.push(format!("Takes up {}", good.key));
        }
    }
    let strength = port.strength();
    for (n, label) in [
        (strength.toxin, "Toxin"),
        (strength.spine, "Contact harm"),
        (strength.pierce, "Piercing strength"),
        (strength.crush, "Crushing strength"),
    ] {
        if n > 0 {
            words.push(format!("{label} {n}"));
        }
    }
    words
}

fn field(v: u64) -> TextInput {
    TextInput::new(v.to_string())
}
