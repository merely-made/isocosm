use super::cells::Cells;
use super::{Kind, PlaceId, Places, flood};
use crate::Result;
use crate::volume::Volume;
use std::collections::BTreeSet;

impl Places {
    pub fn rederive(&mut self, volume: &Volume, dirty: &[[[i64; 3]; 2]]) -> Result<()> {
        if volume.site != self.site {
            return Err("a volume of another site".into());
        }
        if dirty.is_empty() { return Ok(()); }
        let cells = Cells::new(volume, self.rules);
        let mut columns = BTreeSet::new();
        for [lo, hi] in dirty {
            for x in lo[0] - 1..hi[0] + 1 {
                for z in lo[2] - 1..hi[2] + 1 {
                    columns.insert([x, z]);
                }
            }
        }
        if columns.iter().any(|&[x, z]| {
            volume.holds(x, z) && (!volume.water_spans(x, z).is_empty()
                || self.labels.range([x, z, i64::MIN]..=[x, z, i64::MAX]).any(|(_, (_, id))| {
                    self.places[id].kind != Kind::Patch
                }))
        }) {
            *self = Self::derive(volume, self.rules)?;
            return Ok(());
        }
        let region = cells.columns(columns.iter().copied());
        let mut affected: BTreeSet<PlaceId> =
            region.iter().filter_map(|&a| self.label(a)).collect();
        let found = loop {
            let components: BTreeSet<[i64; 3]> = affected
                .iter()
                .filter_map(|id| self.places.get(id))
                .filter(|p| p.kind == Kind::Patch)
                .map(|p| p.component)
                .collect();
            affected.extend(
                self.places
                    .values()
                    .filter(|p| p.kind == Kind::Patch && components.contains(&p.component))
                    .map(|p| p.id),
            );
            let mut seeds = region.clone();
            seeds.extend(
                self.labels
                    .iter()
                    .filter(|(_, (_, id))| affected.contains(id))
                    .flat_map(|(k, (end, _))| (k[2]..=*end).map(move |y| [k[0], y, k[1]])),
            );
            let found = flood::components(&cells, seeds);
            let before = affected.len();
            for f in &found {
                affected.extend(f.cells.iter().filter_map(|&a| self.label(a)));
            }
            if affected.len() == before {
                break found;
            }
        };
        self.labels.retain(|_, (_, id)| !affected.contains(id));
        self.places.retain(|id, _| !affected.contains(id));
        self.passages
            .retain(|between, _| !between.iter().any(|id| affected.contains(id)));
        self.insert(&cells, found);
        Ok(())
    }
}
