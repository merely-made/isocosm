use super::{Content, PackSet, TableMetadata, table_genesis};
use crate::native::{GameBindings, SeatAction, SeatInput, SharedRosterInput, submit_game_access};
use crate::ruleset::State;
use cosmograph::{
    Command, Execution, Founding, Session,
    map::{Grid, Layout, Sea},
    schema::{Id, Material},
    simulation::Genesis,
};
use cosmograph_host::founding::{Purpose, campaign};
use cosmograph_overlay::{OrdinaryAccess, ParticipantHandle, Seat};
use isocosm_campaign::{
    StoryletProposal, StoryletRequirements,
};
use std::collections::{BTreeMap, BTreeSet};

pub const CELL_MICROMETRES: u64 = 304_800;
pub const CELLS_PER_SQUARE: u32 = 5;
pub const REGION_SIDE: u64 = 2048;
pub const CAMPAIGN_SECTION: &str = "isocosm-native:campaign";

pub const BUILDING_MATERIALS: [&str; 20] = [
    "build:grass",
    "build:sand",
    "build:gravel",
    "build:clay",
    "build:snow",
    "build:ice",
    "build:cobble",
    "build:stone-block",
    "build:brick",
    "build:marble",
    "build:plank",
    "build:log",
    "build:leaves",
    "build:thatch",
    "build:tile",
    "build:glass",
    "build:iron",
    "build:gold",
    "build:cloth",
    "build:lamp",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Land {
    #[default]
    Flat,
    Rolling,
    Hills,
}

impl Land {
    pub const ALL: [Land; 3] = [Land::Flat, Land::Rolling, Land::Hills];

    pub fn label(self) -> &'static str {
        match self {
            Land::Flat => "Flat",
            Land::Rolling => "Rolling",
            Land::Hills => "Hills",
        }
    }

    fn bands(self) -> ([i64; 2], [i64; 2]) {
        match self {
            Land::Flat => ([1, 1], [0, 0]),
            Land::Rolling => ([2, 8], [1, 4]),
            Land::Hills => ([4, 28], [4, 14]),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Blank {
    pub name: String,
    pub seed: u64,
    pub edition: PackSet,
    pub regions: [u32; 2],
    pub land: Land,
    pub living: bool,
}

pub struct BlankTable {
    pub session: Session,
    pub sections: BTreeMap<String, Vec<u8>>,
    pub host: Id,
}

impl BlankTable {
    /// Import a verified projection. Seating can add a participant and a window,
    /// but never changes an authored rule, reconstructs a population or runs a tick.
    pub fn projected(name:&str,edition:&PackSet,save:cosmograph_host::save::WorldSave,participant:Option<Id>,site:Option<Id>,cells_per_square:u32)->Result<Self,String>{
        if cells_per_square==0{return Err("A square must contain at least one cell.".into())}
        if save.sections.contains_key(crate::MODE) || save.sections.contains_key(CAMPAIGN_SECTION) {
            return Err("Open the existing campaign rather than replacing its seats.".into());
        }
        let world=cosmograph_host::world::World::resume(save,Execution::Grouped)?;
        let (mut session,extra)=world.into_parts()?;
        let seed=session.sim.genesis().seed;
        let tick=session.sim.state().tick;
        let content=content(name,edition)?;
        let host=if let Some(id)=participant {
            if !session.sim.state().population.get(id).is_some_and(cosmograph::directing::is_participant) {
                return Err("The selected deployment has no participant in this world.".into())
            }
            id
        } else {
            if session.sim.state().population.groups.values().any(|group|cosmograph::directing::is_participant(&group.entity)){
                return Err("Open this world's existing seats instead of joining it again.".into())
            }
            joined(session.command(Command::Join)?)?
        };
        if let Some(site)=site {
            session.sim.site(site)?;
            session.attach_window(host,"vtt".into(),cosmograph::attention::WindowAttention{
                examined:Some(cosmograph::attention::Region::Site(site)),..Default::default()
            })?;
        }
        let mut table=seated(session,host,GameBindings::decode(&[])?.encode()?,&content,seed,cells_per_square)?;
        for (name,bytes) in extra {
            if table.sections.insert(name,bytes).is_some(){return Err("Projection already carries table metadata.".into())}
        }
        let bindings=GameBindings::decode(&table.sections[crate::MODE])?;
        bindings.validate(&table.session)?;
        if table.session.sim.state().tick!=tick||!bindings.seats().is_some_and(|s|s.holds_gm(host)) {
            return Err("Seating the projection changed its time or failed to grant its founding seat.".into())
        }
        Ok(table)
    }
}

impl Blank {
    pub fn genesis(&self) -> Result<Genesis, String> {
        self.genesis_sized(REGION_SIDE)
    }

    pub fn genesis_sized(&self, side: u64) -> Result<Genesis, String> {
        let [width, height] = self.regions;
        if width.min(height) < 2 || width.max(height) > 16 {
            return Err("a new campaign map is 2 to 16 regions on a side".into());
        }
        let (elevation, relief) = self.land.bands();
        let mut draft = if self.living {
            let mut draft = Founding::starter(self.seed);
            draft.played = None;
            draft.movement = None;
            draft
        } else {
            Founding {
                seed: self.seed,
                population: 1,
                lineages: 2,
                cohort_size: 1,
                ecology: false,
                bodies: Some(Default::default()),
                unstocked_lineages: BTreeSet::from([0, 1]),
                ..Default::default()
            }
        };
        draft.sites = width * height;
        draft.base_unit_micrometres = CELL_MICROMETRES;
        draft.map = Some(Layout::Grid(Grid {
            shape: "shape:plane".into(),
            width,
            height,
            side,
            elevation,
            relief,
            sea: Sea::Height { sea_height: 0 },
        }));
        let mut genesis = draft.generate()?;
        if !self.living {
            genesis.founding = None;
            genesis
                .rules
                .processes
                .retain(|key, _| !key.starts_with("process:cycle-"));
        }
        building_materials(&mut genesis);
        genesis.world.hunks.flood_budget = 0;
        cosmograph::spatial::embodiment::declare_site(&mut genesis)?;
        let genesis = table_genesis(genesis);
        genesis.validate()?;
        Ok(genesis)
    }

    fn content(&self) -> Result<Content, String> {
        content(&self.name, &self.edition)
    }

    pub fn found(&self) -> Result<BlankTable, String> {
        self.found_sized(REGION_SIDE)
    }

    pub fn found_sized(&self, side: u64) -> Result<BlankTable, String> {
        let content = self.content()?;
        let genesis = self.genesis_sized(side)?;
        let mut session = if self.living {
            Session::new(genesis, Execution::Grouped)?
        } else {
            cosmograph_host::founding::found(genesis, Execution::Grouped, Purpose::Head, None)?
                .into_parts()?.0
        };
        let host = joined(session.command(Command::Join)?)?;
        if self.living {
            let first = *session.sim.state().sites.keys().next().ok_or("empty campaign")?;
            session.attach_window(host, "vtt".into(), cosmograph::attention::WindowAttention {
                examined: Some(cosmograph::attention::Region::Site(first)),
                ..Default::default()
            })?;
            session.command(Command::DailyRunning(true))?;
        }
        let game = GameBindings::decode(&[])?.encode()?;
        let table = seated(session, host, game, &content, self.seed, CELLS_PER_SQUARE)?;
        if !self.living {
            return Ok(table);
        }
        let witness = campaign::witness(&table.session, &table.sections, host)?;
        let world = campaign::admit(table.session, table.sections, host, Some(&witness))?;
        let (session, sections) = world.into_parts()?;
        let counts = witness.census();
        eprintln!("Living campaign opening check (one minute): {} wild, {} survived, {} new, {} lost.",
            counts.opening, counts.survivors, counts.new_lives, counts.losses);
        Ok(BlankTable { session, sections, host })
    }
}

pub(super) fn building_materials(genesis: &mut Genesis) {
    for key in BUILDING_MATERIALS {
        if genesis.world.materials.iter().all(|held| held.key != key) {
            genesis.world.materials.push(Material {
                key: key.into(),
                lineage: "world:ground".into(),
                density: None,
                account: None,
                flow: None,
                burn: None,
            });
        }
    }
}

pub(super) fn joined(outcome: String) -> Result<Id, String> {
    outcome
        .strip_prefix("participant:")
        .and_then(|id| id.parse().ok())
        .ok_or_else(|| "the host joined without a participant".into())
}

pub(super) fn content(name: &str, edition: &PackSet) -> Result<Content, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("a campaign needs a name".into());
    }
    let content = Content {
        id: name.to_lowercase().replace(char::is_whitespace, "-"),
        name: name.into(),
        // The region grid and local sites belong to the native world.
        maps: vec![],
        storylets: BTreeMap::from([(
            "start".into(),
            StoryletProposal {
                key: "start".into(),
                entry: format!("{name} begins."),
                tags: vec![],
                requirements: StoryletRequirements {
                    faction_tags: vec![],
                    hidden_facts: vec![],
                    world_laws: vec![],
                },
                roles: vec![],
                effects: vec![],
            },
        )]),
        rewards: vec![],
        starting_map: String::new(),
        final_storylet: "start".into(),
        table: TableMetadata::default(),
        edition: edition.clone(),
    };
    content.validate().map_err(|e| e.to_string())?;
    Ok(content)
}

pub(super) fn seated(
    mut session: Session,
    host: Id,
    mut game: Vec<u8>,
    content: &Content,
    seed: u64,
    cells_per_square: u32,
) -> Result<BlankTable, String> {
    let access = OrdinaryAccess {
        participant: ParticipantHandle(host),
        seat: Seat::Dm,
        // A played projection already has a subject. Use the same
        // observer the endpoint will resolve after the table opens.
        subject: session.sim.plays(host).map(cosmograph_overlay::EntityHandle),
    };
    let seats = serde_json::to_vec(&SeatInput::new(0, SeatAction::Configure));
    let roster = serde_json::to_vec(&SharedRosterInput {
        version: 1,
        expected_roster_revision: 0,
        players: BTreeSet::new(),
    });
    for input in [seats, roster] {
        let bytes = input.map_err(|e| e.to_string())?;
        game = submit_game_access(&mut session, game, &bytes, access)?.1;
    }
    let mut state = State::new(seed);
    state.cells_per_square = Some(cells_per_square);
    let campaign = serde_json::json!({ "content": content, "origin": null });
    let sections = BTreeMap::from([
        (crate::MODE.to_owned(), game),
        (
            CAMPAIGN_SECTION.to_owned(),
            serde_json::to_vec(&campaign).map_err(|e| e.to_string())?,
        ),
        (
            crate::ruleset::SECTION.to_owned(),
            serde_json::to_vec(&state).map_err(|e| e.to_string())?,
        ),
    ]);
    crate::ruleset::State::read(&sections)?;
    Ok(BlankTable {
        session,
        sections,
        host,
    })
}
