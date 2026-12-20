use isometer_core::{BodyDocument, Yaw};

use crate::{MeshError, Volume, VolumeSource, place_point};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flattened {
    pub volume: Volume,
    pub origin: [i32; 3],
}

impl Flattened {
    pub fn at(&self, body_space: [i32; 3]) -> u8 {
        let local = [
            body_space[0] - self.origin[0],
            body_space[1] - self.origin[1],
            body_space[2] - self.origin[2],
        ];
        if local.iter().any(|c| *c < 0) {
            return 0;
        }
        self.volume
            .get(local[0] as u32, local[1] as u32, local[2] as u32)
    }
}

pub fn flatten(body: &BodyDocument, source: &impl VolumeSource) -> Result<Flattened, MeshError> {
    flatten_attributed(body, source).map(|(flattened, _)| flattened)
}

pub fn flatten_attributed(
    body: &BodyDocument,
    source: &impl VolumeSource,
) -> Result<(Flattened, Vec<u16>), MeshError> {
    let mut min = [i32::MAX; 3];
    let mut max = [i32::MIN; 3];
    let mut seen = false;

    for part in body.living() {
        let (pivot_at, pivot, yaw, volume) = resolve(body, source, part.id)?;
        for corner in volume_corners(volume) {
            let placed = place_point(corner, yaw, pivot, pivot_at);
            for axis in 0..3 {
                min[axis] = min[axis].min(placed[axis]);
                max[axis] = max[axis].max(placed[axis]);
            }
            seen = true;
        }
    }

    if !seen {
        return Ok((
            Flattened {
                volume: Volume::empty([1, 1, 1]),
                origin: [0, 0, 0],
            },
            vec![0; 1],
        ));
    }

    let size = [
        (max[0] - min[0] + 1) as u32,
        (max[1] - min[1] + 1) as u32,
        (max[2] - min[2] + 1) as u32,
    ];
    let mut grid = Volume::empty(size);
    let cells = size.iter().map(|d| *d as usize).product::<usize>();
    let mut attribution = vec![0u16; cells];

    for part in body.living() {
        let slot = part.id.0 as usize;
        let (pivot_at, pivot, yaw, volume) = resolve(body, source, part.id)?;
        let tag = u16::try_from(slot + 1).map_err(|_| MeshError::TooManyParts {
            parts: body.parts.len(),
        })?;

        for z in 0..volume.size[2] {
            for y in 0..volume.size[1] {
                for x in 0..volume.size[0] {
                    let material = volume.get(x, y, z);
                    if material == 0 {
                        continue;
                    }
                    let placed = place_point([x as i32, y as i32, z as i32], yaw, pivot, pivot_at);
                    let cell = [
                        (placed[0] - min[0]) as u32,
                        (placed[1] - min[1]) as u32,
                        (placed[2] - min[2]) as u32,
                    ];
                    grid.set(cell[0], cell[1], cell[2], material);
                    let index =
                        (cell[0] + cell[1] * size[0] + cell[2] * size[0] * size[1]) as usize;
                    attribution[index] = tag;
                }
            }
        }
    }

    Ok((
        Flattened {
            volume: grid,
            origin: min,
        },
        attribution,
    ))
}

type Placed<'a> = ([i32; 3], [i32; 3], Yaw, &'a Volume);

fn resolve<'a>(
    body: &BodyDocument,
    source: &'a impl VolumeSource,
    part: isometer_core::PartId,
) -> Result<Placed<'a>, MeshError> {
    let pivot_at = body
        .world_pivot(part)
        .ok_or(MeshError::Unplaceable { part })?;
    let yaw = body
        .world_yaw(part)
        .ok_or(MeshError::Unplaceable { part })?;
    let entry = body.part(part).ok_or(MeshError::Unplaceable { part })?;
    let (_, volume) = source.resolve_part(entry).ok_or(MeshError::MissingVolume {
        part,
        volume: entry.volume,
    })?;
    Ok((pivot_at, entry.pivot, yaw, volume))
}

fn volume_corners(volume: &Volume) -> [[i32; 3]; 8] {
    let hi = [
        volume.size[0].saturating_sub(1) as i32,
        volume.size[1].saturating_sub(1) as i32,
        volume.size[2].saturating_sub(1) as i32,
    ];
    [
        [0, 0, 0],
        [hi[0], 0, 0],
        [0, hi[1], 0],
        [0, 0, hi[2]],
        [hi[0], hi[1], 0],
        [hi[0], 0, hi[2]],
        [0, hi[1], hi[2]],
        [hi[0], hi[1], hi[2]],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VolumeMap;
    use isometer_core::{Attachment, PartId, VolumeRef};

    fn source() -> VolumeMap {
        let mut map = VolumeMap::new();
        map.insert(VolumeRef::from_tag(1), Volume::solid([4, 4, 4], 1));
        map.insert(VolumeRef::from_tag(2), Volume::solid([2, 2, 2], 7));
        map
    }

    const CORE_HALF: [i32; 3] = [2, 2, 2];
    const ARM_HALF: [i32; 3] = [1, 1, 1];

    fn body() -> BodyDocument {
        BodyDocument::new(VolumeRef::from_tag(1), CORE_HALF)
    }

    fn with_arm(offset: [i32; 3], yaw: Yaw) -> BodyDocument {
        let mut body = body();
        body.attach(
            VolumeRef::from_tag(2),
            ARM_HALF,
            Attachment {
                parent: PartId(0),
                offset,
                yaw,
            },
            None,
        )
        .unwrap();
        body
    }

    #[test]
    fn a_lone_body_is_centred_on_its_pivot() {
        let flat = flatten(&body(), &source()).unwrap();
        assert_eq!(flat.volume.size, [4, 4, 4]);
        assert_eq!(flat.origin, [-2, -2, -2]);
        assert_eq!(flat.volume.solid_count(), 64);
        assert_eq!(flat.at([0, 0, 0]), 1, "the core covers the origin");
    }

    #[test]
    fn an_attached_part_lands_where_its_pivot_says() {
        let flat = flatten(&with_arm([3, 0, 0], Yaw::Zero), &source()).unwrap();
        assert_eq!(flat.at([2, 0, 0]), 7);
        assert_eq!(flat.at([3, 0, 0]), 7);
        assert_eq!(flat.at([0, 0, 0]), 1, "the core is still there");
    }

    #[test]
    fn negative_placements_shift_the_origin_rather_than_clipping() {
        let flat = flatten(&with_arm([-3, 0, 0], Yaw::Zero), &source()).unwrap();
        assert_eq!(flat.origin[0], -4);
        assert_eq!(
            flat.at([-4, 0, 0]),
            7,
            "nothing was clipped off the low side"
        );
        assert_eq!(flat.at([0, 0, 0]), 1);
    }

    #[test]
    fn yaw_turns_a_part_about_its_pivot() {
        let straight = flatten(&with_arm([3, 0, 0], Yaw::Zero), &source()).unwrap();
        let turned = flatten(&with_arm([3, 0, 0], Yaw::Quarter), &source()).unwrap();

        assert_eq!(straight.volume.solid_count(), turned.volume.solid_count());
        assert_eq!(straight.volume.size, turned.volume.size);
        assert_eq!(straight.origin, turned.origin);
    }

    #[test]
    fn every_solid_voxel_survives_when_parts_do_not_overlap() {
        let flat = flatten(&with_arm([3, 0, 0], Yaw::Zero), &source()).unwrap();
        assert_eq!(flat.volume.solid_count(), 64 + 8);
    }

    #[test]
    fn flattening_is_deterministic() {
        let build = || flatten(&with_arm([4, 1, -2], Yaw::Half), &source()).unwrap();
        assert_eq!(build(), build());
    }

    #[test]
    fn a_missing_volume_is_reported() {
        let mut body = body();
        body.attach(
            VolumeRef::from_tag(99),
            ARM_HALF,
            Attachment {
                parent: PartId(0),
                offset: [3, 0, 0],
                yaw: Yaw::Zero,
            },
            None,
        )
        .unwrap();
        assert!(matches!(
            flatten(&body, &source()),
            Err(MeshError::MissingVolume { .. })
        ));
    }
}
