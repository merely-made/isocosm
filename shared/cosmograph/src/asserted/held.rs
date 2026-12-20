use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Records {
    pub maps: BTreeMap<Key, MapEdit>,
    pub storylets: BTreeMap<Key, Applied>,
    pub packs: BTreeMap<Key, Applied>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub spread_ownership: BTreeMap<Key, (crate::spread::Identity, crate::projects::StockLot)>,
}

impl Records {
    pub fn is_empty(&self) -> bool {
        self.maps.is_empty() && self.storylets.is_empty() && self.packs.is_empty()
            && self.spread_ownership.is_empty()
    }
}

impl Simulation {
    fn map_site(&self, place: &str) -> Option<Id> {
        let drawn = place.strip_prefix("site:").and_then(|s| s.parse().ok());
        let drawn = drawn.filter(|id| self.state.sites.contains_key(id));
        drawn.or_else(|| self.authored_site(place).map(|(id, _)| id))
    }

    pub(super) fn assert_map(&mut self, m: &MapEdit) -> Result<()> {
        if let Some(was) = self.state.asserted.maps.get(&m.key) {
            return held(was, m, "map", &m.key).map(|_| ());
        }
        if self.map_site(&m.place).is_none() {
            return Err(format!("map {} names an unasserted place", m.key));
        }
        self.state.asserted.maps.insert(m.key.clone(), m.clone());
        Ok(())
    }

    pub(super) fn assert_group(&mut self, a: &Applied, pack: bool) -> Result<String> {
        let kind = if pack { "pack" } else { "storylet" };
        let held_now = match pack {
            true => self.state.asserted.packs.get(&a.key),
            false => self.state.asserted.storylets.get(&a.key),
        };
        if let Some(was) = held_now {
            return held(was, a, kind, &a.key).map(|_| format!("{kind}:{}", a.key));
        }
        let before = self.state.clone();
        for assertion in &a.asserts {
            if let Err(why) = self.assert(assertion) {
                self.state = before;
                return Err(why);
            }
        }
        let records = &mut self.state.asserted;
        let map = if pack { &mut records.packs } else { &mut records.storylets };
        map.insert(a.key.clone(), a.clone());
        Ok(format!("{kind}:{}", a.key))
    }
}
