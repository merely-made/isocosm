use std::{collections::BTreeMap, error::Error, fmt};

use conatus::{
    BodyDesc, BodyError, BodyId, BodyKind, BodyWorld, ColliderDesc, ColliderShape, JointId,
    ShapeId, SpatialFilter, Transform, VoxelEdit,
};
use isometer_core::VolumeRef;
use isometer_core::ground::BRICK;
use isometer_core::hunk::HunkId;

use crate::voxel_profile::{GroundChunkChange, GroundVoxelProfile, GroundVoxelUpdate};

pub use hunks::{GRAVITY, mass, time_scale};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TactileCapsule {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub ra: f32,
    pub rb: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TactilePick {
    Ground { cell: [i32; 3] },
    Critter { key: u64 },
    Hunk { id: HunkId },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TactileHit {
    pub pick: TactilePick,
    pub distance: f32,
    pub point: [f32; 3],
    pub normal: [f32; 3],
}

#[derive(Debug)]
pub enum TactileError {
    StaleSource {
        expected: u64,
        actual: u64,
    },
    EmptyGround,
    Hunk {
        id: HunkId,
        why: &'static str,
    },
    Body(BodyError),
}

impl fmt::Display for TactileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleSource { expected, actual } => write!(
                formatter,
                "tactile world is at source revision {actual}, not {expected}"
            ),
            Self::EmptyGround => write!(formatter, "the ground profile has no occupied cell"),
            Self::Hunk { id, why } => write!(formatter, "hunk {}: {why}", id.0),
            Self::Body(source) => write!(formatter, "tactile body world refused: {source}"),
        }
    }
}

impl Error for TactileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Body(source) => Some(source),
            _ => None,
        }
    }
}

impl From<BodyError> for TactileError {
    fn from(source: BodyError) -> Self {
        Self::Body(source)
    }
}

pub struct TactileWorld {
    world: BodyWorld,
    terrain_body: BodyId,
    terrain_collider: conatus::ColliderId,
    critters: BTreeMap<u64, BodyId>,
    source_revision: u64,
    frame: [i64; 3],
    hunks: BTreeMap<HunkId, hunks::Body>,
    shapes: BTreeMap<VolumeRef, (ShapeId, u32)>,
    joints: Vec<JointId>,
}

impl TactileWorld {
    pub fn from_profile(profile: &GroundVoxelProfile) -> Result<Self, TactileError> {
        let mut occupied = Vec::new();
        for (key, chunk) in profile.chunks() {
            for cell in chunk.occupied_cells(|material| profile.occupies(*material)) {
                occupied.push(world_cell(key, cell));
            }
        }
        if occupied.is_empty() {
            return Err(TactileError::EmptyGround);
        }
        let mut world = BodyWorld::try_new([0.0, 0.0, 0.0])?;
        let terrain_body = world.spawn(BodyDesc::new(BodyKind::Fixed).with_collider(
            ColliderDesc::new(ColliderShape::VoxelGrid {
                cell_size: [1.0, 1.0, 1.0],
                occupied,
            }),
        ))?;
        let terrain_collider = world
            .collider_ids(terrain_body)?
            .into_iter()
            .next()
            .expect("the terrain body was spawned with one collider");
        world.refresh_queries();
        let tactile = Self {
            world,
            terrain_body,
            terrain_collider,
            critters: BTreeMap::new(),
            source_revision: profile.source_revision(),
            frame: [0; 3],
            hunks: BTreeMap::new(),
            shapes: BTreeMap::new(),
            joints: Vec::new(),
        };
        Ok(tactile)
    }

    pub const fn source_revision(&self) -> u64 {
        self.source_revision
    }

    pub fn sync(&mut self, update: &GroundVoxelUpdate) -> Result<usize, TactileError> {
        if update.previous_source_revision != self.source_revision {
            return Err(TactileError::StaleSource {
                expected: update.previous_source_revision,
                actual: self.source_revision,
            });
        }
        let mut edits = Vec::new();
        for change in &update.chunks {
            let (key, occupancy_edits) = match change {
                GroundChunkChange::Inserted {
                    key,
                    occupancy_edits,
                    ..
                }
                | GroundChunkChange::Patched {
                    key,
                    occupancy_edits,
                    ..
                }
                | GroundChunkChange::Removed {
                    key,
                    occupancy_edits,
                    ..
                } => (*key, occupancy_edits),
            };
            edits.extend(occupancy_edits.iter().map(|edit| VoxelEdit {
                cell: world_cell(key, edit.cell),
                filled: edit.filled,
            }));
        }
        let changed = if edits.is_empty() {
            0
        } else {
            self.world
                .edit_voxels(self.terrain_collider, edits)?
                .changed
        };
        if changed > 0 {
            self.world.refresh_queries();
        }
        self.source_revision = update.source_revision;
        Ok(changed)
    }

    pub fn set_critter(
        &mut self,
        key: u64,
        capsules: &[TactileCapsule],
    ) -> Result<(), TactileError> {
        self.clear_critter(key)?;
        if capsules.is_empty() {
            return Ok(());
        }
        let colliders = capsules
            .iter()
            .map(|capsule| {
                let mut desc = ColliderDesc::new(ColliderShape::CapsuleY {
                    half_height: half_height(capsule),
                    radius: (capsule.ra + capsule.rb) * 0.5,
                });
                desc.local_transform = capsule_transform(capsule);
                desc
            })
            .collect();
        let mut desc = BodyDesc::new(BodyKind::Fixed);
        desc.colliders = colliders;
        let body = self.world.spawn(desc)?;
        self.critters.insert(key, body);
        self.world.refresh_queries();
        Ok(())
    }

    pub fn clear_critter(&mut self, key: u64) -> Result<(), TactileError> {
        if let Some(body) = self.critters.remove(&key) {
            self.world.despawn(body)?;
            self.world.refresh_queries();
        }
        Ok(())
    }

    pub fn pick(
        &self,
        origin: [f32; 3],
        direction: [f32; 3],
        far: f32,
    ) -> Result<Option<TactileHit>, TactileError> {
        let Some(hit) =
            self.world
                .raycast(origin, direction, far, true, SpatialFilter::default())?
        else {
            return Ok(None);
        };
        let body = hit.collider.body();
        let pick = if body == self.terrain_body {
            TactilePick::Ground {
                cell: face_cell(hit.point, hit.normal),
            }
        } else if let Some((key, _)) = self.critters.iter().find(|(_, critter)| **critter == body) {
            TactilePick::Critter { key: *key }
        } else {
            let id = self
                .hunks
                .iter()
                .find(|(_, hunk)| hunk.body == body)
                .map(|(id, _)| *id)
                .expect("a tactile hit names the terrain, a set critter or a set hunk");
            TactilePick::Hunk { id }
        };
        Ok(Some(TactileHit {
            pick,
            distance: hit.distance,
            point: hit.point,
            normal: hit.normal,
        }))
    }
}

fn world_cell(key: [i16; 3], cell: [i32; 3]) -> [i32; 3] {
    [
        i32::from(key[0]) * BRICK + cell[0],
        i32::from(key[1]) * BRICK + cell[1],
        i32::from(key[2]) * BRICK + cell[2],
    ]
}

fn face_cell(point: [f32; 3], normal: [f32; 3]) -> [i32; 3] {
    let mut cell = [0; 3];
    for axis in 0..3 {
        cell[axis] = (point[axis] - normal[axis] * 0.5).floor() as i32;
    }
    cell
}

fn half_height(capsule: &TactileCapsule) -> f32 {
    let axis = [
        capsule.b[0] - capsule.a[0],
        capsule.b[1] - capsule.a[1],
        capsule.b[2] - capsule.a[2],
    ];
    (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt() * 0.5
}

fn capsule_transform(capsule: &TactileCapsule) -> Transform {
    let midpoint = [
        (capsule.a[0] + capsule.b[0]) * 0.5,
        (capsule.a[1] + capsule.b[1]) * 0.5,
        (capsule.a[2] + capsule.b[2]) * 0.5,
    ];
    let axis = [
        capsule.b[0] - capsule.a[0],
        capsule.b[1] - capsule.a[1],
        capsule.b[2] - capsule.a[2],
    ];
    let length = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let rotation = if length <= f32::EPSILON {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        let direction = [axis[0] / length, axis[1] / length, axis[2] / length];
        rotation_from_y(direction)
    };
    Transform {
        translation: midpoint,
        rotation,
    }
}

fn rotation_from_y(direction: [f32; 3]) -> [f32; 4] {
    let dot = direction[1];
    if dot >= 1.0 - 1e-6 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    if dot <= -1.0 + 1e-6 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let axis = [direction[2], 0.0, -direction[0]];
    let axis_length = (axis[0] * axis[0] + axis[2] * axis[2]).sqrt();
    let half = dot.acos() * 0.5;
    let sin = half.sin() / axis_length;
    [axis[0] * sin, 0.0, axis[2] * sin, half.cos()]
}

#[cfg(test)]
mod hunk_tests;
mod hunks;
pub mod shown;
#[cfg(test)]
mod tests;
