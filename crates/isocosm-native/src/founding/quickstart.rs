use super::*;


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
