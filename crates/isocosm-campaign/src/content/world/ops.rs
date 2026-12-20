use super::*;

impl CampaignWorld {
    pub fn resolve_storylet<'a, I>(
        &self,
        storylet: &StoryletProposal,
        hidden_fact_ids: I,
    ) -> Result<StoryletResolution, StoryletError>
    where
        I: IntoIterator<Item = &'a str>,
    {
        let hidden: BTreeSet<&str> = hidden_fact_ids.into_iter().collect();
        for tag in &storylet.requirements.faction_tags {
            if !self
                .factions()
                .values()
                .any(|faction| faction.authored.tags.contains(tag))
            {
                return Err(StoryletError::MissingFactionTag(tag.clone()));
            }
        }
        for fact in &storylet.requirements.hidden_facts {
            if !hidden.contains(fact.as_str()) {
                return Err(StoryletError::MissingHiddenFact(fact.clone()));
            }
        }
        for law in &storylet.requirements.world_laws {
            if !self.laws().contains_key(law) {
                return Err(StoryletError::MissingWorldLaw(law.clone()));
            }
        }

        let mut used = BTreeSet::new();
        let mut cast = BTreeMap::new();
        for role in &storylet.roles {
            let candidate = self.characters().values().find(|character| {
                !used.contains(character.key.as_str())
                    && role.tags.iter().all(|tag| character.tags.contains(tag))
            });
            let Some(candidate) = candidate else {
                return Err(StoryletError::UncastRole(role.key.clone()));
            };
            used.insert(candidate.key.as_str());
            cast.insert(role.key.clone(), candidate.key.clone());
        }
        Ok(StoryletResolution {
            cast,
            effects: storylet.effects.clone(),
        })
    }

    pub fn apply(&mut self, event: &WorldEvent) -> Result<(), WorldError> {
        match event {
            WorldEvent::Assert(assertion) => self.assert(assertion.clone()),
            WorldEvent::Storylet(value) => insert_same(&mut self.storylets, &value.key, value),
            WorldEvent::FactionSheet { faction, sheet } => {
                self.faction_sheets.insert(faction.clone(), sheet.clone());
                Ok(())
            },
            WorldEvent::FactionControlSet { faction, player } => {
                match player {
                    Some(name) => self.faction_control.insert(faction.clone(), name.clone()),
                    None => self.faction_control.remove(faction),
                };
                Ok(())
            },
            WorldEvent::PartyMoved { party, node } => {
                self.party_node.insert(party.clone(), node.clone());
                self.discover_around(party, node);
                Ok(())
            },
            WorldEvent::PartyPaceSet { party, pace } => {
                self.party_pace.insert(party.clone(), *pace);
                Ok(())
            },
            WorldEvent::NodeRevealed { party, node } => {
                self.reveal(party, node);
                Ok(())
            },
        }
    }

    pub fn faction_sheet(&self, faction: &str) -> Option<&BTreeMap<String, i64>> {
        self.faction_sheets.get(faction)
    }

    pub fn faction_controller(&self, faction: &str) -> Option<&str> {
        self.faction_control.get(faction).map(String::as_str)
    }

    pub fn overmap(&self) -> Overmap {
        let mut overmap = Overmap::new(String::new());
        overmap.nodes = self
            .places()
            .values()
            .map(|place| OvermapNode {
                id: place.key.clone(),
                name: place.name.clone(),
                at: place.position.unwrap_or((0, 0)),
                site: place.map.clone(),
            })
            .collect();
        overmap.edges = self
            .routes()
            .values()
            .map(|route| OvermapEdge {
                from: route.from.clone(),
                to: route.to.clone(),
                weight: route.weight.max(1),
                directed: false,
            })
            .collect();
        overmap
    }

    pub fn party_at(&self, party: &str) -> Option<&str> {
        self.party_node.get(party).map(String::as_str)
    }

    pub fn pace(&self, party: &str) -> i64 {
        self.party_pace.get(party).copied().unwrap_or(100)
    }

    pub fn travel_cost(&self, party: &str, from: &str, to: &str) -> Option<u64> {
        let (_, weight) = self.overmap().route(from, to)?;
        let pct = self.pace(party).max(1) as u64;
        Some(((weight as u64 * pct) / 100).max(1))
    }

    pub fn party_resource(&self, party: &str, key: &str) -> i64 {
        self.party_resources
            .get(party)
            .and_then(|store| store.get(key))
            .copied()
            .unwrap_or(0)
    }

    pub fn add_party_resource(&mut self, party: &str, key: &str, delta: i64) {
        let store = self.party_resources.entry(party.to_owned()).or_default();
        let amount = store.entry(key.to_owned()).or_insert(0);
        *amount += delta;
        if *amount <= 0 {
            store.remove(key);
        }
        if store.is_empty() {
            self.party_resources.remove(party);
        }
    }

    pub fn knows(&self, party: &str, node: &str) -> bool {
        self.party_known
            .get(party)
            .is_some_and(|known| known.contains(node))
    }

    pub fn reveal(&mut self, party: &str, node: &str) {
        self.party_known
            .entry(party.to_owned())
            .or_default()
            .insert(node.to_owned());
    }

    pub fn discover_around(&mut self, party: &str, node: &str) {
        self.reveal(party, node);
        let neighbours: Vec<String> = self
            .overmap()
            .neighbours(node)
            .into_iter()
            .map(|(id, _)| id.to_owned())
            .collect();
        for neighbour in neighbours {
            self.reveal(party, &neighbour);
        }
    }

    pub fn overmap_for(&self, party: &str) -> Overmap {
        let full = self.overmap();
        let Some(known) = self.party_known.get(party) else {
            return Overmap::new(full.name);
        };
        let mut out = Overmap::new(full.name);
        out.nodes = full
            .nodes
            .into_iter()
            .filter(|node| known.contains(&node.id))
            .collect();
        out.edges = full
            .edges
            .into_iter()
            .filter(|edge| known.contains(&edge.from) && known.contains(&edge.to))
            .collect();
        out
    }
}

pub(crate) fn insert_same<T: Clone + PartialEq>(
    values: &mut BTreeMap<String, T>,
    id: &str,
    value: &T,
) -> Result<(), WorldError> {
    if id.trim().is_empty() {
        return Err(WorldError::MissingId);
    }
    if let Some(existing) = values.get(id) {
        return if existing == value {
            Ok(())
        } else {
            Err(WorldError::ConflictingId(id.to_owned()))
        };
    }
    values.insert(id.to_owned(), value.clone());
    Ok(())
}
