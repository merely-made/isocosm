// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Joints read out of the part tree: one per placement, each parented to its
//! nearest placed ancestor.

use std::collections::BTreeMap;

use glam::{Mat3, Mat4, Vec3, Vec4};
use isometer_core::{BodyDocument, PartId, Yaw};
use isometer_mesh::BodyMesh;

use super::{MAX_JOINTS, SkinError};

/// A quarter turn as a matrix whose columns are [`Yaw::rotate`] of the axes,
/// so it is exact where `Mat4::from_rotation_y` is not.
pub(crate) fn turn(yaw: Yaw) -> Mat3 {
    let column = |axis: [i32; 3]| Vec3::from_array(yaw.rotate(axis).map(|v| v as f32));
    Mat3::from_cols(column([1, 0, 0]), column([0, 1, 0]), column([0, 0, 1]))
}

/// The inverse of a rotation and translation, exact where `m` is.
pub(crate) fn rigid_inverse(m: Mat4) -> Mat4 {
    let r = Mat3::from_mat4(m).transpose();
    let t = -(r * m.w_axis.truncate());
    Mat4::from_cols(
        r.x_axis.extend(0.0),
        r.y_axis.extend(0.0),
        r.z_axis.extend(0.0),
        t.extend(1.0),
    )
}

fn frame(at: [i32; 3], yaw: Yaw) -> Mat4 {
    let r = turn(yaw);
    Mat4::from_cols(
        r.x_axis.extend(0.0),
        r.y_axis.extend(0.0),
        r.z_axis.extend(0.0),
        Vec4::new(at[0] as f32, at[1] as f32, at[2] as f32, 1.0),
    )
}

/// One placed part as a joint.
#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    pub part: PartId,
    /// The nearest placed ancestor's joint index; `None` for a root.
    pub parent: Option<usize>,
    /// Body space from this joint's frame at rest: the part's pivot, turned
    /// by its yaw. Exact.
    pub bind: Mat4,
    /// The parent's frame from this joint's at rest, or `bind` for a root.
    /// Exact.
    pub rest: Mat4,
    /// Where the part's pivot sits in its own voxel space.
    pub pivot: [i32; 3],
    /// The part's yaw in body space.
    pub yaw: Yaw,
}

/// A body's joints, in its mesh's placement order; parents come first.
#[derive(Clone, Debug, PartialEq)]
pub struct Skeleton {
    pub joints: Vec<Joint>,
}

impl Skeleton {
    /// One joint per placement of `mesh`, parented by `doc`'s attachments.
    pub fn of(doc: &BodyDocument, mesh: &BodyMesh) -> Result<Self, SkinError> {
        let placements = &mesh.placements;
        if placements.len() > MAX_JOINTS {
            return Err(SkinError::TooManyJoints {
                joints: placements.len(),
            });
        }
        let mut index = BTreeMap::new();
        for (i, placement) in placements.iter().enumerate() {
            if doc.part(placement.part).is_none() || index.insert(placement.part, i).is_some() {
                return Err(SkinError::Unplaced {
                    part: placement.part,
                });
            }
        }
        let mut joints: Vec<Joint> = Vec::with_capacity(placements.len());
        for (i, placement) in placements.iter().enumerate() {
            let parent = ancestor(doc, placement.part, &index)?;
            if parent.is_some_and(|p| p >= i) {
                return Err(SkinError::Order {
                    part: placement.part,
                });
            }
            let bind = frame(placement.pivot_at, placement.yaw);
            let rest = match parent {
                Some(p) => rigid_inverse(joints[p].bind) * bind,
                None => bind,
            };
            joints.push(Joint {
                part: placement.part,
                parent,
                bind,
                rest,
                pivot: placement.pivot,
                yaw: placement.yaw,
            });
        }
        Ok(Self { joints })
    }

    pub fn len(&self) -> usize {
        self.joints.len()
    }

    pub fn is_empty(&self) -> bool {
        self.joints.is_empty()
    }

    /// Each joint's frame from body space at rest: glTF's inverse binds.
    pub fn inverse_binds(&self) -> Vec<Mat4> {
        self.joints.iter().map(|j| rigid_inverse(j.bind)).collect()
    }

    /// Each joint's children, by index.
    pub fn children(&self) -> Vec<Vec<usize>> {
        let mut children = vec![Vec::new(); self.joints.len()];
        for (i, joint) in self.joints.iter().enumerate() {
            if let Some(p) = joint.parent {
                children[p].push(i);
            }
        }
        children
    }
}

/// The nearest placed ancestor of `part`, walking its attachments; bounded
/// by the document's length so a malformed cycle is refused.
fn ancestor(
    doc: &BodyDocument,
    part: PartId,
    index: &BTreeMap<PartId, usize>,
) -> Result<Option<usize>, SkinError> {
    let mut cursor = doc.part(part).ok_or(SkinError::Unplaced { part })?;
    for _ in 0..=doc.len() {
        let Some(attachment) = cursor.attachment else {
            return Ok(None);
        };
        if let Some(&i) = index.get(&attachment.parent) {
            return Ok(Some(i));
        }
        cursor = doc
            .part(attachment.parent)
            .ok_or(SkinError::Unplaced { part })?;
    }
    Err(SkinError::Unplaced { part })
}
