use super::{Region, WindowAttention};
use crate::{Result, schema::{Id, Key, Part, PartId, BodyDocument}, simulation::Simulation,
    directing::readings::{self, Mode, View}};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crowd { pub site: Id, pub lineage: Key, pub count: u64 }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisibleBody {
    pub count: u64,
    pub id: Id, pub lineage: Key, pub kingdom: Key, pub revision: u64,
    pub alive: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub allocations: BTreeMap<PartId, PartAllocation>,
    pub document: BodyDocument, pub patch: Option<isometer_space::places::PlaceId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartAllocation {
    pub capacity: u32,
    pub cells: BTreeMap<Key, u32>,
}

fn hash_lineage_stream(lineage: &str, tag: u64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ tag;
    for &b in lineage.as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h | 4
}

pub fn skin_parts(entity: &crate::schema::Entity) -> Vec<isometer_core::PartSkin> {
    let allocations = allocations(entity);
    let fallback_pattern = hash_lineage_stream(&entity.lineage, 0x5041_5432);
    let fallback_color = hash_lineage_stream(&entity.lineage, 0x434f_4c31);
    let fallback_motion = hash_lineage_stream(&entity.lineage, 0x4d4f_5433);
    entity
        .parts
        .iter()
        .map(|(&part, held)| {
            let allocation = allocations.get(&part);
            let shape = match entity.declared(part) {
                "" => crate::anatomy::name(entity, part).unwrap_or_default().to_owned(),
                declared => declared.to_owned(),
            };
            isometer_core::PartSkin {
                matter: held.matter.clone(),
                functions: allocation.map(|a| a.cells.clone()).unwrap_or_default(),
                capacity: allocation.map_or(0, |a| a.capacity),
                shape,
                form_genes: Vec::new(),
                form_seed: 0,
                color_seed: fallback_color,
                pattern_seed: fallback_pattern,
                motion_seed: fallback_motion,
                ..isometer_core::PartSkin::new(part)
            }
        })
        .collect()
}

pub fn allocations(entity: &crate::schema::Entity) -> BTreeMap<PartId, PartAllocation> {
    entity
        .living()
        .filter_map(|(id, p)| {
            let capacity = crate::anatomy::living_cells(entity.extent(id), p);
            (capacity > 0).then(|| {
                (
                    id,
                    PartAllocation {
                        capacity,
                        cells: p.cells.clone(),
                    },
                )
            })
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegionReading {
    pub site: Id,
    pub played: Option<Id>,
    pub bodies: Vec<VisibleBody>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InspectedBody { pub body: VisibleBody, pub parts: BTreeMap<PartId, Part> }

impl Simulation {
    pub fn skin_parts(&self, entity: &crate::schema::Entity) -> Vec<isometer_core::PartSkin> {
        let mut parts = skin_parts(entity);
        let streams = self
            .state
            .lineages
            .get(&entity.lineage)
            .and_then(|l| l.form.as_ref())
            .map(|g| g.streams);
        for item in &mut parts {
            if let Some(form) = self.part_form(entity, item.part) {
                item.shape = form.shape;
                item.form_genes = form.genes;
                item.form_seed = form.seed;
            }
            if let Some(s) = streams {
                if s[1] != 0 {
                    item.color_seed = s[1];
                }
                if s[2] != 0 {
                    item.pattern_seed = s[2];
                }
                if s[3] != 0 {
                    item.motion_seed = s[3];
                }
            }
        }
        parts
    }

    fn spatial_window(&self, participant: Id, window: u64, mode: Mode, observer: Option<Id>)
        -> Result<(WindowAttention, View)> {
        let (_, _, held) = self.attention_window(participant, window)?;
        let subject = self.observer(participant, observer)?.unwrap_or(Id::MAX);
        Ok((held, readings::view(self, subject, mode)))
    }

    pub fn far_crowds(&self, participant: Id, window: u64, mode: Mode) -> Result<Vec<Crowd>> {
        self.far_crowds_as(participant, window, mode, None)
    }

    pub fn far_crowds_as(&self, participant: Id, window: u64, mode: Mode, observer: Option<Id>)
        -> Result<Vec<Crowd>> {
        let (_, visible) = self.spatial_window(participant, window, mode, observer)?;
        let mut crowds = BTreeMap::<(Id, Key), u64>::new();
        for (first, count) in visible.things {
            let Some(entity) = self.state.population.get(first) else { continue; };
            let Some(site) = entity.resident_site() else { continue; };
            if !entity.alive || !visible.sites.contains(&site) { continue; }
            let total = crowds.entry((site, entity.lineage.clone())).or_default();
            *total = total.checked_add(count).ok_or("crowd multiplicity overflow")?;
        }
        Ok(crowds.into_iter().map(|((site, lineage), count)| Crowd { site, lineage, count }).collect())
    }

    pub fn region_reading(&self, participant: Id, window: u64, mode: Mode, site: Id)
        -> Result<RegionReading> {
        self.region_reading_as(participant, window, mode, site, None)
    }

    pub fn region_reading_as(&self, participant: Id, window: u64, mode: Mode, site: Id, observer: Option<Id>)
        -> Result<RegionReading> {
        let observer = self.observer(participant, observer)?;
        let (held, visible) = self.spatial_window(participant, window, mode, observer)?;
        if !visible.sites.contains(&site) { return Err("close-up site is outside native awareness".into()); }
        let watched = match held.examined {
            Some(Region::Site(id) | Region::Frame { site: id, .. }) => id == site,
            Some(Region::Location(id)) => {
                let actual = self.state.locations.get(&id).is_some_and(|l| l.sites.contains(&site));
                if mode == Mode::Creative { actual } else {
                    let observer = observer.ok_or("Location close-up has no actual played observer")?;
                    let known = self.known_locations(observer)?;
                    let location = known.get(&id).ok_or("Location identity has not been observed or told to this body")?;
                    actual && location.members.iter().chain(&location.extent).any(|record| match &record.statement {
                        crate::knowing::statements::Statement::LocationMembers { sites, .. }
                            | crate::knowing::statements::Statement::LocationExtent { sites, .. } => sites.contains(&site),
                        _ => false,
                    })
                }
            },
            None => false,
        };
        if !watched { return Err("close-up site is not this window's admitted region".into()); }
        let mut bodies = Vec::new();
        for (first, count) in visible.things {
            let Some(entity) = self.state.population.get(first) else { continue; };
            if entity.resident_site() != Some(site) { continue; }
            let Some(document) = &entity.body else { continue; };
            first.checked_add(count).ok_or("native identity interval overflow")?;
            bodies.push(VisibleBody { id: first, count, lineage: entity.lineage.clone(), kingdom: entity.kingdom.clone(),
                revision: entity.body_revision, alive:entity.alive,
                allocations: allocations(entity),
                document: document.clone(), patch: entity.patch });
        }
        Ok(RegionReading { site, played: observer.filter(|id|
            self.state.population.get(*id).is_some_and(|e| e.resident_site() == Some(site))), bodies })
    }

    pub fn inspected_body(&self, participant: Id, window: u64, mode: Mode, site: Id, id: Id)
        -> Result<InspectedBody> {
        self.inspected_body_as(participant, window, mode, site, id, None)
    }

    pub fn inspected_body_as(&self, participant: Id, window: u64, mode: Mode, site: Id, id: Id,
        observer: Option<Id>) -> Result<InspectedBody> {
        let region = self.region_reading_as(participant, window, mode, site, observer)?;
        let mut body = region.bodies.into_iter().find(|b| id >= b.id && id - b.id < b.count)
            .ok_or("examiner target is outside this window's visible close-up")?;
        let entity = self.state.population.get(id).ok_or("examiner target is no longer native")?;
        body.id = id;
        body.count = 1;
        let parts = entity.parts.iter().map(|(id, p)| (*id, Part::clone(p))).collect();
        Ok(InspectedBody { body, parts })
    }
}
