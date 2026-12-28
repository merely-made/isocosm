use std::collections::BTreeMap;

use isometer_core::VolumeRef;
use serde::{Deserialize, Serialize};

use crate::voxel::Voxels;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Volume {
    pub size: [u32; 3],
    voxels: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeError {
    SizeMismatch { expected: usize, got: usize },
}

impl Volume {
    pub fn new(size: [u32; 3], voxels: Vec<u8>) -> Result<Self, VolumeError> {
        let expected = size.iter().map(|d| *d as usize).product::<usize>();
        if voxels.len() != expected {
            return Err(VolumeError::SizeMismatch {
                expected,
                got: voxels.len(),
            });
        }
        Ok(Self { size, voxels })
    }

    pub fn solid(size: [u32; 3], material: u8) -> Self {
        let count = size.iter().map(|d| *d as usize).product::<usize>();
        Self {
            size,
            voxels: vec![material; count],
        }
    }

    pub fn empty(size: [u32; 3]) -> Self {
        Self::solid(size, 0)
    }

    pub fn from_voxels(voxels: &Voxels) -> Self {
        let size = [voxels.dx as u32, voxels.dy as u32, voxels.dz as u32];
        let mut volume = Self::empty(size);
        for (x, y, z, palette_index) in voxels.iter() {
            volume.set(
                x as u32,
                y as u32,
                z as u32,
                palette_index.saturating_add(1),
            );
        }
        volume
    }

    pub fn content_ref(&self) -> VolumeRef {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"isometer.mesh.volume.v1");
        for size in self.size {
            hasher.update(&size.to_le_bytes());
        }
        hasher.update(&self.voxels);
        VolumeRef(*hasher.finalize().as_bytes())
    }

    pub fn into_voxels(self) -> Vec<u8> {
        self.voxels
    }

    pub fn voxel_count(&self) -> usize {
        self.voxels.len()
    }

    fn index(&self, x: u32, y: u32, z: u32) -> usize {
        (x + y * self.size[0] + z * self.size[0] * self.size[1]) as usize
    }

    pub fn get(&self, x: u32, y: u32, z: u32) -> u8 {
        if x >= self.size[0] || y >= self.size[1] || z >= self.size[2] {
            return 0;
        }
        self.voxels[self.index(x, y, z)]
    }

    pub fn set(&mut self, x: u32, y: u32, z: u32, material: u8) {
        if x >= self.size[0] || y >= self.size[1] || z >= self.size[2] {
            return;
        }
        let i = self.index(x, y, z);
        self.voxels[i] = material;
    }

    pub fn get_signed(&self, coord: [i64; 3]) -> u8 {
        if coord.iter().any(|c| *c < 0) {
            return 0;
        }
        self.get(coord[0] as u32, coord[1] as u32, coord[2] as u32)
    }

    pub fn is_empty(&self) -> bool {
        self.voxels.iter().all(|v| *v == 0)
    }

    pub fn solid_count(&self) -> usize {
        self.voxels.iter().filter(|v| **v != 0).count()
    }
}

pub trait VolumeSource {
    fn volume(&self, reference: VolumeRef) -> Option<&Volume>;

    fn resolve_part(&self, part: &isometer_core::Part) -> Option<(VolumeRef, &Volume)> {
        self.volume(part.volume).map(|volume| (part.volume, volume))
    }
}

#[derive(Clone, Debug, Default)]
pub struct VolumeMap {
    volumes: BTreeMap<[u8; 32], Volume>,
}

impl VolumeMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, reference: VolumeRef, volume: Volume) {
        self.volumes.insert(reference.0, volume);
    }

    pub fn len(&self) -> usize {
        self.volumes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.volumes.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (VolumeRef, &Volume)> {
        self.volumes.iter().map(|(k, v)| (VolumeRef(*k), v))
    }
}

impl VolumeSource for VolumeMap {
    fn volume(&self, reference: VolumeRef) -> Option<&Volume> {
        self.volumes.get(&reference.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_volume_is_fully_occupied() {
        let v = Volume::solid([2, 3, 4], 7);
        assert_eq!(v.solid_count(), 24);
        assert_eq!(v.get(1, 2, 3), 7);
        assert!(!v.is_empty());
    }

    #[test]
    fn out_of_bounds_reads_as_empty() {
        let v = Volume::solid([2, 2, 2], 1);
        assert_eq!(v.get(9, 0, 0), 0);
        assert_eq!(v.get_signed([-1, 0, 0]), 0);
        assert_eq!(v.get_signed([0, 0, 0]), 1);
    }

    #[test]
    fn size_and_voxels_must_agree() {
        let err = Volume::new([2, 2, 2], vec![1; 7]).unwrap_err();
        assert_eq!(
            err,
            VolumeError::SizeMismatch {
                expected: 8,
                got: 7
            }
        );
    }

    #[test]
    fn voxels_round_trip_into_a_volume_with_the_material_offset() {
        let mut voxels = Voxels::new(3, 4, 5);
        voxels.set(0, 0, 0, 0);
        voxels.set(2, 3, 4, 7);
        voxels.set(1, 2, 3, 254);
        voxels.set(1, 0, 0, 255);

        let volume = Volume::from_voxels(&voxels);

        assert_eq!(volume.size, [3, 4, 5], "dimensions carry across unchanged");
        assert_eq!(volume.voxel_count(), 60);
        assert_eq!(volume.solid_count(), voxels.filled());

        assert_eq!(volume.get(0, 0, 0), 1, "palette index 0 is material 1");
        assert_eq!(volume.get(2, 3, 4), 8);
        assert_eq!(volume.get(1, 2, 3), 255);
        assert_eq!(
            volume.get(1, 0, 0),
            255,
            "index 255 saturates, as documented"
        );
        assert_eq!(volume.get(0, 1, 0), 0, "an absent cell stays empty");

        for (x, y, z, palette_index) in voxels.iter() {
            assert_eq!(
                volume.get(x as u32, y as u32, z as u32),
                palette_index.saturating_add(1),
                "cell ({x}, {y}, {z}) moved"
            );
        }
    }

    #[test]
    fn the_two_grids_agree_on_axes_and_cell_order() {
        let mut voxels = Voxels::new(2, 3, 4);
        voxels.set(1, 0, 0, 0);
        voxels.set(0, 2, 0, 1);
        voxels.set(0, 0, 3, 2);

        let volume = Volume::from_voxels(&voxels);

        assert_eq!(volume.get(1, 0, 0), 1);
        assert_eq!(volume.get(0, 2, 0), 2, "the tall cell stays tall");
        assert_eq!(volume.get(0, 0, 3), 3, "the deep cell stays deep");

        let [sx, sy, _] = volume.size;
        let cells = volume.into_voxels();
        let idx = |x, y, z| (x + y * sx + z * sx * sy) as usize;
        assert_eq!(cells[idx(0, 2, 0)], 2);
        assert_eq!(cells[idx(0, 0, 3)], 3);
    }

    #[test]
    fn content_addresses_follow_content() {
        let a = Volume::solid([2, 2, 2], 1);
        let b = Volume::solid([2, 2, 2], 1);
        let different_cells = Volume::solid([2, 2, 2], 2);
        let different_size = Volume::solid([2, 2, 4], 1);

        assert_eq!(a.content_ref(), b.content_ref());
        assert_ne!(a.content_ref(), different_cells.content_ref());
        assert_ne!(a.content_ref(), different_size.content_ref());
    }

    #[test]
    fn map_resolves_by_reference() {
        let mut map = VolumeMap::new();
        let r = VolumeRef::from_tag(3);
        map.insert(r, Volume::solid([1, 1, 1], 2));
        assert!(map.volume(r).is_some());
        assert!(map.volume(VolumeRef::from_tag(4)).is_none());
    }
}
