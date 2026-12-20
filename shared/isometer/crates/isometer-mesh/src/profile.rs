use isometer_core::{BodyDocument, PartId, PartOrigin, wire};
use serde::{Deserialize, Serialize};
use std::ops::{Deref, DerefMut};

use crate::{MeshError, VolumeSource, flatten::flatten_attributed};

pub const PROFILE_SCHEMA: &str = wing_formats::BODY_SCHEMA;

pub const PROFILE_MAGIC: [u8; 8] = wing_formats::BODY_MAGIC;

pub const PROFILE_VERSION: u16 = wing_formats::BODY_VERSION;

pub const HEADER_LEN: usize = wing_formats::HEADER_LEN;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BodyProfile(pub wing_formats::BodyProfile);

impl Deref for BodyProfile {
    type Target = wing_formats::BodyProfile;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for BodyProfile {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

pub type ProfileError = wire::WireError;

impl BodyProfile {
    pub fn of(
        body: &BodyDocument,
        source: &impl VolumeSource,
        species: u32,
        origin: impl Fn(PartId) -> PartOrigin,
    ) -> Result<Self, MeshError> {
        let (flattened, attribution) = flatten_attributed(body, source)?;
        let parts = body.parts.iter().map(|part| origin(part.id)).collect();

        Ok(Self(wing_formats::BodyProfile {
            species,
            size: flattened.volume.size,
            origin: flattened.origin,
            cells: flattened.volume.into_voxels(),
            attribution,
            parts,
        }))
    }

    pub fn cell_count(&self) -> usize {
        self.size.iter().map(|d| *d as usize).product()
    }

    pub fn part_at(&self, body_space: [i32; 3]) -> Option<usize> {
        let index = self.index(body_space)?;
        match self.attribution.get(index).copied() {
            Some(0) | None => None,
            Some(slot) => Some(slot as usize - 1),
        }
    }

    pub fn origin_at(&self, body_space: [i32; 3]) -> Option<PartOrigin> {
        self.parts.get(self.part_at(body_space)?).copied()
    }

    pub fn material_at(&self, body_space: [i32; 3]) -> u8 {
        self.index(body_space)
            .and_then(|i| self.cells.get(i).copied())
            .unwrap_or(0)
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, ProfileError> {
        wire::frame(PROFILE_MAGIC, PROFILE_VERSION, self)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ProfileError> {
        let profile: Self = wire::unframe(PROFILE_MAGIC, PROFILE_VERSION, bytes)?;

        wing_formats::validate_body_profile(&profile.0)?;
        Ok(profile)
    }

    fn index(&self, body_space: [i32; 3]) -> Option<usize> {
        let mut local = [0u32; 3];
        for axis in 0..3 {
            let value = body_space[axis] - self.origin[axis];
            if value < 0 || value as u32 >= self.size[axis] {
                return None;
            }
            local[axis] = value as u32;
        }
        Some((local[0] + local[1] * self.size[0] + local[2] * self.size[0] * self.size[1]) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Volume, VolumeMap};
    use isometer_core::{Attachment, VolumeRef, Yaw};

    fn donated() -> (BodyDocument, VolumeMap) {
        let mut body = BodyDocument::new(VolumeRef::from_tag(1), [1, 1, 1]);
        body.attach(
            VolumeRef::from_tag(2),
            [1, 1, 1],
            Attachment {
                parent: body.root,
                offset: [2, 0, 0],
                yaw: Yaw::Zero,
            },
            Some(1),
        )
        .expect("the limb attaches");

        let mut volumes = VolumeMap::default();
        volumes.insert(VolumeRef::from_tag(1), Volume::solid([3, 3, 3], 1));
        volumes.insert(VolumeRef::from_tag(2), Volume::solid([3, 3, 3], 2));
        (body, volumes)
    }

    fn profile() -> BodyProfile {
        let (body, volumes) = donated();
        let origin = |id: PartId| match id.0 {
            1 => PartOrigin {
                from_species: Some(42),
                from_part: Some(3),
                epoch: 5,
            },
            _ => PartOrigin::default(),
        };
        BodyProfile::of(&body, &volumes, 7, origin).unwrap()
    }

    #[test]
    fn a_profile_round_trips() {
        let profile = profile();
        let bytes = profile.to_bytes().unwrap();
        assert_eq!(BodyProfile::from_bytes(&bytes).unwrap(), profile);
    }

    #[test]
    fn the_round_trip_keeps_part_provenance() {
        let read = BodyProfile::from_bytes(&profile().to_bytes().unwrap()).unwrap();

        assert_eq!(read.species, 7);
        assert_eq!(read.parts.len(), 2);
        assert!(
            !read.parts[0].is_incorporated(),
            "the root was there at founding"
        );
        assert_eq!(
            read.parts[1],
            PartOrigin {
                from_species: Some(42),
                from_part: Some(3),
                epoch: 5
            }
        );
    }

    #[test]
    fn the_profile_carries_no_core_types() {
        #[derive(serde::Deserialize, PartialEq, Debug)]
        struct ForeignOrigin {
            from_species: Option<u32>,
            from_part: Option<u32>,
            epoch: u64,
        }
        #[derive(serde::Deserialize, PartialEq, Debug)]
        struct ForeignProfile {
            species: u32,
            size: [u32; 3],
            origin: [i32; 3],
            cells: Vec<u8>,
            attribution: Vec<u16>,
            parts: Vec<ForeignOrigin>,
        }

        let bytes = profile().to_bytes().unwrap();
        let foreign: ForeignProfile = postcard::from_bytes(&bytes[HEADER_LEN..]).unwrap();

        assert_eq!(foreign.species, 7);
        assert_eq!(foreign.parts.len(), 2);
        assert_eq!(
            foreign.parts[1],
            ForeignOrigin {
                from_species: Some(42),
                from_part: Some(3),
                epoch: 5
            }
        );
        assert_eq!(foreign.cells.len(), foreign.attribution.len());
    }

    #[test]
    fn provenance_is_recoverable_per_voxel() {
        let profile = profile();
        let mut founding = 0;
        let mut incorporated = 0;

        for z in 0..profile.size[2] as i32 {
            for y in 0..profile.size[1] as i32 {
                for x in 0..profile.size[0] as i32 {
                    let at = [
                        x + profile.origin[0],
                        y + profile.origin[1],
                        z + profile.origin[2],
                    ];
                    match profile.origin_at(at) {
                        Some(origin) if origin.is_incorporated() => incorporated += 1,
                        Some(_) => founding += 1,
                        None => {},
                    }
                }
            }
        }

        assert!(founding > 0, "the root's voxels are attributed to the root");
        assert!(
            incorporated > 0,
            "the donated limb's voxels carry its origin"
        );
    }

    #[test]
    fn attribution_agrees_with_occupancy_everywhere() {
        let profile = profile();
        for (index, cell) in profile.cells.iter().enumerate() {
            assert_eq!(
                *cell != 0,
                profile.attribution[index] != 0,
                "cell {index} disagrees about being occupied"
            );
        }
    }

    #[test]
    fn empty_space_is_attributed_to_nobody() {
        let profile = profile();
        let far = [profile.origin[0] - 50, profile.origin[1], profile.origin[2]];
        assert_eq!(profile.part_at(far), None);
        assert_eq!(profile.origin_at(far), None);
        assert_eq!(profile.material_at(far), 0);
    }

    #[test]
    fn foreign_bytes_are_refused_as_not_a_profile() {
        assert_eq!(
            BodyProfile::from_bytes(b"NOTABODY and then some payload"),
            Err(ProfileError::WrongSchema {
                found: *b"NOTABODY",
                expected: PROFILE_MAGIC
            })
        );
    }

    #[test]
    fn a_short_read_is_refused_before_the_magic_check() {
        assert_eq!(
            BodyProfile::from_bytes(b"MESO"),
            Err(ProfileError::TooShort { got: 4 })
        );
    }

    #[test]
    fn a_future_version_is_diagnosed_rather_than_mis_decoded() {
        let mut bytes = profile().to_bytes().unwrap();
        bytes[8..10].copy_from_slice(&99u16.to_le_bytes());

        assert_eq!(
            BodyProfile::from_bytes(&bytes),
            Err(ProfileError::UnknownVersion {
                found: 99,
                expected: PROFILE_VERSION
            })
        );
    }

    #[test]
    fn a_future_version_refuses_even_when_the_payload_is_unreadable() {
        let mut bytes = PROFILE_MAGIC.to_vec();
        bytes.extend_from_slice(&7u16.to_le_bytes());
        bytes.extend_from_slice(&[0xff; 32]);

        assert_eq!(
            BodyProfile::from_bytes(&bytes),
            Err(ProfileError::UnknownVersion {
                found: 7,
                expected: PROFILE_VERSION
            })
        );
    }

    #[test]
    fn a_truncated_payload_is_malformed_not_a_version_problem() {
        let bytes = profile().to_bytes().unwrap();
        assert_eq!(
            BodyProfile::from_bytes(&bytes[..HEADER_LEN + 3]),
            Err(ProfileError::Malformed)
        );
    }

    #[test]
    fn a_self_contradicting_profile_is_refused() {
        let mut profile = profile();
        let cells = profile.cell_count();
        profile.attribution.truncate(cells - 1);
        let _ = cells;
        assert_eq!(
            BodyProfile::from_bytes(&framed(&profile)),
            Err(ProfileError::Inconsistent)
        );
    }

    #[test]
    fn attribution_naming_a_part_that_does_not_exist_is_refused() {
        let mut profile = profile();
        profile.attribution[0] = 99;
        assert_eq!(
            BodyProfile::from_bytes(&framed(&profile)),
            Err(ProfileError::Inconsistent)
        );
    }

    #[test]
    fn the_grid_agrees_with_the_plain_flatten() {
        let (body, volumes) = donated();
        let plain = crate::flatten(&body, &volumes).unwrap();
        let profile = BodyProfile::of(&body, &volumes, 7, |_| PartOrigin::default()).unwrap();

        assert_eq!(profile.size, plain.volume.size);
        assert_eq!(profile.origin, plain.origin);
        assert_eq!(profile.cells, plain.volume.into_voxels());
    }

    fn framed(profile: &BodyProfile) -> Vec<u8> {
        let mut bytes = PROFILE_MAGIC.to_vec();
        bytes.extend_from_slice(&PROFILE_VERSION.to_le_bytes());
        bytes.extend_from_slice(&postcard::to_allocvec(profile).unwrap());
        bytes
    }
}
