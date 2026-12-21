use crate::{
    Result,
    flows::{Holder, Leg, MadeBy},
    meaning::credit,
    rules::{AccountKind, Binding, Effect, Query},
    schema::*,
    simulation::{Receipt, Simulation},
};

impl Simulation {
    pub fn place(&mut self, site: Id, account: &str, amount: u64) -> Result<()> {
        if !matches!(
            self.genesis.rules.accounts.get(account),
            Some(AccountKind::Matter { .. })
        ) {
            return Err(format!("{account} is not a matter account"));
        }
        if amount == 0 {
            return Err("nothing to place".into());
        }
        let wide = u128::from(amount);
        let conserved = self.conserved.checked_add(wide).ok_or("matter overflow")?;
        let issued = self.issued.checked_add(wide).ok_or("matter overflow")?;
        let mut accounts = self.site(site)?.accounts.clone();
        credit(&mut accounts, account, amount)?;
        self.retain_sites([site], conserved)?;
        self.state.sites.get_mut(&site).ok_or("unknown site")?.accounts = accounts;
        self.issued = issued;
        let leg = Leg {
            from: (Holder::Dev, account.into()),
            to: (Holder::Site(site), account.into()),
            amount,
        };
        self.flowed(MadeBy::Command("PlaceMatter".into()), vec![leg], 1);
        Ok(())
    }

    fn issue(&mut self, entity: Id, account: &str, amount: u64) -> Result<()> {
        if !matches!(
            self.genesis.rules.accounts.get(account),
            Some(AccountKind::Matter { .. })
        ) {
            return Err(format!("{account} is not a matter account"));
        }
        let wide = u128::from(amount);
        let conserved = self.conserved.checked_add(wide).ok_or("matter overflow")?;
        let issued = self.issued.checked_add(wide).ok_or("matter overflow")?;
        credit(&mut self.state.population.lift(entity)?.accounts, account, amount)?;
        (self.conserved, self.issued) = (conserved, issued);
        let leg = Leg {
            from: (Holder::Dev, account.into()),
            to: (Holder::Entity(entity), account.into()),
            amount,
        };
        self.flowed(MadeBy::Command("ForceBirth".into()), vec![leg], 1);
        Ok(())
    }

    pub fn force_birth(&mut self, parent: Id) -> Result<Receipt> {
        let pop = &self.state.population;
        let e = pop.get(parent).filter(|e| e.alive).cloned().ok_or("no living parent")?;
        let ours = |q: &Query| match q {
            Query::Trait {
                who: Binding::Actor,
                key,
            } => e.traits.contains(key),
            _ => true,
        };
        let births = |d: &crate::rules::Process| {
            d.effects.iter().any(|f| matches!(f, Effect::Birth { .. })) && d.requires.iter().all(ours)
        };
        let (key, def) = self
            .genesis
            .rules
            .processes
            .iter()
            .find(|(_, d)| births(d))
            .map(|(k, d)| (k.clone(), d.clone()))
            .ok_or("its lineage has no birth process")?;
        for q in &def.requires {
            if let Query::Account {
                who: Binding::Actor,
                key,
                at_least,
            } = q
            {
                let held = e.accounts.get(key).copied().unwrap_or(0);
                if *at_least > held {
                    self.issue(parent, key, at_least - held)?;
                }
            }
        }
        Ok(self.execute(parent, None, &key, Some("dev:force-birth".into())))
    }

    pub fn kill(&mut self, entity: Id) -> Result<()> {
        let e = self.state.population.lift(entity)?;
        if !e.alive {
            return Err("not alive".into());
        }
        e.alive = false;
        Ok(())
    }

    pub fn issued(&self) -> u128 {
        self.issued
    }
}
