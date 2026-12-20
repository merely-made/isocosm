use serde::{Deserialize, Serialize};

use crate::plan::BodyPlan;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PartId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct VolumeRef(pub [u8; 32]);

impl VolumeRef {
    pub fn from_tag(tag: u8) -> Self {
        let mut bytes = [0u8; 32];
        bytes[0] = tag;
        Self(bytes)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Yaw {
    #[default]
    Zero,
    Quarter,
    Half,
    ThreeQuarter,
}

impl Yaw {
    pub fn rotate(self, v: [i32; 3]) -> [i32; 3] {
        let [x, y, z] = v;
        match self {
            Yaw::Zero => [x, y, z],
            Yaw::Quarter => [z, y, -x],
            Yaw::Half => [-x, y, -z],
            Yaw::ThreeQuarter => [-z, y, x],
        }
    }

    pub fn compose(self, inner: Yaw) -> Yaw {
        let steps = (self.steps() + inner.steps()) % 4;
        match steps {
            0 => Yaw::Zero,
            1 => Yaw::Quarter,
            2 => Yaw::Half,
            _ => Yaw::ThreeQuarter,
        }
    }

    fn steps(self) -> u8 {
        match self {
            Yaw::Zero => 0,
            Yaw::Quarter => 1,
            Yaw::Half => 2,
            Yaw::ThreeQuarter => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Attachment {
    pub parent: PartId,
    pub offset: [i32; 3],
    pub yaw: Yaw,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Part {
    pub id: PartId,
    pub volume: VolumeRef,
    pub half_extent: [i32; 3],
    pub pivot: [i32; 3],
    pub attachment: Option<Attachment>,
    #[serde(default)]
    pub origin: Option<u64>,
    #[serde(default)]
    pub severed: bool,
    #[serde(default)]
    pub situs: Option<[u8; 3]>,
    #[serde(default)]
    pub shape: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aabb {
    pub min: [i32; 3],
    pub max: [i32; 3],
}

impl Aabb {
    fn around(centre: [i32; 3], half: [i32; 3]) -> Self {
        Self {
            min: [
                centre[0] - half[0],
                centre[1] - half[1],
                centre[2] - half[2],
            ],
            max: [
                centre[0] + half[0],
                centre[1] + half[1],
                centre[2] + half[2],
            ],
        }
    }

    fn union(self, other: Aabb) -> Self {
        Self {
            min: [
                self.min[0].min(other.min[0]),
                self.min[1].min(other.min[1]),
                self.min[2].min(other.min[2]),
            ],
            max: [
                self.max[0].max(other.max[0]),
                self.max[1].max(other.max[1]),
                self.max[2].max(other.max[2]),
            ],
        }
    }

    pub fn extent(&self) -> [i32; 3] {
        [
            self.max[0] - self.min[0],
            self.max[1] - self.min[1],
            self.max[2] - self.min[2],
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BodyDocument {
    pub root: PartId,
    pub plan: BodyPlan,
    pub parts: Vec<Part>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachError {
    UnknownParent(PartId),
    CycleDetected,
}

impl BodyDocument {
    pub fn new(volume: VolumeRef, half_extent: [i32; 3]) -> Self {
        let root = PartId(0);
        Self {
            root,
            plan: BodyPlan::default(),
            parts: vec![Part {
                id: root,
                volume,
                half_extent,
                pivot: half_extent,
                attachment: None,
                origin: None,
                severed: false,
                situs: None,
                shape: String::new(),
            }],
        }
    }

    pub fn part(&self, id: PartId) -> Option<&Part> {
        self.parts.get(id.0 as usize)
    }

    pub fn len(&self) -> usize {
        self.parts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    pub fn attach(
        &mut self,
        volume: VolumeRef,
        half_extent: [i32; 3],
        attachment: Attachment,
        origin: Option<u64>,
    ) -> Result<PartId, AttachError> {
        if self.part(attachment.parent).is_none() {
            return Err(AttachError::UnknownParent(attachment.parent));
        }
        let id = PartId(self.parts.len() as u32);
        self.parts.push(Part {
            id,
            volume,
            half_extent,
            pivot: half_extent,
            attachment: Some(attachment),
            origin,
            severed: false,
            situs: None,
            shape: String::new(),
        });
        Ok(id)
    }

    pub fn world_pivot(&self, id: PartId) -> Option<[i32; 3]> {
        let mut offset = [0i32; 3];
        let mut cursor = id;
        for _ in 0..=self.parts.len() {
            let part = self.part(cursor)?;
            match part.attachment {
                None => {
                    return Some(offset);
                },
                Some(a) => {
                    let rotated = a.yaw.rotate(offset);
                    offset = [
                        rotated[0] + a.offset[0],
                        rotated[1] + a.offset[1],
                        rotated[2] + a.offset[2],
                    ];
                    cursor = a.parent;
                },
            }
        }
        None
    }

    pub fn world_offset(&self, id: PartId) -> Option<[i32; 3]> {
        let pivot_at = self.world_pivot(id)?;
        let yaw = self.world_yaw(id)?;
        let part = self.part(id)?;
        let swung = yaw.rotate(part.pivot);
        Some([
            pivot_at[0] - swung[0],
            pivot_at[1] - swung[1],
            pivot_at[2] - swung[2],
        ])
    }

    pub fn place(&self, id: PartId, local: [i32; 3]) -> Option<[i32; 3]> {
        let pivot_at = self.world_pivot(id)?;
        let yaw = self.world_yaw(id)?;
        let part = self.part(id)?;
        let relative = [
            local[0] - part.pivot[0],
            local[1] - part.pivot[1],
            local[2] - part.pivot[2],
        ];
        let swung = yaw.rotate(relative);
        Some([
            pivot_at[0] + swung[0],
            pivot_at[1] + swung[1],
            pivot_at[2] + swung[2],
        ])
    }

    pub fn world_yaw(&self, id: PartId) -> Option<Yaw> {
        let mut yaw = Yaw::Zero;
        let mut cursor = id;
        for _ in 0..=self.parts.len() {
            let part = self.part(cursor)?;
            match part.attachment {
                None => return Some(yaw),
                Some(a) => {
                    yaw = a.yaw.compose(yaw);
                    cursor = a.parent;
                },
            }
        }
        None
    }

    pub fn centre_of_mass(&self, mass: impl Fn(PartId) -> u64) -> [i32; 3] {
        let total: i128 = self.living().map(|p| mass(p.id) as i128).sum();
        if total == 0 {
            return [0; 3];
        }
        let mut acc = [0i128; 3];
        for part in self.living() {
            let Some(centre) = self.world_pivot(part.id) else {
                continue;
            };
            for axis in 0..3 {
                acc[axis] += centre[axis] as i128 * mass(part.id) as i128;
            }
        }
        [0, 1, 2].map(|axis| (acc[axis] / total) as i32)
    }

    pub fn aabb(&self) -> Aabb {
        let mut result: Option<Aabb> = None;
        for part in self.living() {
            let Some(centre) = self.world_pivot(part.id) else {
                continue;
            };
            let box_ = Aabb::around(centre, part.half_extent);
            result = Some(match result {
                None => box_,
                Some(acc) => acc.union(box_),
            });
        }
        result.unwrap_or(Aabb {
            min: [0; 3],
            max: [0; 3],
        })
    }

    pub fn tagged(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(|p| p.origin.is_some())
    }
}

#[cfg(test)]
mod tests;
