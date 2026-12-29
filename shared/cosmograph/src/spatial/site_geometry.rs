use crate::{Result, Simulation, operations::Window, schema::Id};
use isometer_space::{volume::Volume, places::{Places, Rules}};
use std::sync::{Arc, Mutex};

const CAPACITY: usize = 64;
const GEOMETRY: u64 = CAPACITY as u64 * 256 * 256;

fn volume_units(v: &Volume) -> u64 {
    let columns = v.max[0].abs_diff(v.min[0]).saturating_mul(v.max[1].abs_diff(v.min[1]));
    columns.saturating_add((v.ground().brick_count() as u64).saturating_mul(8))
}

fn place_units(p: &Places) -> u64 {
    let passages = p.passages.values().map(|p| 1 + p.clearances.len() as u64).sum::<u64>();
    p.label_runs() as u64 + p.places.len() as u64 + passages
}

pub(super) fn retain_geometry<T>(entries: &mut Vec<T>, units: impl Fn(&T) -> u64) {
    if entries.last().is_some_and(|new| units(new) > GEOMETRY) {
        entries.pop();
    }
    let mut left = GEOMETRY;
    let keep = entries.iter().rev().take(CAPACITY).take_while(|e| {
        let Some(rest) = left.checked_sub(units(e)) else { return false };
        left = rest;
        true
    }).count();
    entries.drain(..entries.len() - keep);
}

// Lattice heights include adjoining corner classes. A neighbour's edits
// are independent, but changing a shared elevation must invalidate both.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Relief {
    site: Id,
    seed: u64,
    heights: [i64;3],
    borders: Vec<Option<(Id,isometer_space::Border)>>,
}

#[derive(Clone,Debug)]
struct Source(std::sync::Weak<crate::simulation::Genesis>);
impl PartialEq for Source {
    fn eq(&self,other:&Self)->bool { self.0.ptr_eq(&other.0) }
}
impl Eq for Source {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Key {
    site: Id,
    window: Window,
    source: Source,
    relief: Vec<Relief>,
    revisions: [u64;3],
}
impl Key {
    fn of(sim: &Simulation, site: Id, window: &Window) -> Result<Self> {
        use isometer_space::Atlas;
        let view = sim.atlas()?;
        let sides=view.footprint().sides;
        let mut ids=std::collections::BTreeSet::from([site]);
        for side in 0..sides {
            ids.extend(isometer_space::lift::corner_class(&view,site,side).into_iter().map(|k|k.site));
        }
        let mut relief=Vec::with_capacity(ids.len());
        for id in ids {
            relief.push(Relief {
                site:id,
                seed:view.terrain_seed(id)?,
                heights:[view.elevation(id)?,view.relief(id)?,view.water(id)?],
                borders:(0..sides).map(|side|view.border(id,side)).collect(),
            });
        }
        let state=sim.state();
        let revisions=[
            state.stores.get(&site).map_or(0,|v|v.cache_revision()),
            state.hunks.get(&site).map_or(0,|v|v.cache_revision()),
            state.cells.sites.get(&site).map_or(0,|v|v.cache_revision()),
        ];
        Ok(Self{site,window:window.clone(),source:Source(Arc::downgrade(&sim.genesis)),relief,revisions})
    }
}

#[derive(Debug)]
pub struct SiteGeometry { key: Key, rules: Rules, pub volume: Arc<Volume>, pub places: Places }
impl SiteGeometry {
    pub(super) fn units(&self) -> u64 {
        volume_units(&self.volume).saturating_add(place_units(&self.places))
    }

    pub(crate) fn same_source(&self, other: &Self) -> bool {
        self.rules == other.rules && self.key == other.key
    }
    pub fn matches(&self, sim: &Simulation, site: Id, window: &Window, rules: Rules) -> bool {
        self.rules == rules && Key::of(sim, site, window).is_ok_and(|key| self.key == key)
    }
}

#[derive(Debug)]
struct Entry { key: Key, volume: Arc<Volume>, places: Vec<Arc<SiteGeometry>> }

impl Entry {
    fn units(&self) -> u64 {
        self.places.iter().fold(volume_units(&self.volume), |n, p| n.saturating_add(place_units(&p.places)))
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Cache(Arc<Mutex<Vec<Entry>>>);
impl Simulation {
    pub fn site_volume(&self, site: Id, window: &Window) -> Result<Arc<Volume>> {
        let key = Key::of(self, site, window)?;
        {
            let mut entries = self.spatial_geometry.0.lock().map_err(|_| "spatial geometry cache poisoned")?;
            if let Some(index) = entries.iter().position(|entry| entry.key == key) {
                let found = entries.remove(index);
                let volume = found.volume.clone();
                entries.push(found);
                let _hit = crate::profile::Span::new("terrain.volume.hit");
                return Ok(volume);
            }
        }
        let span = crate::profile::Span::new("terrain.volume");
        let volume = if super::embodiment::whole_site(self) {
            let view=crate::terrain::View::over(self.genesis(),&self.state().sites)?;
            let empty = isometer_space::store::empty(0);
            let store = self.state().stores.get(&site).unwrap_or(&empty);
            self.occupied(Volume::paged_stored(&view,site,window.min,window.max,window.depth,store)?)?
        } else {self.volume(site, window.min, window.max, window.depth)?};
        let volume = Arc::new(volume);
        drop(span);
        let mut entries = self.spatial_geometry.0.lock().map_err(|_| "spatial geometry cache poisoned")?;
        if let Some(existing) = entries.iter().find(|entry| entry.key == key) {
            return Ok(existing.volume.clone());
        }
        entries.push(Entry { key, volume: volume.clone(), places: Vec::new() });
        retain_geometry(&mut entries, Entry::units);
        Ok(volume)
    }

    pub fn site_geometry(&self, site: Id, window: &Window, rules: Rules) -> Result<Arc<SiteGeometry>> {
        let key = Key::of(self, site, window)?;
        {
            let mut entries = self.spatial_geometry.0.lock().map_err(|_| "spatial geometry cache poisoned")?;
            if let Some(index) = entries.iter().position(|entry| entry.key == key) {
                let entry = entries.remove(index);
                let found = entry.places.iter().find(|p| p.rules == rules).cloned();
                entries.push(entry);
                if let Some(found) = found {
                    let _hit = crate::profile::Span::new("terrain.places.hit");
                    return Ok(found);
                }
            }
        }
        let volume = self.site_volume(site, window)?;
        let _span = crate::profile::Span::new("terrain.places");
        let places = Places::derive(&volume, rules)?;
        let found = Arc::new(SiteGeometry { key: key.clone(), rules, volume, places });
        let mut entries = self.spatial_geometry.0.lock().map_err(|_| "spatial geometry cache poisoned")?;
        if let Some(index) = entries.iter().position(|entry| entry.key == key) {
            let entry = &mut entries[index];
            if let Some(existing) = entry.places.iter().find(|p| p.rules == rules) {
                return Ok(existing.clone());
            }
            if entry.places.len() == 4 { entry.places.remove(0); }
            entry.places.push(found.clone());
            let entry = entries.remove(index);
            entries.push(entry);
        } else {
            entries.push(Entry { key, volume: found.volume.clone(), places: vec![found.clone()] });
        }
        retain_geometry(&mut entries, Entry::units);
        Ok(found)
    }
}

#[test]
fn geometry_retention_keeps_a_bounded_recent_suffix_and_bypasses_large_windows() {
    let mut units = vec![4, 5, GEOMETRY - 5];
    retain_geometry(&mut units, |n| *n);
    assert_eq!(units, [5, GEOMETRY - 5]);
    units.push(GEOMETRY + 1);
    retain_geometry(&mut units, |n| *n);
    assert_eq!(units, [5, GEOMETRY - 5]);
    units.extend(0..100);
    retain_geometry(&mut units, |n| *n);
    assert_eq!(units, (36..100).collect::<Vec<_>>());
}
