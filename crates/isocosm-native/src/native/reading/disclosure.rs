use super::Reading;
use cosmograph::{asserted::Place, party::{self, Route}, schema::Id};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Geography<'a> {
    pub places: BTreeMap<Id, Option<&'a Place>>,
    pub routes: Vec<(Id, Route)>,
    pub residents: BTreeMap<Id, Option<Id>>,
}

impl<'a> Reading<'a> {
    pub fn geography(&self, viewers: &BTreeSet<Id>) -> cosmograph::Result<Geography<'a>> {
        let state = self.state();
        let mut known = BTreeSet::new();
        let mut residents = BTreeMap::new();
        let mut accounts = BTreeSet::new();
        for &viewer in viewers {
            let entity = state.population.get(viewer).ok_or("unknown entity")?;
            residents.insert(viewer, entity.resident_site().filter(|id| state.sites.contains_key(id)));
            known.extend(party::knowledge(&self.session.sim, viewer)?.sites);
            accounts.extend(self.session.sim.known_routes(viewer)?);
        }
        let places = known.iter().filter_map(|&id| Some((id, state.sites.get(&id)?.authored.as_ref()))).collect::<BTreeMap<_, _>>();
        let routes = accounts.into_iter().filter(|r| places.contains_key(&r.from) && places.contains_key(&r.to))
            .map(|route| (route.from, route)).collect();
        Ok(Geography { places, routes, residents })
    }
}
