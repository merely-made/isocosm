use std::collections::BTreeMap;

use glam::{Mat3, Mat4, Vec3, Vec4};
use isometer_core::{BodyDocument, PartId, Yaw};
use isometer_mesh::BodyMesh;

use super::{MAX_JOINTS, SkinError};

pub(crate) fn turn(yaw: Yaw) -> Mat3 {
    let column = |axis: [i32; 3]| Vec3::from_array(yaw.rotate(axis).map(|v| v as f32));
    Mat3::from_cols(column([1, 0, 0]), column([0, 1, 0]), column([0, 0, 1]))
}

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

#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    pub part: PartId,
    pub parent: Option<usize>,
    pub bind: Mat4,
    pub rest: Mat4,
    pub pivot: [i32; 3],
    pub yaw: Yaw,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Skeleton {
    pub joints: Vec<Joint>,
}

impl Skeleton {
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

    pub fn inverse_binds(&self) -> Vec<Mat4> {
        self.joints.iter().map(|j| rigid_inverse(j.bind)).collect()
    }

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
