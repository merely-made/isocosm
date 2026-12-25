use super::*;
use isocosm_campaign::{CampaignWorld, DraftMap, LocalMapProposal, MapScale, StoryletProposal,
    StoryletRequirements};

pub fn quickstart_draft(pack: &cosmograph::quickstart::Pack) -> CampaignDraft {
    let mut world = CampaignWorld::default();
    world.storylets.insert("final".into(), StoryletProposal { key: "final".into(),
        entry: format!("{} goes on.", pack.name), tags: vec![],
        requirements: StoryletRequirements { faction_tags: vec![], hidden_facts: vec![], world_laws: vec![] },
        roles: vec![], effects: vec![] });
    let map = format!("{}-map", pack.key);
    CampaignDraft { id: pack.key.clone(), name: pack.name.clone(), world,
        maps: vec![DraftMap { scale: MapScale::Local, map: LocalMapProposal {
            id: map.clone(), name: pack.name.clone(), width: 4, height: 3,
            default_ground: "grass".into(), cells: vec![], spawn_zones: vec![], transitions: vec![],
            encounter_anchors: vec![] }, inhabitants: vec![] }],
        secrets: vec![], rewards: vec![], starting_map: map, final_storylet: "final".into() }
}

impl Campaign {
    pub fn from_quickstart_for(text: &str, seed: u64, mode: Execution, purpose: Purpose,
        offered: Option<Offered<'_>>) -> Result<Prepared, FoundingError> {
        let native = |reason| FoundingError::Native(ReplayError { phase: crate::native::Phase::Founding, reason });
        let pack = cosmograph::quickstart::parse(text).map_err(native)?;
        let (genesis, sites) = pack.genesis(seed).map_err(native)?;
        let world = cosmograph_host::founding::found(table_genesis(genesis), mode, purpose, offered)
            .map_err(native)?;
        pack.found(&mut |command| world.command(command), &sites).map_err(native)?;
        let replay = Replay::from_world_commands(world, []).map_err(FoundingError::Native)?;
        let content = Content::from_draft(&quickstart_draft(&pack))?;
        Ok(Prepared { campaign: Self { replay, content, origin: None }, private: CampaignStore::new() })
    }
}

#[cfg(feature = "endpoint")]
#[derive(Clone, Debug)]
pub struct Quickstart {
    pub name: String,
    pub seed: u64,
    pub edition: PackSet,
    pub pack: String,
}

#[cfg(feature = "endpoint")]
impl Quickstart {
    pub fn carried() -> Vec<(String, String)> {
        let named = |text: &&str| cosmograph::quickstart::parse(text).ok().map(|pack| (pack.name, (*text).to_owned()));
        cosmograph::quickstart::PACKS.iter().filter_map(|(_, text)| named(text)).collect()
    }

    pub fn found(&self) -> Result<BlankTable, String> {
        use crate::native::{GameBindings, stand, standing as ground};
        let pack = cosmograph::quickstart::parse(&self.pack)?;
        let content = blank::content(&self.name, &self.edition)?;
        let (mut genesis, sites) = pack.genesis(self.seed)?;
        blank::building_materials(&mut genesis);
        cosmograph::spatial::Templates::declare_footprint(&mut genesis)?;
        cosmograph::spatial::embodiment::declare_site(&mut genesis)?;
        let world = cosmograph_host::founding::found(table_genesis(genesis), Execution::Grouped, Purpose::Head, None)?;
        pack.found(&mut |command| world.command(command), &sites)?;
        let host = blank::joined(world.command(cosmograph::Command::Join)?)?;
        let (mut session, _) = world.into_parts()?;
        let mut bindings = GameBindings::decode(&ground::found(&mut session)?)?;
        let stood: Vec<_> = bindings.positions().iter()
            .map(|(key, held)| (key.clone(), held.placement.site, held.placement.at)).collect();
        let home = stood.first().map(|(_, site, _)| *site).or_else(|| sites.values().next().copied())
            .ok_or("that world has no place to open on")?;
        for (key, site, at) in stood { stand(&mut session, &mut bindings, &key, site, at, None)?; }
        let cells = ground::grid(&session, home, None, ground::SQUARE_FEET).cells_per_square;
        blank::seated(session, host, bindings.encode()?, &content, self.seed, cells)
    }
}
