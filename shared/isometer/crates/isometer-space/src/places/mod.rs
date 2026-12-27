mod cells;
mod columns;
mod flood;
mod join;
#[cfg(test)]
mod join_tests;
mod labels;
mod local;
mod neck;
mod passages;
mod route;
mod sight;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod reuse_tests;
#[cfg(test)]
mod segment_tests;

pub use join::join;
pub use route::{Body, route_over};
pub use sight::{ray, segment};

pub fn steps(volume: &Volume, rules: Rules, at: [i64; 3]) -> Vec<([i64; 3], i64)> {
    let cells = Cells::new(volume, rules);
    let climbs = |rise: i64| rise <= 0 || cells.climbable(rise);
    cells.steps(at).into_iter().filter(|(_, rise)| climbs(*rise)).collect()
}

#[cfg(test)]
pub(crate) fn stance(volume: &Volume, at: [i64; 3]) -> bool {
    Cells::new(volume, Rules::ruled(Cover::Sealed)).stance(at)
}

use crate::volume::Volume;
use crate::{Result, SiteId};
use cells::Cells;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Climb {
    pub rise: u32,
    pub run: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cap {
    ExtraSmall,
    Small,
    Medium,
    ExtraMedium,
    Large,
    ExtraLarge,
    Own([u32; 2]),
}

impl Cap {
    pub fn sides(self) -> [u32; 2] {
        match self {
            Cap::ExtraSmall => [16; 2],
            Cap::Small => [32; 2],
            Cap::Medium => [64; 2],
            Cap::ExtraMedium => [128; 2],
            Cap::Large => [256; 2],
            Cap::ExtraLarge => [512; 2],
            Cap::Own(sides) => sides.map(|s| s.max(1)),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cover {
    Sealed,
    #[default]
    Roofed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules {
    pub climb: Climb,
    pub cap: Cap,
    pub cover: Cover,
    pub neck: Option<u32>,
}

impl Rules {
    pub fn ruled(cover: Cover) -> Self {
        Self {
            climb: Climb { rise: 1, run: 1 },
            cap: Cap::Large,
            cover,
            neck: Some(2),
        }
    }
}

impl Default for Rules {
    fn default() -> Self {
        Self::ruled(Cover::default())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    Patch,
    Room,
    Water,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlaceId {
    pub site: SiteId,
    pub cell: [i64; 3],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub id: PlaceId,
    pub kind: Kind,
    pub cells: u64,
    pub centre: [i64; 3],
    pub component: [i64; 3],
    pub bounds: [[i64; 3]; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Clearance {
    pub width: u32,
    pub height: u32,
    pub step: u32,
    pub cells: [[i64; 3]; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    pub between: [PlaceId; 2],
    pub wet: bool,
    pub clearances: Vec<Clearance>,
    pub cost: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Places {
    pub site: SiteId,
    pub rules: Rules,
    pub places: BTreeMap<PlaceId, Place>,
    pub passages: BTreeMap<[PlaceId; 2], Passage>,
    #[serde(with = "labels")]
    labels: labels::Index,
}

impl Places {
    pub fn derive(volume: &Volume, rules: Rules) -> Result<Self> {
        check(rules)?;
        columns::derive(volume, rules)
    }

    #[cfg(test)]
    pub(super) fn by_cells(volume: &Volume, rules: Rules) -> Result<Self> {
        check(rules)?;
        let cells = Cells::new(volume, rules);
        let mut places = Self {
            site: volume.site,
            rules,
            places: BTreeMap::new(),
            passages: BTreeMap::new(),
            labels: BTreeMap::new(),
        };
        let found = flood::components(&cells, cells.everywhere());
        places.insert(&cells, found);
        Ok(places)
    }

    pub fn place_at(&self, [x, y, z]: [i64; 3]) -> Option<PlaceId> {
        let below = self.labels.range([x, z, i64::MIN]..=[x, z, y]).next_back()?;
        Some(below.1.1)
    }

    pub(super) fn label(&self, [x, y, z]: [i64; 3]) -> Option<PlaceId> {
        let (_, &(end, id)) = self.labels.range([x, z, i64::MIN]..=[x, z, y]).next_back()?;
        (y <= end).then_some(id)
    }

    pub fn label_runs(&self) -> usize {
        self.labels.len()
    }

    pub fn passages_of(&self, id: PlaceId) -> impl Iterator<Item = &Passage> {
        self.passages.values().filter(move |p| p.between.contains(&id))
    }

    fn insert(&mut self, cells: &Cells<'_>, found: Vec<flood::Found>) {
        for f in &found {
            for &[x, y, z] in &f.cells {
                labels::insert(&mut self.labels, [x, z, y], f.place.id);
            }
            self.places.insert(f.place.id, f.place.clone());
        }
        for passage in passages::of(cells, self, &found) {
            self.passages.insert(passage.between, passage);
        }
    }
}

fn check(rules: Rules) -> Result<()> {
    if rules.climb.run == 0 {
        return Err("a climb with no run".into());
    }
    Ok(())
}
