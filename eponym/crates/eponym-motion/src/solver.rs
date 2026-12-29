use std::cell::RefCell;
use std::collections::BTreeMap;

use conatus::{
    BodyDesc, BodyId, BodyWorld, CharacterConfig, ColliderDesc, ColliderId, ColliderShape,
    Transform,
};
use eponym_play::{
    MOTION_SCALE, MotionError, MotionInput, MotionOutcome, MotionPose, MotionRules, MotionSolver,
};
use isometer_core::ground::Ground;
use isometer_core::legs::{Rotation, UNIT as LEG_UNIT, chains};
use isometer_core::{BodyDocument, PartId, Yaw};

const S: i64 = MOTION_SCALE;
const DT: f32 = 1.0 / 60.0;
const NEIGHBOR_XZ: i32 = 5;
const NEIGHBOR_Y_LO: i32 = -4;
const NEIGHBOR_Y_HI: i32 = 8;
const REBUILD_MARGIN_XZ: i32 = 2;
const REBUILD_MARGIN_Y: i32 = 2;

pub const SOLVER: MotionSolver = MotionSolver::new(advance);

struct CachedNeighborhood {
    ground_revision: u64,
    anchor: [i32; 3],
    half_width: i64,
    height: i64,
    spatial: BodyWorld,
    character: BodyId,
}

#[derive(Default)]
pub struct NeighborhoodSolver {
    cached: Option<CachedNeighborhood>,
}

thread_local! {
    static THREAD_SOLVER: RefCell<NeighborhoodSolver> = RefCell::new(NeighborhoodSolver::default());
}

/// # Errors
///
/// Returns `MotionError` if the rules, input, or pose fail validation or collide with solid ground.
pub fn advance(
    ground: &Ground,
    pose: MotionPose,
    input: MotionInput,
    rules: MotionRules,
) -> Result<MotionOutcome, MotionError> {
    THREAD_SOLVER.with(|solver| solver.borrow_mut().advance(ground, pose, input, rules))
}

impl NeighborhoodSolver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cached_anchor(&self) -> Option<[i32; 3]> {
        self.cached.as_ref().map(|c| c.anchor)
    }

    fn ensure_neighborhood(
        &mut self,
        ground: &Ground,
        cell: [i32; 3],
        rules: MotionRules,
    ) -> Result<(), MotionError> {
        let rev = ground.revision();
        let valid = self.cached.as_ref().is_some_and(|c| {
            c.ground_revision == rev
                && c.half_width == rules.half_width
                && c.height == rules.height
                && (cell[0] - c.anchor[0]).abs() <= REBUILD_MARGIN_XZ
                && (cell[2] - c.anchor[2]).abs() <= REBUILD_MARGIN_XZ
                && (cell[1] - c.anchor[1]).abs() <= REBUILD_MARGIN_Y
        });
        if valid {
            return Ok(());
        }
        let width = rules.half_width as f32 / S as f32;
        let height = rules.height as f32 / S as f32;
        let mut spatial = BodyWorld::new([0.; 3]);
        for x in -NEIGHBOR_XZ..=NEIGHBOR_XZ {
            for y in NEIGHBOR_Y_LO..=NEIGHBOR_Y_HI {
                for z in -NEIGHBOR_XZ..=NEIGHBOR_XZ {
                    let at = [
                        cell[0].checked_add(x).ok_or(MotionError::Overflow)?,
                        cell[1].checked_add(y).ok_or(MotionError::Overflow)?,
                        cell[2].checked_add(z).ok_or(MotionError::Overflow)?,
                    ];
                    if ground.solid(at) {
                        spatial
                            .spawn(box_body(
                                [x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5],
                                [0.5; 3],
                                false,
                            ))
                            .map_err(|_| MotionError::Physics)?;
                    }
                }
            }
        }
        let character = spatial
            .spawn(box_body([0.0, height / 2.0, 0.0], [width, height / 2.0, width], true))
            .map_err(|_| MotionError::Physics)?;
        self.cached = Some(CachedNeighborhood {
            ground_revision: rev,
            anchor: cell,
            half_width: rules.half_width,
            height: rules.height,
            spatial,
            character,
        });
        Ok(())
    }

    /// # Errors
    ///
    /// Returns `MotionError` if the rules, input, or pose fail validation or collide with solid ground.
    pub fn advance(
        &mut self,
        ground: &Ground,
        pose: MotionPose,
        input: MotionInput,
        rules: MotionRules,
    ) -> Result<MotionOutcome, MotionError> {
        match rules.revision {
            1 => rules.validate()?,
            eponym_play::MOVEMENT_PROFILE_REVISION => rules.validate_projection()?,
            _ => return Err(MotionError::InvalidRules),
        }
        if input.move_x == i16::MIN || input.move_z == i16::MIN {
            return Err(MotionError::InvalidInput);
        }
        let cell = pose.cell()?;
        validate_clear(ground, pose.position, rules)?;
        pose.validate()?;

        let height = rules.height as f32 / S as f32;
        self.ensure_neighborhood(ground, cell, rules)?;

        let cache = self.cached.as_mut().ok_or(MotionError::Physics)?;
        let base = cache.anchor.map(|v| i64::from(v) * S);
        let local =
            std::array::from_fn::<_, 3, _>(|i| (pose.position[i] - base[i]) as f32 / S as f32);
        cache
            .spatial
            .set_transform(
                cache.character,
                Transform::from_translation([local[0], local[1] + height / 2.0, local[2]]),
                false,
            )
            .map_err(|_| MotionError::Physics)?;
        cache.spatial.refresh_queries();

        let mut direction = [input.move_x as f32 / 32767., input.move_z as f32 / 32767.];
        let length = (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
        if length > 1. {
            direction = direction.map(|v| v / length);
        }
        let vy = (pose.velocity[1] - rules.gravity / 60).max(-rules.terminal_speed);
        let velocity = [
            quantize(direction[0] * rules.speed as f32 / S as f32)?,
            vy,
            quantize(direction[1] * rules.speed as f32 / S as f32)?,
        ];
        let requested = velocity.map(|v| v as f32 / S as f32 * DT);
        let movement = cache
            .spatial
            .move_character(
                ColliderId::new(cache.character, 0),
                requested,
                DT,
                CharacterConfig {
                    offset: 0.002,
                    snap_to_ground: Some(0.02),
                    ..CharacterConfig::default()
                },
            )
            .map_err(|_| MotionError::Physics)?;

        let mut position = pose.position;
        for i in 0..3 {
            position[i] = base[i]
                .checked_add(quantize(local[i] + movement.applied[i])?)
                .ok_or(MotionError::Overflow)?;
        }
        validate_clear(ground, position, rules)?;
        let origin = pose
            .fall_origin_y
            .unwrap_or(pose.position[1])
            .max(pose.position[1]);
        let landed_distance = if movement.grounded && !pose.grounded {
            Some(
                i32::try_from(origin.saturating_sub(position[1]).max(0) / S)
                    .map_err(|_| MotionError::Overflow)?,
            )
        } else {
            None
        };
        let mut next = MotionPose {
            position,
            velocity,
            grounded: movement.grounded,
            step: pose.step.checked_add(1).ok_or(MotionError::Overflow)?,
            fall_origin_y: if movement.grounded {
                None
            } else {
                Some(origin.max(position[1]))
            },
        };
        if next.grounded {
            next.velocity[1] = 0;
        }
        for axis in [0, 2] {
            next.velocity[axis] = (next.position[axis] - pose.position[axis]) * 60;
        }
        next.validate()?;
        Ok(MotionOutcome {
            pose: next,
            landed_distance,
        })
    }
}

pub fn solve_pose_feet(
    ground: &Ground,
    doc: &BodyDocument,
    pose: &MotionPose,
    yaw: Yaw,
) -> BTreeMap<PartId, [i64; 3]> {
    let mut feet = BTreeMap::new();
    let legs = chains(doc);
    if legs.is_empty() {
        return feet;
    }
    let min_y = doc.aabb().min[1];
    let root_leg_units = [
        pose.position[0] * LEG_UNIT / S,
        pose.position[1] * LEG_UNIT / S - i64::from(min_y) * LEG_UNIT,
        pose.position[2] * LEG_UNIT / S,
    ];
    let rot = Rotation::at(yaw, 0);
    for leg in &legs {
        let Some(swung_sole) = rot.rotate(leg.sole) else {
            continue;
        };
        let world_x_units = root_leg_units[0] + swung_sole[0];
        let world_z_units = root_leg_units[2] + swung_sole[2];
        let cx = i32::try_from(world_x_units.div_euclid(LEG_UNIT)).unwrap_or(0);
        let cz = i32::try_from(world_z_units.div_euclid(LEG_UNIT)).unwrap_or(0);
        let base_cy = i32::try_from(pose.position[1].div_euclid(S)).unwrap_or(0);

        let mut planted_y_units = pose.position[1] * LEG_UNIT / S;
        for dy in (-3..=2).rev() {
            let cy = base_cy + dy;
            if ground.solid([cx, cy - 1, cz]) && !ground.solid([cx, cy, cz]) {
                planted_y_units = i64::from(cy) * LEG_UNIT;
                break;
            }
        }
        let world_sole = [world_x_units, planted_y_units, world_z_units];
        let rel = [
            world_sole[0] - root_leg_units[0],
            world_sole[1] - root_leg_units[1],
            world_sole[2] - root_leg_units[2],
        ];
        if let Some(body_sole) = rot.inverse(rel) {
            if leg.solve(body_sole).is_some() {
                feet.insert(leg.foot, world_sole);
            } else if leg.solve(leg.sole).is_some() {
                feet.insert(
                    leg.foot,
                    [
                        root_leg_units[0] + swung_sole[0],
                        root_leg_units[1] + swung_sole[1],
                        root_leg_units[2] + swung_sole[2],
                    ],
                );
            }
        }
    }
    feet
}

fn quantize(v: f32) -> Result<i64, MotionError> {
    if !v.is_finite() || v.abs() > 128. {
        return Err(MotionError::Overflow);
    }
    Ok((v * S as f32).round() as i64)
}

fn box_body(center: [f32; 3], half_extents: [f32; 3], moving: bool) -> BodyDesc {
    (if moving {
        BodyDesc::kinematic_position()
    } else {
        BodyDesc::fixed()
    })
    .at(Transform::from_translation(center))
    .with_collider(ColliderDesc::new(ColliderShape::Box { half_extents }))
}

fn validate_clear(ground: &Ground, at: [i64; 3], rules: MotionRules) -> Result<(), MotionError> {
    let lo = [at[0] - rules.half_width, at[1], at[2] - rules.half_width];
    let hi = [
        at[0] + rules.half_width,
        at[1] + rules.height,
        at[2] + rules.half_width,
    ];
    for x in lo[0].div_euclid(S)..=(hi[0] - 1).div_euclid(S) {
        for y in lo[1].div_euclid(S)..=(hi[1] - 1).div_euclid(S) {
            for z in lo[2].div_euclid(S)..=(hi[2] - 1).div_euclid(S) {
                let cell = [
                    i32::try_from(x).map_err(|_| MotionError::Overflow)?,
                    i32::try_from(y).map_err(|_| MotionError::Overflow)?,
                    i32::try_from(z).map_err(|_| MotionError::Overflow)?,
                ];
                if ground.solid(cell) {
                    return Err(MotionError::Collision);
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use isometer_core::ground::Terrain;
    use isometer_core::{Attachment, VolumeRef};

    struct FlatOrStep {
        stepped: bool,
    }
    impl Terrain for FlatOrStep {
        fn sea_level(&self, _extent: i32) -> i32 {
            4
        }
        fn surface(&self, _extent: i32, x: i32, _z: i32) -> i32 {
            if self.stepped && x > 8 { 9 } else { 8 }
        }
    }

    #[test]
    fn neighborhood_solver_reuses_cached_terrain_across_local_60hz_steps() {
        let ground = Ground::grow(&FlatOrStep { stepped: false }, 16);
        let rules = MotionRules::default();
        let mut pose = MotionPose {
            position: [8 * S + S / 2, 9 * S, 8 * S + S / 2],
            velocity: [0; 3],
            grounded: true,
            step: 0,
            fall_origin_y: None,
        };
        let mut solver = NeighborhoodSolver::new();
        let first = solver
            .advance(
                &ground,
                pose,
                MotionInput {
                    move_x: 16_000,
                    move_z: 0,
                },
                rules,
            )
            .unwrap();
        let anchor = solver.cached_anchor().unwrap();
        pose = first.pose;
        for _ in 0..10 {
            pose = solver
                .advance(
                    &ground,
                    pose,
                    MotionInput {
                        move_x: 16_000,
                        move_z: 0,
                    },
                    rules,
                )
                .unwrap()
                .pose;
        }
        assert_eq!(
            solver.cached_anchor(),
            Some(anchor),
            "cached terrain neighborhood stayed resident across sub-cell 60 Hz steps"
        );
        assert!(pose.position[0] > 8 * S + S / 2, "character moved forward");
    }

    #[test]
    fn solve_pose_feet_emits_ik_solved_planted_feet_on_uneven_ground() {
        let ground = Ground::grow(&FlatOrStep { stepped: true }, 16);
        let mut doc = BodyDocument::new(VolumeRef::from_tag(1), [3, 2, 4]);
        let mut tag = 2u8;
        for side in [-1i32, 1] {
            let u = doc
                .attach(
                    VolumeRef::from_tag(tag),
                    [3, 1, 1],
                    Attachment {
                        parent: doc.root,
                        offset: [side * 6, 0, 0],
                        yaw: Yaw::Zero,
                    },
                    None,
                )
                .unwrap();
            tag += 1;
            let l = doc
                .attach(
                    VolumeRef::from_tag(tag),
                    [1, 4, 1],
                    Attachment {
                        parent: u,
                        offset: [side * 2, -3, 0],
                        yaw: Yaw::Zero,
                    },
                    None,
                )
                .unwrap();
            tag += 1;
            doc.attach(
                VolumeRef::from_tag(tag),
                [1, 1, 3],
                Attachment {
                    parent: l,
                    offset: [0, -5, 1],
                    yaw: Yaw::Zero,
                },
                None,
            )
            .unwrap();
            tag += 1;
        }
        let pose = MotionPose {
            position: [8 * S, 10 * S, 8 * S],
            velocity: [0; 3],
            grounded: true,
            step: 0,
            fall_origin_y: None,
        };
        let feet = solve_pose_feet(&ground, &doc, &pose, Yaw::Zero);
        assert_eq!(feet.len(), 2);
        let ys: Vec<i64> = feet.values().map(|p| p[1]).collect();
        assert_ne!(
            ys[0], ys[1],
            "left and right feet settle onto distinct stepped ground elevations: {ys:?}"
        );
    }
}
