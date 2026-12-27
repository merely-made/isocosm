use super::*;
use crate::{
    Result, anatomy, directing,
    ecology::world_time::DETRITUS,
    flows::{Holder, Kind, Kinded, Leg, MadeBy},
    meaning,
    projects::{StockSource, guard_debit},
    rules::{Hosting, Rules},
    schema::{Id, Key, PartId, Tick},
    simulation::{Simulation, State},
};

const SOIL: &str = "world:soil";

type Taken = (Key, u64, Vec<(PartId, u64)>);

pub(crate) fn share(held: u64, [n, d]: [u32; 2]) -> u64 {
    if n == 0 {
        return 0;
    }
    let part = u128::from(held) * u128::from(n) / u128::from(d.max(1));
    u64::try_from(part).unwrap_or(held).max(1).min(held)
}

fn held_at(state: &State, at: Substrate, key: &str) -> u64 {
    stock::ledger(state, at).ok().and_then(|ledger| ledger.get(key)).copied().unwrap_or(0)
}

struct Turn<'a> {
    rules: &'a Rules,
    hosting: &'a Hosting,
    moves: Vec<Kinded>,
}

pub(crate) fn death_flow(state: &State, site: Id, host: Option<Id>, key: &str, amount: u64) -> Kinded {
    Kinded {
        made_by: MadeBy::Process("hosting:die".into()),
        leg: Leg {
            from: (host.map_or(Holder::Site(site), Holder::Entity), key.into()),
            to: (Holder::Site(site), SOIL.into()),
            amount,
        },
        kinds: [kind_of(state, key), None],
    }
}

impl Turn<'_> {
    fn die(&mut self, state: &mut State, key: &str, at: Substrate) -> Result<u64> {
        let stock = held_at(state, at, key);
        if self.hosting.die.is_none() || stock == 0 { return Ok(stock); }
        let (site, host, source) = match at {
            Substrate::Site(site) => (site, None, StockSource::Site(site)),
            Substrate::Host(id) => {
                let Some(site) = state.population.get(id).and_then(crate::schema::Entity::resident_site)
                    .filter(|site| state.sites.contains_key(site)) else { return Ok(stock) };
                (site, Some(id), StockSource::Entity(id))
            }
            Substrate::Place(_) => return Ok(stock),
        };
        let n = self.hosting.dying(stock, state.tick, site, key, host);
        if n == 0 || guard_debit(state, source, key, n).is_err() { return Ok(stock); }
        meaning::debit(stock::ledger_mut(state, at)?, key, n)?;
        meaning::credit(stock::ledger_mut(state, Substrate::Site(site))?, SOIL, n)?;
        self.moves.push(death_flow(state, site, host, key, n));
        Ok(stock - n)
    }

    fn record(&mut self, by: &str, from: (Holder, &str), to: (Holder, &str), amount: u64, kinds: [Option<Kind>; 2]) {
        let leg = Leg { from: (from.0, from.1.into()), to: (to.0, to.1.into()), amount };
        self.moves.push(Kinded { made_by: MadeBy::Process(format!("hosting:{by}")), leg, kinds });
    }

    fn rot(&mut self, state: &mut State, key: &str, site: Id, m: u64) -> Result<()> {
        let mut want = share(m, self.hosting.take);
        let surface = kind_of(state, key);
        for dead in [DETRITUS, SOIL] {
            if self.hosting.die.is_some() && dead == SOIL { continue; }
            let have = held_at(state, Substrate::Site(site), dead);
            let n = want.min(have);
            if n == 0 || !meaning::matter(self.rules, dead)
                || guard_debit(state, StockSource::Site(site), dead, n).is_err() {
                continue;
            }
            let ledger = stock::ledger_mut(state, Substrate::Site(site))?;
            meaning::debit(ledger, dead, n)?;
            meaning::credit(ledger, key, n)?;
            want -= n;
            self.record("rot", (Holder::Site(site), dead), (Holder::Site(site), key), n, [None, surface.clone()]);
        }
        Ok(())
    }

    fn feed(&mut self, state: &mut State, key: &str, host: Id, m: u64) -> Result<()> {
        let rules = self.rules;
        let Some(body) = state.population.get(host) else { return Ok(()) };
        let own = anatomy::own(rules, &body.lineage);
        let (kinds, mut e, mut want) = (kind_pair(body, state, key), body.clone(), share(m, self.hosting.take));
        let mut taken: Vec<Taken> = Vec::new();
        for account in [own.reserve, own.tissue].into_iter().flatten() {
            let ledger = e.accounts.get(&account).copied().unwrap_or(0);
            let have = match anatomy::anatomical(&e, rules, &account) {
                true => anatomy::held(&e, rules, &account) - ledger,
                false => ledger,
            };
            let n = want.min(have);
            if n == 0 || guard_debit(state, StockSource::Entity(host), &account, n).is_err() {
                continue;
            }
            let mut next = e.clone();
            let parts = match anatomy::take(&mut next, rules, &account, n) {
                Some(Ok(parts)) => parts,
                Some(Err(_)) => continue,
                None => {
                    meaning::debit(&mut next.accounts, &account, n)?;
                    Vec::new()
                },
            };
            meaning::credit(&mut next.accounts, key, n)?;
            (e, want) = (next, want - n);
            taken.push((account, n, parts));
        }
        if taken.is_empty() {
            return Ok(());
        }
        *state.population.lift(host)? = e;
        for (account, n, parts) in taken {
            for (holder, amount) in holders(host, n, &parts) {
                self.record("feed", (holder, &account), (Holder::Entity(host), key), amount, [kinds[0].clone(), kinds[1].clone()]);
            }
        }
        Ok(())
    }

    fn leak(&mut self, state: &mut State, key: &str, host: Id, m: u64) -> Result<()> {
        let rules = self.rules;
        let Some(body) = state.population.get(host) else { return Ok(()) };
        let Some(reserve) = anatomy::own(rules, &body.lineage).reserve else { return Ok(()) };
        let (kinds, mut e) = (kind_pair(body, state, key), body.clone());
        let mut n = share(m, self.hosting.give).min(e.accounts.get(key).copied().unwrap_or(0));
        if anatomy::anatomical(&e, rules, &reserve) {
            n = n.min(anatomy::room(&e, rules, &reserve));
        }
        if n == 0 || guard_debit(state, StockSource::Entity(host), key, n).is_err() {
            return Ok(());
        }
        meaning::debit(&mut e.accounts, key, n)?;
        let parts = match anatomy::give(&mut e, rules, &reserve, n) {
            Some(Ok(parts)) => parts,
            Some(Err(_)) => return Ok(()),
            None => {
                meaning::credit(&mut e.accounts, &reserve, n)?;
                Vec::new()
            },
        };
        *state.population.lift(host)? = e;
        for (holder, amount) in holders(host, n, &parts) {
            self.record("leak", (Holder::Entity(host), key), (holder, &reserve), amount, [kinds[1].clone(), kinds[0].clone()]);
        }
        Ok(())
    }

    fn enter(&mut self, state: &mut State, key: &str, site: Id) -> Result<()> {
        let hosts: Vec<_> = state.population.groups.iter().filter(|(_, g)| {
            let e = &g.entity;
            e.alive && e.resident_site() == Some(site) && e.lineage != key
                && !directing::is_participant(e) && e.kingdom != "kingdom:world"
        }).map(|(&first, g)| first..first + g.count).collect();
        let surface = kind_of(state, key);
        for host in hosts.into_iter().flatten() {
            let n = share(held_at(state, Substrate::Site(site), key), self.hosting.send);
            if n == 0 || guard_debit(state, StockSource::Site(site), key, n).is_err() {
                break;
            }
            meaning::debit(stock::ledger_mut(state, Substrate::Site(site))?, key, n)?;
            meaning::credit(&mut state.population.lift(host)?.accounts, key, n)?;
            self.record("enter", (Holder::Site(site), key), (Holder::Entity(host), key), n, [surface.clone(), surface.clone()]);
        }
        Ok(())
    }

    fn release(&mut self, state: &mut State, key: &str, host: Id, m: u64) -> Result<()> {
        let Some(site) = state.population.get(host).and_then(crate::schema::Entity::resident_site)
            .filter(|site| state.sites.contains_key(site)) else { return Ok(()) };
        if guard_debit(state, StockSource::Entity(host), key, m).is_err() {
            return Ok(());
        }
        meaning::debit(&mut state.population.lift(host)?.accounts, key, m)?;
        meaning::credit(stock::ledger_mut(state, Substrate::Site(site))?, key, m)?;
        let surface = kind_of(state, key);
        self.record("release", (Holder::Entity(host), key), (Holder::Site(site), key), m, [surface.clone(), surface]);
        Ok(())
    }
}

fn kind_of(state: &State, key: &str) -> Option<Kind> {
    let line = state.lineages.get(key)?;
    Some(Kind { lineage: key.into(), kingdom: line.kingdom.clone() })
}

fn kind_pair(body: &crate::schema::Entity, state: &State, key: &str) -> [Option<Kind>; 2] {
    [Some(Kind { lineage: body.lineage.clone(), kingdom: body.kingdom.clone() }), kind_of(state, key)]
}

fn holders(host: Id, n: u64, parts: &[(PartId, u64)]) -> Vec<(Holder, u64)> {
    match parts.is_empty() {
        true => vec![(Holder::Entity(host), n)],
        false => parts.iter().map(|(part, amount)| (Holder::Part(host, *part), *amount)).collect(),
    }
}

fn asleep(state: &State, at: Substrate) -> bool {
    let settled = &state.settled;
    !settled.is_empty()
        && match at {
            Substrate::Site(site) => settled.contains(&site),
            Substrate::Host(host) => state.population.get(host).and_then(|e| e.resident_site()).is_some_and(|s| settled.contains(&s)),
            Substrate::Place(_) => false,
        }
}

pub(crate) fn turn(state: &mut State, rules: &Rules, hosting: &Hosting) -> Result<Vec<Kinded>> {
    let mut turn = Turn { rules, hosting, moves: Vec::new() };
    let mut stocks: Vec<(Key, Substrate)> = transport::stocks(state).into_iter()
        .filter(|(_, identity)| matches!(identity, Identity::Surface(_)))
        .map(|(at, identity)| (identity.key(), at)).collect();
    stocks.sort();
    for (key, at) in stocks {
        if asleep(state, at) {
            continue;
        }
        let m = held_at(state, at, &key);
        let traits = state.lineages.get(&key).map(|l| l.traits.clone()).unwrap_or_default();
        if m == 0 {
            continue;
        }
        match at {
            Substrate::Site(site) => {
                if traits.contains(&hosting.rot) {
                    turn.rot(state, &key, site, m)?;
                }
                turn.die(state, &key, at)?;
                if traits.contains(&hosting.enter) {
                    turn.enter(state, &key, site)?;
                }
            },
            Substrate::Host(host) => match state.population.get(host).map(|e| e.alive) {
                Some(true) => {
                    let m = turn.die(state, &key, at)?;
                    if traits.contains(&hosting.feed) {
                        turn.feed(state, &key, host, m)?;
                    }
                    if traits.contains(&hosting.leak) {
                        turn.leak(state, &key, host, m)?;
                    }
                },
                Some(false) => turn.release(state, &key, host, m)?,
                None => {},
            },
            Substrate::Place(_) => {},
        }
    }
    Ok(turn.moves)
}

impl Simulation {
    pub(crate) fn next_turn(&self) -> Option<Tick> {
        let period = self.genesis.rules.hosting.as_ref()?.period;
        let s = &self.state;
        let surface: Vec<Key> = s.spreads.identities.iter()
            .filter(|identity| matches!(identity, Identity::Surface(_))).map(|identity| identity.key().clone()).collect();
        let stocked = |ledger: &crate::schema::Ledger| surface.iter().any(|key| ledger.get(key).is_some_and(|n| *n != 0));
        let turns = !surface.is_empty()
            && (s.sites.iter().any(|(site, held)| !s.settled.contains(site) && stocked(&held.accounts))
                || s.spreads.places.iter().any(|place| stocked(&place.accounts))
                || s.population.groups.values().any(|g| stocked(&g.entity.accounts) && !self.settles(&g.entity)));
        turns.then(|| (s.tick / period + 1).checked_mul(period)).flatten()
    }

    pub(crate) fn take_turn(&mut self, tick: Tick) -> Result<()> {
        let rules = &self.genesis.rules;
        let hosting = rules.hosting.as_ref().ok_or("no hosting rule")?;
        let mut candidate = self.state.clone();
        candidate.tick = tick;
        let moves = turn(&mut candidate, rules, hosting)?;
        if moves.is_empty() {
            self.state.tick = tick;
            return Ok(());
        }
        let before = self.matter();
        native::validate_state(&candidate, rules)?;
        dispatch_changed(&self.state, &mut candidate, rules)?;
        native::validate_state(&candidate, rules)?;
        if crate::simulation::matter(&candidate, rules) != before {
            return Err("a surface's turn does not conserve matter".into());
        }
        let mut accepted = self.clone();
        accepted.state = candidate;
        accepted.flowed_kinds(moves);
        self.publish_candidate(accepted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Execution, Founding};

    #[test]
    fn a_stock_reaches_the_same_hosts_after_an_administrative_split() {
        let mut g = Founding { sites: 1, population: 4, lineages: 1, cohort_size: 4, ..Default::default() }
            .generate().unwrap();
        let key = "world:soil";
        g.sites.get_mut(&0).unwrap().accounts.insert(key.into(), 3);
        let mut sim = Simulation::new(g, Execution::Grouped).unwrap();
        let first = *sim.state.population.groups.iter().find(|(_, c)| c.count == 4).unwrap().0;
        let before = sim.budget().total();
        let mut fine = sim.clone();
        for id in first..first + 4 {
            fine.state.population.lift(id).unwrap();
        }
        let rule = Hosting::default();
        for world in [&mut sim, &mut fine] {
            let mut turn = Turn { rules: &world.genesis.rules, hosting: &rule, moves: vec![] };
            turn.enter(&mut world.state, key, 0).unwrap();
            assert_eq!(turn.moves.len(), 3);
            assert_eq!(world.state.sites[&0].accounts[key], 0);
            assert_eq!(world.budget().total(), before);
        }
        assert_eq!(sim.entity_witness(), fine.entity_witness());
    }
}
