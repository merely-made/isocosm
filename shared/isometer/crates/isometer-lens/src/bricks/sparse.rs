//! Immutable published classed pages, shared by queries and the renderer.
//! Logical slots survive camera motion. Only leaf payloads that change are
//! replaced. A legacy 3D-texture client may explicitly request an atlas.
use super::{
    AtlasLimits, BrickMapError as Error, BrickProjectionRevision as Revision, RetargetDelta,
};
use modulus::{
    ATLAS_SLOTS_X as X, ATLAS_SLOTS_Z as Z,
    pages::{Cells, Directory, Limits, Pages},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, OnceLock},
};

type Key = [i16; 3];
#[derive(Clone, Debug, PartialEq)]
struct Leaf {
    slot: u32,
    cells: Arc<Cells>,
}

#[derive(Clone, Debug)]
pub struct Selection {
    revision: Revision,
    extent: [u32; 3],
    origin: Key,
    rows: u32,
    leaves: BTreeMap<Key, Leaf>,
    by_slot: BTreeMap<u32, Key>,
    pointers: Vec<u32>,
    missing: BTreeSet<Key>,
    pages: OnceLock<Arc<Pages>>,
    legacy: OnceLock<Arc<Vec<u8>>>,
}

fn bounds(keys: &BTreeSet<Key>) -> (Key, [u32; 3]) {
    let first = [0, 1, 2].map(|i| keys.iter().map(|k| k[i]).min().unwrap_or_default());
    (
        first,
        [0, 1, 2].map(|i| {
            keys.iter()
                .map(|k| k[i].abs_diff(first[i]) as u32 + 1)
                .max()
                .unwrap_or(1)
        }),
    )
}

fn read(key: Key, raw: Option<&[u8]>) -> Result<Arc<Cells>, Error> {
    let raw = raw.ok_or(Error::MissingBrick { key })?;
    let cells: &Cells = raw.try_into().map_err(|_| Error::InvalidBrickLength {
        key,
        actual: raw.len(),
        expected: 512,
    })?;
    Ok(Arc::new(*cells))
}

impl Selection {
    pub(super) fn from_keys<'a>(
        revision: Revision,
        keys: impl IntoIterator<Item = Key>,
        brick: impl FnMut(Key) -> Option<&'a [u8]>,
    ) -> Result<Self, Error> {
        let keys: BTreeSet<_> = keys.into_iter().collect();
        let (_, extent) = bounds(&keys);
        // A CPU page directory is not a 3D pointer texture. Synthetic and
        // host-only queries can span the complete signed brick coordinate
        // range. GPU residency uses the explicit device limits instead.
        let mut limits = AtlasLimits::DEFAULT;
        limits.max_texture_dimension_3d = limits.max_texture_dimension_3d.max(*extent.iter().max().unwrap());
        let mut grid = Self::with_limits(revision, keys.len(), extent, limits)?;
        grid.replace(revision, keys, brick)?;
        Ok(grid)
    }
    pub(super) fn with_capacity(
        revision: Revision,
        rows: u32,
        extent: [u32; 3],
    ) -> Result<Self, Error> {
        Self::with_limits(
            revision,
            (rows.max(1) as usize) * (X * Z) as usize - 1,
            extent,
            AtlasLimits::DEFAULT,
        )
    }
    pub(super) fn with_limits(
        revision: Revision,
        bricks: usize,
        extent: [u32; 3],
        limits: AtlasLimits,
    ) -> Result<Self, Error> {
        let rows = limits.rows_for(bricks).ok_or(Error::TooManyBricks {
            actual: bricks,
            maximum: limits.max_bricks(),
        })?;
        let maximum = limits.max_texture_dimension_3d;
        if extent.iter().any(|&v| v > maximum) {
            return Err(Error::TextureDimensionExceeded {
                pointer_extent: extent,
                maximum,
            });
        }
        let count = extent
            .into_iter()
            .try_fold(1u32, |a, b| a.checked_mul(b).filter(|_| b > 0))
            .ok_or(Error::PointerVolumeOverflow {
                pointer_extent: extent,
            })? as usize;
        let mut pointers = Vec::new();
        pointers
            .try_reserve_exact(count)
            .map_err(|_| Error::AllocationFailed { entries: count })?;
        pointers.resize(count, 0);
        Ok(Self {
            revision,
            extent,
            origin: [0; 3],
            rows,
            leaves: BTreeMap::new(),
            by_slot: BTreeMap::new(),
            pointers,
            missing: BTreeSet::new(),
            pages: OnceLock::new(),
            legacy: OnceLock::new(),
        })
    }
    pub(super) fn retarget<'a>(
        &mut self,
        revision: Revision,
        keys: impl IntoIterator<Item = Key>,
        brick: impl FnMut(Key) -> Option<&'a [u8]>,
    ) -> Result<RetargetDelta, Error> {
        let keys: BTreeSet<_> = keys.into_iter().collect();
        if keys.iter().eq(self.leaves.keys()) {
            return Ok(RetargetDelta {
                loaded_slots: vec![],
                evicted: 0,
                retained: keys.len(),
            });
        }
        if revision.0 <= self.revision.0 {
            return Err(Error::ProjectionNotAdvanced {
                current: self.revision.0,
                offered: revision.0,
            });
        }
        self.replace(revision, keys, brick)
    }
    fn replace<'a>(
        &mut self,
        revision: Revision,
        keys: BTreeSet<Key>,
        mut brick: impl FnMut(Key) -> Option<&'a [u8]>,
    ) -> Result<RetargetDelta, Error> {
        if keys.len() > self.capacity() {
            return Err(Error::TooManyBricks {
                actual: keys.len(),
                maximum: self.capacity(),
            });
        }
        let (origin, extent) = bounds(&keys);
        if (0..3).any(|i| extent[i] > self.extent[i]) {
            return Err(Error::ExtentExceeded {
                extent,
                maximum: self.extent,
            });
        }
        let mut loaded = Vec::new();
        let mut free = (1..=self.capacity() as u32)
            .filter(|s| self.by_slot.get(s).is_none_or(|k| !keys.contains(k)));
        for &key in &keys {
            if !self.leaves.contains_key(&key) {
                loaded.push((
                    key,
                    Leaf {
                        slot: free.next().expect("checked capacity"),
                        cells: read(key, brick(key))?,
                    },
                ));
            }
        }
        let retained = keys.len() - loaded.len();
        let delta = RetargetDelta {
            loaded_slots: loaded.iter().map(|(_, v)| v.slot).collect(),
            evicted: self.leaves.len() - retained,
            retained,
        };
        self.origin = origin;
        self.revision = revision;
        self.leaves.retain(|k, _| keys.contains(k));
        self.leaves.extend(loaded);
        self.by_slot.clear();
        self.pointers.fill(0);
        self.missing.clear();
        for (&key, leaf) in &self.leaves {
            self.by_slot.insert(leaf.slot, key);
            let index = self.index(self.coord(key));
            self.pointers[index] = if leaf.cells.iter().any(|v| *v != 0) {
                leaf.slot
            } else {
                0
            };
        }
        self.pages.take();
        self.legacy.take();
        Ok(delta)
    }

    pub(super) fn refresh<'a>(
        &mut self,
        keys: impl IntoIterator<Item = Key>,
        mut brick: impl FnMut(Key) -> Option<&'a [u8]>,
    ) -> Result<Vec<u32>, Error> {
        let mut changes = Vec::new();
        for key in keys.into_iter().collect::<BTreeSet<_>>() {
            let slot = self.leaves.get(&key).ok_or(Error::UnknownKey { key })?.slot;
            changes.push((key, slot, read(key, brick(key))?));
        }
        let mut slots = Vec::with_capacity(changes.len());
        for (key, slot, cells) in changes {
            let index = self.index(self.coord(key));
            self.pointers[index] = if cells.iter().any(|v| *v != 0) {
                slot
            } else {
                0
            };
            self.leaves.insert(key, Leaf { slot, cells });
            slots.push(slot);
        }
        if !slots.is_empty() {
            self.pages.take();
            self.legacy.take();
        }
        Ok(slots)
    }
    pub(super) fn same_cells(&self, other: &Self) -> bool {
        self.leaves == other.leaves && self.missing == other.missing
    }
    pub fn capacity(&self) -> usize {
        (X * self.rows * Z - 1) as usize
    }
    pub fn projection_revision(&self) -> Revision {
        self.revision
    }
    pub fn origin(&self) -> Key {
        self.origin
    }
    pub fn pointer_extent(&self) -> [u32; 3] {
        self.extent
    }
    pub fn slots(&self) -> [u32; 3] {
        [X, self.rows, Z]
    }
    pub fn pointers(&self) -> &[u32] {
        &self.pointers
    }
    fn coord(&self, key: Key) -> [u32; 3] {
        [0, 1, 2].map(|i| key[i].abs_diff(self.origin[i]) as u32)
    }
    fn index(&self, [x, y, z]: [u32; 3]) -> usize {
        ((z * self.extent[1] + y) * self.extent[0] + x) as usize
    }
    pub fn pointer_coord(&self, slot: u32) -> Option<[u32; 3]> {
        self.by_slot.get(&slot).map(|k| self.coord(*k))
    }
    pub fn pointer_at(&self, coord: [u32; 3]) -> Option<u32> {
        (0..3)
            .all(|i| coord[i] < self.extent[i])
            .then(|| self.pointers[self.index(coord)])
    }
    pub fn slot_cells(&self, slot: u32) -> Option<&Cells> {
        Some(&self.leaves.get(self.by_slot.get(&slot)?)?.cells)
    }
    pub fn material_at(&self, at: [i32; 3]) -> u8 {
        let Some(key) = to_key(at.map(|n| n.div_euclid(8))) else {
            return 0;
        };
        let [x, y, z] = at.map(|n| n.rem_euclid(8) as usize);
        self.leaves
            .get(&key)
            .map_or(0, |v| v.cells[(y * 8 + z) * 8 + x])
    }
    fn keys_in_page_order(&self) -> impl Iterator<Item = Option<Key>> + '_ {
        let [w, h, d] = self.extent;
        (0..h).flat_map(move |y| {
            (0..d).flat_map(move |z| {
                (0..w).map(move |x| {
                    to_key([0, 1, 2].map(|i| i32::from(self.origin[i]) + [x, y, z][i] as i32))
                })
            })
        })
    }
    pub(super) fn set_coverage(&mut self, mut expected: impl FnMut(Key) -> bool) -> bool {
        let missing = self
            .keys_in_page_order()
            .flatten()
            .filter(|k| !self.leaves.contains_key(k) && expected(*k))
            .collect();
        if self.missing == missing {
            return false;
        }
        self.missing = missing;
        self.pages.take();
        true
    }
    pub fn missing(&self, key: [i32; 3]) -> bool {
        to_key(key).is_some_and(|k| self.missing.contains(&k))
    }
    pub fn pages(&self) -> &Arc<Pages> {
        self.pages.get_or_init(|| {
            static EMPTY: Cells = [0; 512];
            let refs: Vec<_> = self
                .keys_in_page_order()
                .map(|key| {
                    let Some(key) = key else { return Some(&EMPTY) };
                    if self.missing.contains(&key) {
                        return None;
                    }
                    Some(self.leaves.get(&key).map_or(&EMPTY, |v| v.cells.as_ref()))
                })
                .collect();
            let entries = refs.len() as u32;
            let budget = (entries as u64) * 544 + 4096;
            let mut directory = Directory::new(Limits {
                budget,
                max_binding: budget,
                max_entries: entries.max(512),
                alignment: 16,
            });
            let stage = directory
                .stage(0, self.extent, &refs)
                .expect("bounded classed page directory");
            directory.publish(stage).expect("fresh directory")
        })
    }
    pub fn atlas_extent(&self) -> [u32; 3] {
        self.slots().map(|n| n * 8)
    }
    pub fn atlas_slot_origin(&self, slot: u32) -> Option<[u32; 3]> {
        if slot == 0 || slot as usize > self.capacity() {
            return None;
        }
        let i = slot - 1;
        Some([i % X * 8, i / (X * Z) * 8, i / X % Z * 8])
    }
    pub fn slot_texels(&self, slot: u32) -> Option<Vec<u8>> {
        let cells = self.slot_cells(slot)?;
        let mut texels = Vec::with_capacity(512);
        for z in 0..8 {
            for y in 0..8 {
                let offset = (y * 8 + z) * 8;
                texels.extend_from_slice(&cells[offset..offset + 8]);
            }
        }
        Some(texels)
    }
    pub fn atlas(&self) -> &[u8] {
        self.legacy.get_or_init(|| {
            let [w, h, d] = self.atlas_extent().map(|n| n as usize);
            let mut out = vec![0; w * h * d];
            for leaf in self.leaves.values() {
                let [x, y, z] = self
                    .atlas_slot_origin(leaf.slot)
                    .unwrap()
                    .map(|n| n as usize);
                for dy in 0..8 {
                    for dz in 0..8 {
                        let offset = ((z + dz) * h + y + dy) * w + x;
                        let local = (dy * 8 + dz) * 8;
                        out[offset..offset + 8].copy_from_slice(&leaf.cells[local..local + 8]);
                    }
                }
            }
            Arc::new(out)
        })
    }
}

fn to_key([x, y, z]: [i32; 3]) -> Option<Key> {
    Some([x.try_into().ok()?, y.try_into().ok()?, z.try_into().ok()?])
}
