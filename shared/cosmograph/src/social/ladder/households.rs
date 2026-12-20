use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Household {
    pub dwelling: Id,
    pub name: Option<String>,
    pub tenant: Id,
    pub agreement: Id,
    pub with: Id,
    pub does: Work,
    pub members: Vec<Id>,
}

impl Simulation {
    fn household_of(&self, tenant: Id, dwelling: Id, agreement: Id) -> Option<Household> {
        let a = self.state.agreements.get(&agreement)?;
        let site = self.state.population.get(tenant).filter(|e| e.alive)?.resident_site();
        let homed: BTreeSet<Id> = self.tenancies().into_iter().map(|t| t.0).collect();
        let kin = self.living_kin(tenant).into_iter().filter(|k| !homed.contains(k)
            && self.state.population.get(*k).and_then(Entity::resident_site) == site);
        let members = std::iter::once(tenant).chain(kin).collect::<BTreeSet<_>>().into_iter().collect();
        let name = self.state.sites.get(&dwelling).and_then(|s| s.authored.as_ref()).map(|p| p.name.clone());
        Some(Household { dwelling, name, tenant, agreement, with: a.asker, does: a.work.clone(), members })
    }

    pub fn household(&self, dwelling: Id) -> Result<Option<Household>> {
        crate::society()?;
        Ok(self.tenancies().into_iter().find(|t| t.1 == dwelling).and_then(|(t, d, a)| self.household_of(t, d, a)))
    }

    pub fn households_at(&self, sites: &BTreeSet<Id>) -> Result<Vec<Household>> {
        crate::society()?;
        let mut seen = BTreeSet::new();
        let mut held: Vec<Household> = self.tenancies().into_iter()
            .filter(|t| sites.contains(&t.1) && seen.insert(t.1))
            .filter_map(|(t, d, a)| self.household_of(t, d, a)).collect();
        held.sort_by_key(|h| h.dwelling);
        Ok(held)
    }
}
