use crate::Runtime;
use cosmograph::{Command, Execution, Session,
    directing::readings, rules::{AccountKind, Hosting}, schema::{Id, Lineage, Method},
    simulation::Genesis, spread::{self, Identity, Placement, Substrate, Supply}};

pub const KEY: &str = "lineage:micro";
pub const ACCOUNT: &str = "matter:micro";
pub const SEED_AMOUNT: u64 = 24;
pub const GENES: [&str; 2] = ["gene:rot", "gene:enter"];
const SOIL: &str = "world:soil";

fn first_site(genesis: &Genesis) -> Result<Id, String> {
    let played = genesis.founding.as_ref().and_then(|f| f.played)
        .ok_or("--hosting needs a world with a played lineage")?;
    let lineage = format!("lineage:{}", played.lineage);
    let session = Session::new(genesis.clone(), Execution::Individuals)?;
    let sim = &session.sim;
    let site = sim.state().population.groups.values().map(|g| &g.entity)
        .find(|e| e.alive && e.method == Method::Deliberative && e.lineage == lineage)
        .and_then(|e| e.resident_site()).ok_or("--hosting found no played body's site")?;
    let regions = readings::regions(sim);
    let region = readings::region_of(&regions, site).ok_or("--hosting found no region for the played site")?;
    region.sites.iter().next().copied().ok_or_else(|| "the played region has no site".into())
}

pub fn declare(genesis: &mut Genesis) -> Result<(), String> {
    let hosting = Hosting {
        die: genesis.founding.as_ref().and_then(|f| f.stock_death),
        ..Hosting::default()
    };
    let site = first_site(genesis)?;
    let rules = &mut genesis.rules;
    rules.traits.extend([&hosting.rot, &hosting.feed, &hosting.leak, &hosting.enter].map(Clone::clone));
    rules.hosting = Some(hosting);
    rules.accounts.insert(ACCOUNT.into(), AccountKind::Matter {
        lineage: KEY.into(), reserve: false, provision: false });
    genesis.lineages.insert(KEY.into(), Lineage { registry: None, genome: None,
        form: None,
        parent: None, revision: 1, traits: GENES.map(String::from).into(), kingdom: "kingdom:micro".into(),
        development: None, decides: None, policy: None, movement: None, meals: Default::default(), regard: Default::default(),
        ate: Default::default(), held: Default::default() });
    let ledger = &mut genesis.sites.get_mut(&site).ok_or("the first site is absent")?.accounts;
    let soil = ledger.get_mut(SOIL).filter(|soil| **soil >= SEED_AMOUNT)
        .ok_or("--hosting needs soil at the played region's first site")?;
    *soil -= SEED_AMOUNT;
    *ledger.entry(ACCOUNT.into()).or_default() += SEED_AMOUNT;
    Ok(())
}

pub fn seeding(site: Id) -> [Command; 2] {
    let identity = Identity::Surface(KEY.into());
    [Command::Spread(spread::Command::Register(identity.clone())),
     Command::Spread(spread::Command::Place(Placement {
         source: Supply::Matter { from: Substrate::Site(site), account: ACCOUNT.into() },
         identity, at: Substrate::Site(site), amount: SEED_AMOUNT }))]
}

impl Runtime {
    pub fn seed_microbe(&mut self) -> Result<(), String> {
        let site = {
            let sim = self.sim();
            sim.state().sites.iter().find(|(_, site)| site.accounts.get(ACCOUNT).is_some_and(|n| *n >= SEED_AMOUNT))
                .map(|(id, _)| *id).ok_or("no site holds the microbe's seed")?
        };
        self.with_product(|product, world| {
            let mut game = product.spatial.clone();
            world.cut().and_then(|before| world.product(before, |session| {
                for command in seeding(site) { session.command(command)?; }
                game.refresh(session)?;
                crate::continuation::rebind(session, &mut game);
                game.validate(session)
            }))?;
            product.spatial = game;
            product.sync_loop(world);
            Ok(())
        })
    }
}
