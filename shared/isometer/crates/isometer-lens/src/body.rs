use std::collections::BTreeMap;

use isometer_core::{
    BodyDocument, Part, PartId, VolumeRef,
    snapshot::{encode, hash_bytes},
};
use serde::{Deserialize, Serialize};

use crate::{CritterPose, MAX_CAPSULES, critter::Capsule};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyRevision(pub u64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyPlacement {
    pub ground: [f32; 3],
    pub scale: f32,
    pub tint: [f32; 3],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LensPart {
    pub part: PartId,
    pub volume: VolumeRef,
    pub origin: Option<u64>,
    pub capsule: u16,
    pub dependency: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BodyLensProjection {
    pub revision: BodyRevision,
    pub pose: CritterPose,
    pub parts: Vec<LensPart>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyProjectionError {
    Encode,
    InvalidScale,
    Unplaceable(PartId),
    TooManyCapsules { actual: usize, maximum: usize },
}

impl BodyLensProjection {
    pub fn project(
        body: &BodyDocument,
        placement: BodyPlacement,
    ) -> Result<Self, BodyProjectionError> {
        let living = body.living().count();
        if living > MAX_CAPSULES {
            return Err(BodyProjectionError::TooManyCapsules {
                actual: living,
                maximum: MAX_CAPSULES,
            });
        }
        Ok(Self::project_all(body, placement)?.0)
    }

    pub fn project_truncated(
        body: &BodyDocument,
        placement: BodyPlacement,
    ) -> Result<(Self, usize), BodyProjectionError> {
        Self::project_all(body, placement)
    }

    fn project_all(
        body: &BodyDocument,
        placement: BodyPlacement,
    ) -> Result<(Self, usize), BodyProjectionError> {
        if !placement.scale.is_finite() || placement.scale <= 0.0 {
            return Err(BodyProjectionError::InvalidScale);
        }
        let living: Vec<_> = body.living().collect();
        if living.len() > u16::MAX as usize {
            return Err(BodyProjectionError::TooManyCapsules {
                actual: living.len(),
                maximum: u16::MAX as usize,
            });
        }

        let body_bytes = encode(body).map_err(|_| BodyProjectionError::Encode)?;
        let revision = BodyRevision(hash_bytes(&body_bytes));
        let floor = body.aabb().min[1];
        let realize = |point: [i32; 3]| {
            [
                placement.ground[0] + point[0] as f32 * placement.scale,
                placement.ground[1] + (point[1] - floor) as f32 * placement.scale,
                placement.ground[2] + point[2] as f32 * placement.scale,
            ]
        };

        let mut capsules = Vec::with_capacity(living.len());
        let mut parts = Vec::with_capacity(living.len());
        for part in living {
            let (a, b, radius) = capsule_for(body, part, placement.scale)?;
            let pivot = body
                .world_pivot(part.id)
                .ok_or(BodyProjectionError::Unplaceable(part.id))?;
            let yaw = body
                .world_yaw(part.id)
                .ok_or(BodyProjectionError::Unplaceable(part.id))?;
            let placement_bits = [
                placement.ground[0].to_bits(),
                placement.ground[1].to_bits(),
                placement.ground[2].to_bits(),
                placement.scale.to_bits(),
                placement.tint[0].to_bits(),
                placement.tint[1].to_bits(),
                placement.tint[2].to_bits(),
            ];
            let dependency_bytes = encode(&(
                part.id,
                part.volume,
                part.half_extent,
                part.pivot,
                part.attachment,
                part.origin,
                pivot,
                yaw,
                floor,
                placement_bits,
            ))
            .map_err(|_| BodyProjectionError::Encode)?;
            let capsule = u16::try_from(capsules.len()).expect("admission checked above");
            capsules.push(Capsule {
                a: realize(a),
                ra: radius,
                b: realize(b),
                rb: radius,
            });
            parts.push(LensPart {
                part: part.id,
                volume: part.volume,
                origin: part.origin,
                capsule,
                dependency: hash_bytes(&dependency_bytes),
            });
        }

        let eyes = eyes_for(body, placement.scale, realize)?;
        let dropped = keep_widest(&mut capsules, &mut parts);
        Ok((
            Self {
                revision,
                pose: CritterPose::from_capsules(capsules, eyes, placement.tint),
                parts,
            },
            dropped,
        ))
    }

    pub fn changed_parts(&self, previous: &Self) -> Vec<PartId> {
        let before: BTreeMap<_, _> = previous
            .parts
            .iter()
            .map(|part| (part.part, part.dependency))
            .collect();
        let after: BTreeMap<_, _> = self
            .parts
            .iter()
            .map(|part| (part.part, part.dependency))
            .collect();
        before
            .keys()
            .chain(after.keys())
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .filter(|part| before.get(part) != after.get(part))
            .collect()
    }
}

fn keep_widest(capsules: &mut Vec<Capsule>, parts: &mut Vec<LensPart>) -> usize {
    let dropped = capsules.len().saturating_sub(MAX_CAPSULES);
    if dropped == 0 {
        return 0;
    }
    let girth = |capsule: &Capsule| capsule.ra.max(capsule.rb);
    let mut order: Vec<usize> = (0..capsules.len()).collect();
    order.sort_by(|a, b| {
        girth(&capsules[*b])
            .total_cmp(&girth(&capsules[*a]))
            .then(a.cmp(b))
    });
    let kept: std::collections::BTreeSet<usize> = order.into_iter().take(MAX_CAPSULES).collect();
    let mut index = 0;
    capsules.retain(|_| {
        let keep = kept.contains(&index);
        index += 1;
        keep
    });
    parts.retain(|part| kept.contains(&(part.capsule as usize)));
    for (slot, part) in parts.iter_mut().enumerate() {
        part.capsule = u16::try_from(slot).expect("the kept set is at most MAX_CAPSULES");
    }
    dropped
}

fn capsule_for(
    body: &BodyDocument,
    part: &Part,
    scale: f32,
) -> Result<([i32; 3], [i32; 3], f32), BodyProjectionError> {
    let half = part.half_extent.map(i32::abs);
    let axis = (0..3).max_by_key(|axis| half[*axis]).unwrap_or(0);
    let mut cross = (0..3)
        .filter(|other| *other != axis)
        .map(|other| half[other]);
    let (first, second) = (cross.next().unwrap_or(0), cross.next().unwrap_or(0));
    let radius_voxels = ((first + second) as f32 / 2.0).max(0.5);
    let run = ((half[axis] as f32 - radius_voxels).max(0.0)).round() as i32;
    let mut local_a = part.pivot;
    let mut local_b = part.pivot;
    local_a[axis] -= run;
    local_b[axis] += run;
    let a = body
        .place(part.id, local_a)
        .ok_or(BodyProjectionError::Unplaceable(part.id))?;
    let b = body
        .place(part.id, local_b)
        .ok_or(BodyProjectionError::Unplaceable(part.id))?;
    Ok((a, b, radius_voxels * scale))
}

fn eyes_for(
    body: &BodyDocument,
    scale: f32,
    realize: impl Fn([i32; 3]) -> [f32; 3],
) -> Result<[[f32; 4]; 2], BodyProjectionError> {
    let root = body
        .part(body.root)
        .ok_or(BodyProjectionError::Unplaceable(body.root))?;
    let side = (root.half_extent[0].abs() / 2).max(1);
    let up = (root.half_extent[1].abs() / 2).max(1);
    let front = root.half_extent[2].abs().max(1);
    let eye = |sign: i32| {
        let local = [
            root.pivot[0] + side * sign,
            root.pivot[1] + up,
            root.pivot[2] + front,
        ];
        body.place(root.id, local)
            .map(|point| {
                let at = realize(point);
                [at[0], at[1], at[2], (scale * 0.28).max(0.08)]
            })
            .ok_or(BodyProjectionError::Unplaceable(root.id))
    };
    Ok([eye(-1)?, eye(1)?])
}

#[cfg(test)]
mod tests {
    use super::*;
    use isometer_core::{Attachment, Yaw};

    fn body() -> BodyDocument {
        let mut body = BodyDocument::new(VolumeRef::from_tag(1), [2, 2, 2]);
        body.attach(
            VolumeRef::from_tag(2),
            [1, 1, 3],
            Attachment {
                parent: body.root,
                offset: [3, 0, 0],
                yaw: Yaw::Quarter,
            },
            Some(1),
        )
        .unwrap();
        body
    }

    fn placement() -> BodyPlacement {
        BodyPlacement {
            ground: [20.0, 4.0, 30.0],
            scale: 0.5,
            tint: [0.3, 0.7, 0.4],
        }
    }

    #[test]
    fn every_capsule_points_back_to_one_living_part() {
        let body = body();
        let projected = BodyLensProjection::project(&body, placement()).unwrap();
        assert_eq!(projected.pose.capsules.len(), 2);
        assert_eq!(
            projected
                .parts
                .iter()
                .map(|part| part.part)
                .collect::<Vec<_>>(),
            vec![PartId(0), PartId(1)]
        );
        assert_eq!(
            projected.parts[1].origin,
            body.part(PartId(1)).unwrap().origin
        );
    }

    #[test]
    fn adding_one_part_invalidates_only_that_part() {
        let before_body = body();
        let mut after_body = before_body.clone();
        let added = after_body
            .attach(
                VolumeRef::from_tag(3),
                [1, 1, 1],
                Attachment {
                    parent: after_body.root,
                    offset: [-3, 0, 0],
                    yaw: Yaw::Zero,
                },
                None,
            )
            .unwrap();
        let before = BodyLensProjection::project(&before_body, placement()).unwrap();
        let after = BodyLensProjection::project(&after_body, placement()).unwrap();
        assert_eq!(after.changed_parts(&before), vec![added]);
        assert_ne!(after.revision, before.revision);
    }

    #[test]
    fn moving_a_parent_invalidates_its_descendants() {
        let mut before_body = body();
        before_body
            .attach(
                VolumeRef::from_tag(3),
                [1, 1, 1],
                Attachment {
                    parent: PartId(1),
                    offset: [0, 0, 4],
                    yaw: Yaw::Zero,
                },
                None,
            )
            .unwrap();
        let mut after_body = before_body.clone();
        after_body.parts[1].attachment.as_mut().unwrap().offset[0] += 1;
        let before = BodyLensProjection::project(&before_body, placement()).unwrap();
        let after = BodyLensProjection::project(&after_body, placement()).unwrap();
        assert_eq!(after.changed_parts(&before), vec![PartId(1), PartId(2)]);
    }

    #[test]
    fn severed_parts_do_not_project() {
        let mut body = body();
        body.sever(PartId(1));
        let projected = BodyLensProjection::project(&body, placement()).unwrap();
        assert_eq!(projected.parts.len(), 1);
        assert_eq!(projected.parts[0].part, body.root);
    }

    #[test]
    fn a_global_tint_change_invalidates_every_capsule() {
        let body = body();
        let before = BodyLensProjection::project(&body, placement()).unwrap();
        let mut recoloured = placement();
        recoloured.tint = [0.8, 0.2, 0.3];
        let after = BodyLensProjection::project(&body, recoloured).unwrap();
        assert_eq!(after.changed_parts(&before), vec![PartId(0), PartId(1)]);
    }

    #[test]
    fn different_cross_sections_project_to_different_radii() {
        let radius = |half: [i32; 3]| {
            let body = BodyDocument::new(VolumeRef::from_tag(1), half);
            BodyLensProjection::project(&body, placement())
                .unwrap()
                .pose
                .capsules[0]
                .ra
        };
        let speck = radius([0, 0, 0]);
        let plate = radius([2, 1, 0]);
        let eye = radius([1, 1, 1]);
        let leg = radius([2, 1, 1]);
        let trunk = radius([2, 2, 1]);
        let block = radius([2, 2, 2]);
        assert!(speck < eye, "a one-voxel speck no longer draws as an eye");
        assert!(plate < leg, "a flat plate is thinner than a square limb");
        assert!(leg < trunk, "a trunk is fatter than a leg");
        assert!(trunk < block, "and the primitive block is fattest");
        assert_eq!(
            [speck, plate, eye, leg, trunk, block],
            [0.25, 0.25, 0.5, 0.5, 0.75, 1.0]
        );
    }

    #[test]
    fn a_body_past_the_capsule_budget_is_truncated_rather_than_refused() {
        let mut body = BodyDocument::new(VolumeRef::from_tag(1), [2, 2, 2]);
        for index in 0..MAX_CAPSULES as i32 + 40 {
            let half = if index % 2 == 0 { [2, 2, 2] } else { [1, 1, 0] };
            body.attach(
                VolumeRef::from_tag(2),
                half,
                Attachment {
                    parent: body.root,
                    offset: [index + 4, 0, 0],
                    yaw: Yaw::Zero,
                },
                None,
            )
            .unwrap();
        }
        assert!(matches!(
            BodyLensProjection::project(&body, placement()),
            Err(BodyProjectionError::TooManyCapsules { .. })
        ));
        let (projected, dropped) =
            BodyLensProjection::project_truncated(&body, placement()).unwrap();
        assert_eq!(projected.pose.capsules.len(), MAX_CAPSULES);
        assert_eq!(dropped, 41);
        assert_eq!(projected.parts.len(), MAX_CAPSULES);
        for (slot, part) in projected.parts.iter().enumerate() {
            assert_eq!(part.capsule as usize, slot);
        }
        let widest = projected
            .pose
            .capsules
            .iter()
            .filter(|capsule| capsule.ra > 0.9)
            .count();
        assert_eq!(widest, 149);
    }
}
