use super::window::{FACES, Laid, bricks_of};
use super::{CellBrick, Physics};
use crate::{
    Result,
    meaning::{credit, debit},
    schema::*,
    simulation::Simulation,
};
use isometer_space::cells::{self, BRICK};
use isometer_space::{Atlas, store};
use std::collections::{BTreeMap, BTreeSet};

fn batches(mut active: BTreeSet<[i64; 3]>, capacity: usize) -> Vec<Vec<[i64; 3]>> {
    let mut batches = Vec::new();
    let mut batch = Vec::new();
    while let Some(start) = active.pop_first() {
        let mut component = vec![start];
        let mut head = 0;
        while head < component.len() {
            let brick = component[head];
            head += 1;
            for delta in FACES {
                let adjacent = [0, 1, 2].map(|d| brick[d] + delta[d]);
                if active.remove(&adjacent) {
                    component.push(adjacent);
                }
            }
        }
        if !batch.is_empty() && batch.len() + component.len() > capacity / BRICK {
            batch.sort_unstable();
            batches.push(std::mem::take(&mut batch));
        }
        batch.append(&mut component);
    }
    if !batch.is_empty() {
        batch.sort_unstable();
        batches.push(batch);
    }
    batches
}

impl Simulation {
    pub(super) fn step_cells(&mut self, p: &Physics, t: Tick) -> Result<()> {
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        self.emitters_wake(p, t)?;
        let sites: Vec<Id> = self
            .state
            .cells
            .sites
            .iter()
            .filter(|(_, s)| s.bricks.values().any(|b| b.still < p.settle))
            .map(|(id, _)| *id)
            .collect();
        for site in sites {
            self.step_site(p, site, t)?;
        }
        Ok(())
    }

    fn emitters_wake(&mut self, p: &Physics, t: Tick) -> Result<()> {
        let Some(heat) = &p.heat else { return Ok(()) };
        let view = self.atlas()?;
        let mut wake: Vec<(Id, [i64; 3])> = Vec::new();
        for e in self
            .state
            .emitters
            .iter()
            .filter(|e| &e.channel == heat && e.expires.is_none_or(|x| x >= t))
        {
            wake.extend(bricks_of(&view, &e.shape)?.into_iter().map(|b| (e.site, b)));
        }
        for (site, b) in wake {
            let brick = self
                .state
                .cells
                .sites
                .entry(site)
                .or_default()
                .bricks
                .entry(b)
                .or_default();
            brick.still = 0;
        }
        Ok(())
    }

    pub(super) fn site_fluid(
        &mut self,
        p: &Physics,
        site: Id,
        fluid: u8,
        amount: i128,
        ground: bool,
    ) -> Result<()> {
        if amount == 0 {
            return Ok(());
        }
        let account = p.account(fluid).ok_or("a fluid with no account")?.clone();
        let held = self.state.sites.get(&site).ok_or("unknown site")?;
        if let Some(j) = self.journal.as_mut() {
            j.site(site, held);
        }
        let n = u64::try_from(amount.unsigned_abs()).map_err(|_| "a fluid amount past a ledger")?;
        let accounts = &mut self
            .state
            .sites
            .get_mut(&site)
            .expect("read above")
            .accounts;
        if amount > 0 {
            credit(accounts, &account, n)?;
        } else {
            debit(accounts, &account, n)?;
        }
        if ground {
            self.conserved = if amount > 0 {
                self.conserved.checked_add(u128::from(n))
            } else {
                self.conserved.checked_sub(u128::from(n))
            }
            .ok_or("matter underflow")?;
        }
        Ok(())
    }

    fn step_site(&mut self, p: &Physics, site: Id, t: Tick) -> Result<()> {
        let awake = self.state.cells.sites[&site]
            .bricks
            .iter()
            .filter(|(_, b)| b.still < p.settle)
            .map(|(k, _)| *k)
            .collect();
        let mut stamps = BTreeMap::new();
        let mut woken = BTreeMap::new();
        let mut burnt = Vec::new();
        let mut moved = false;
        for bricks in batches(awake, p.cap as usize) {
            let mut laid = self.lay_cells(p, site, bricks, t)?;
            for (f, n) in std::mem::take(&mut laid.buried) {
                self.site_fluid(p, site, f, -i128::from(n), true)?;
            }
            for &at in &laid.woken {
                self.site_fluid(
                    p,
                    site,
                    laid.w.fluid[at],
                    i128::from(laid.w.amount[at]),
                    true,
                )?;
                woken.insert(laid.cell(at), p.air);
            }
            let r = &p.cells;
            let before = laid.w.clone();
            let mut flux = cells::fall(&mut laid.w, r, false);
            flux.join(cells::fall(&mut laid.w, r, true));
            flux.join(cells::level(&mut laid.w, r, t));
            for (f, n) in flux.credited {
                self.site_fluid(p, site, f, i128::from(n), true)?;
            }
            stamps.extend(self.meet(p, site, &mut laid, t)?);
            let caught = cells::spread(&mut laid.w, r, self.genesis.seed, t);
            let (burning, consumed) = self.burn(p, site, &mut laid, &caught, t)?;
            burnt.extend(consumed);
            moved |= self.write_back(p, site, &laid, &before, burning)?;
        }
        if moved {
            self.state
                .cells
                .sites
                .get_mut(&site)
                .expect("a stepped site")
                .revision += 1;
        }
        if !woken.is_empty() {
            self.put_cells(site, woken)?;
        }
        self.sleep(p, site)?;
        self.stamp(site, stamps)?;
        self.burn_out(site, burnt)?;
        self.held_g1(p, site)
    }

    fn write_back(
        &mut self,
        p: &Physics,
        site: Id,
        laid: &Laid,
        before: &cells::Window,
        burning: BTreeMap<usize, super::Burning>,
    ) -> Result<bool> {
        let view = self.atlas()?;
        let side = view.footprint().side as i64;
        let baseline = store::Baseline::of(&view, site)?;
        let lid = |b: [i64; 3]| -> i64 {
            let base = b.map(|c| c * cells::SIDE);
            let mut top = i64::MIN;
            for x in base[0]..base[0] + cells::SIDE {
                for z in base[2]..base[2] + cells::SIDE {
                    if baseline.holds(x, z) {
                        top = top.max(baseline.top(x, z));
                    }
                }
            }
            top.saturating_add(p.ceiling)
        };
        let mut changed = BTreeSet::new();
        let mut opened = BTreeSet::new();
        let mut fluid_moved = false;
        let s = self
            .state
            .cells
            .sites
            .get_mut(&site)
            .expect("a stepped site");
        for (k, b) in laid.w.bricks.iter().enumerate() {
            let brick = s.bricks.get_mut(b).expect("a laid brick");
            let span = k * BRICK..(k + 1) * BRICK;
            let lit: BTreeMap<u16, super::Burning> = burning
                .range(span.clone())
                .map(|(at, x)| ((at % BRICK) as u16, *x))
                .collect();
            let same = laid.w.amount[span.clone()] == before.amount[span.clone()]
                && laid.w.fluid[span.clone()] == before.fluid[span.clone()]
                && laid.w.heat[span.clone()] == brick.heat[..]
                && lit == brick.burning;
            fluid_moved |= laid.w.amount[span.clone()] != brick.amount[..]
                || laid.w.fluid[span.clone()] != brick.fluid[..];
            brick.fluid.copy_from_slice(&laid.w.fluid[span.clone()]);
            brick.amount.copy_from_slice(&laid.w.amount[span.clone()]);
            brick.heat.copy_from_slice(&laid.w.heat[span.clone()]);
            brick.burning = lit;
            brick.still = if same { brick.still + 1 } else { 0 };
            if !same {
                changed.insert(*b);
            }
            for (d, off) in FACES.iter().enumerate() {
                let n = [0, 1, 2].map(|j| b[j] + off[j]);
                let beyond = n[0] * cells::SIDE >= side
                    || n[2] * cells::SIDE >= side
                    || n[0] < 0
                    || n[2] < 0
                    || (d == 3 && n[1] * cells::SIDE > lid(n));
                if beyond || laid.at.contains_key(&n) {
                    continue;
                }
                if face(d)
                    .any(|i| laid.w.amount[k * BRICK + i] > 0 || laid.w.heat[k * BRICK + i] > 0)
                {
                    opened.insert(n);
                }
            }
        }
        for b in &changed {
            for off in FACES {
                let n = [0, 1, 2].map(|j| b[j] + off[j]);
                if let Some(x) = s.bricks.get_mut(&n).filter(|x| x.still >= p.settle) {
                    x.still = 0;
                }
            }
        }
        for n in opened {
            s.bricks.entry(n).or_insert_with(CellBrick::default);
        }
        Ok(fluid_moved)
    }

    pub(super) fn put_cells(&mut self, site: Id, cells: BTreeMap<[i64; 3], u8>) -> Result<()> {
        let view = crate::terrain::View {
            hunks: Some(&self.state.hunks),
            ..crate::terrain::View::over(&self.genesis, &self.state.sites)?
        };
        let retain = self.genesis.world.hunks.store_log as usize;
        store::put(
            &view,
            &mut self.state.stores,
            BTreeMap::from([(site, cells)]),
            retain,
        )
        .map(|_| ())
    }

    fn sleep(&mut self, p: &Physics, site: Id) -> Result<()> {
        let water = p.cells.held;
        let full = p.full(water);
        let mut settled = BTreeMap::new();
        let s = self
            .state
            .cells
            .sites
            .get_mut(&site)
            .expect("a stepped site");
        for (b, brick) in s.bricks.iter_mut().filter(|(_, x)| x.still == p.settle) {
            for i in 0..BRICK {
                if full > 0 && brick.fluid[i] == water && brick.amount[i] == full {
                    settled.insert(cells::cell_of(*b, i), water);
                    brick.amount[i] = 0;
                    brick.fluid[i] = 0;
                }
            }
        }
        s.bricks.retain(|_, x| x.still < p.settle || !x.is_bare());
        if !settled.is_empty() {
            s.revision += 1;
        }
        if s.bricks.is_empty() {
            self.state.cells.sites.remove(&site);
        }
        if settled.is_empty() {
            return Ok(());
        }
        self.site_fluid(
            p,
            site,
            water,
            -(settled.len() as i128) * i128::from(full),
            true,
        )?;
        self.put_cells(site, settled)
    }

    pub(super) fn held_g1(&self, p: &Physics, site: Id) -> Result<()> {
        let totals = self
            .state
            .cells
            .sites
            .get(&site)
            .map(super::SiteCells::totals)
            .unwrap_or_default();
        let mut by_account: BTreeMap<&Key, u64> = BTreeMap::new();
        for (f, n) in &totals {
            let account = p.account(*f).ok_or("a cell fluid with no account")?;
            *by_account.entry(account).or_default() += n;
        }
        let accounts = &self.state.sites.get(&site).ok_or("unknown site")?.accounts;
        for (i, m) in p.cells.full.iter().enumerate() {
            let Some(account) = p.account(i as u8).filter(|_| *m > 0) else {
                continue;
            };
            let cells = by_account.get(account).copied().unwrap_or(0);
            if accounts.get(account).copied().unwrap_or(0) != cells {
                return Err(format!("site {site}'s {account} is not its cells' amounts").into());
            }
        }
        Ok(())
    }
}

fn face(d: usize) -> impl Iterator<Item = usize> {
    let k = d / 2;
    let v = if d % 2 == 1 { 7 } else { 0 };
    (0..BRICK).filter(move |i| [i & 7, (i >> 3) & 7, i >> 6][k] == v)
}
