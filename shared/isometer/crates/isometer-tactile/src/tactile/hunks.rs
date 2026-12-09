// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Hunks as conatus bodies (destructible volumes brief §9; the hunks plan's
//! H7). Each content is one shared voxel shape, built once and named by
//! every hunk holding it. A hunk's body sits at its pivot with the shape
//! offset by the pivot, its mass and inertia from its books. The record
//! decides each body's kind: a resting hunk is fixed at its grid placement,
//! a moving one dynamic, a held one kinematic on its holder's pose. A
//! step's dynamic bodies hand back quantized: positions at 1/`MOTION_SCALE`
//! of a cell and free quats at Q30, for the sim to snap and admit.
//!
//! Buoyancy is a per-step force from the fluid cells under a hunk; it joins
//! with the fluid rule (H15).

use super::{TactileError, TactileWorld};
use conatus::{
    BodyDesc, BodyId, BodyKind, BodyState, ColliderDesc, ColliderShape, JointDesc,
    JointKind as Kind, MassProperties, ShapeId, Transform, Velocity,
};
use isometer_core::VolumeRef;
use isometer_core::hunk::{
    Anchor, Hunk, HunkContent, HunkId, Joint, JointKind, MOTION_SCALE, ONE, Orientation, Placement,
    Quat, Rest,
};

/// A hunk as this world holds it.
pub(super) struct Body {
    pub(super) body: BodyId,
    content: VolumeRef,
    pivot: [i64; 3],
    revision: u64,
}

/// Gravity in a tactile world: standard gravity, down `−y`, in cells per
/// scaled second squared. Hunks step in scaled time, so a cell falls as a
/// metre does whatever the world's base unit: uniform gravity with rigid
/// contact and Coulomb friction is unchanged by `x → λx, t → √λ t`, and
/// conatus's absolute tolerances (contact skin, sleep thresholds) then
/// hold at every base unit as they hold at a metre a cell. At a millimetre
/// a cell, real gravity stepped at sixty a real second falls through the
/// ground.
pub const GRAVITY: [f32; 3] = [0.0, -9.806_65, 0.0];

/// Real seconds per scaled second for a world whose base cell is
/// `base_unit_micrometres` across: `√(unit / 1 m)`. A host stepping
/// [`GRAVITY`] at `n` steps per scaled second takes `n / time_scale` steps
/// per real second.
pub fn time_scale(base_unit_micrometres: u64) -> f64 {
    (base_unit_micrometres.max(1) as f64 / 1_000_000.0).sqrt()
}

/// Mass properties for a hunk of `content` turning about `pivot`, each
/// voxel a unit cube weighted by its material (the sim's density), scaled
/// so the whole is `total`: the hunk's books in the ledger's unit. Where no
/// voxel's material is weighted, each voxel counts one.
///
/// # Errors
///
/// The content has no solid voxel, or `total` is not a positive finite
/// mass.
pub fn mass(
    content: &HunkContent,
    pivot: [i64; 3],
    weight: impl Fn(u8) -> u64,
    total: f32,
) -> Result<MassProperties, TactileError> {
    let refuse = |why| TactileError::Hunk {
        id: HunkId(u64::MAX),
        why,
    };
    if !(total.is_finite() && total > 0.0) {
        return Err(refuse("a hunk's mass is positive and finite"));
    }
    let cells: Vec<([f64; 3], f64)> = content
        .solid()
        .map(|(v, m)| (v.map(|c| f64::from(c) + 0.5), weight(m) as f64))
        .collect();
    if cells.is_empty() {
        return Err(refuse("a hunk with no solid voxel"));
    }
    let plain = cells.iter().all(|(_, w)| *w == 0.0);
    let w = |x: f64| if plain { 1.0 } else { x };
    let sum: f64 = cells.iter().map(|(_, x)| w(*x)).sum();
    let mut centre = [0.0; 3];
    for (p, x) in &cells {
        for k in 0..3 {
            centre[k] += w(*x) * p[k] / sum;
        }
    }
    // Each unit cube about its own centre adds 1/6 of its mass to each axis.
    let mut i = [0.0f64; 6];
    for (p, x) in &cells {
        let m = w(*x);
        let d = [0, 1, 2].map(|k| p[k] - centre[k]);
        i[0] += m * (d[1] * d[1] + d[2] * d[2] + 1.0 / 6.0);
        i[1] += m * (d[0] * d[0] + d[2] * d[2] + 1.0 / 6.0);
        i[2] += m * (d[0] * d[0] + d[1] * d[1] + 1.0 / 6.0);
        i[3] -= m * d[0] * d[1];
        i[4] -= m * d[0] * d[2];
        i[5] -= m * d[1] * d[2];
    }
    let scale = f64::from(total) / sum;
    let s = MOTION_SCALE as f64;
    Ok(MassProperties {
        mass: total,
        centre: [0, 1, 2].map(|k| (centre[k] - pivot[k] as f64 / s) as f32),
        inertia: i.map(|v| (v * scale) as f32),
    })
}

impl TactileWorld {
    /// Sets the site cell at this world's origin: the cell its ground
    /// profile's `Ground` holds at `[0, 0, 0]`, which a window's volume
    /// names as the inverse of its `to_ground`. Hunk placements are site
    /// cells; bodies are posed relative to it.
    ///
    /// # Errors
    ///
    /// Hunks are already set against the old frame.
    pub fn set_frame(&mut self, frame: [i64; 3]) -> Result<(), TactileError> {
        if let Some(id) = self.hunks.keys().next() {
            return Err(TactileError::Hunk {
                id: *id,
                why: "the frame moves only before hunks are set",
            });
        }
        self.frame = frame;
        Ok(())
    }

    /// Sets gravity, in cells per scaled second squared ([`GRAVITY`]).
    ///
    /// # Errors
    ///
    /// Conatus refuses a non-finite vector.
    pub fn set_gravity(&mut self, gravity: [f32; 3]) -> Result<(), TactileError> {
        Ok(self.world.set_gravity(gravity)?)
    }

    /// Presents `hunk` as the record holds it, with `content` its address
    /// names and `mass` from its books. A moving hunk already running as a
    /// dynamic body over the same content keeps its pose and velocity and
    /// takes the new revision: the admitted placement is that pose
    /// quantized. Otherwise its body is spawned anew at the placement, a
    /// moving one with the velocity, at its own pivot, of the body `from`
    /// names (its parent, at a split) or of its own earlier body.
    ///
    /// # Errors
    ///
    /// The content is not the hunk's address or has no solid voxel, or
    /// conatus refuses the body.
    pub fn set_hunk(
        &mut self,
        hunk: &Hunk,
        content: &HunkContent,
        mass: MassProperties,
        from: Option<HunkId>,
    ) -> Result<(), TactileError> {
        if content.volume_ref() != hunk.content {
            return Err(TactileError::Hunk {
                id: hunk.id,
                why: "content that is not the hunk's address",
            });
        }
        let kind = match hunk.rest {
            Rest::Resting { .. } => BodyKind::Fixed,
            Rest::Moving => BodyKind::Dynamic,
            Rest::Held { .. } => BodyKind::KinematicPosition,
        };
        let running = self
            .hunks
            .get(&hunk.id)
            .and_then(|b| Some((b.content, self.world.state(b.body)?)));
        if let Some((at, state)) = &running
            && *at == hunk.content
            && kind == BodyKind::Dynamic
            && state.kind == BodyKind::Dynamic
        {
            if let Some(b) = self.hunks.get_mut(&hunk.id) {
                b.revision = hunk.revision;
            }
            return Ok(());
        }
        let parent: Option<BodyState> = match from {
            Some(p) => self.hunks.get(&p).and_then(|b| self.world.state(b.body)),
            None => running.map(|(_, state)| state),
        };
        self.clear_hunk(hunk.id)?;
        let shape = self.shape(hunk.id, content)?;
        let pose = self.transform(&hunk.placement);
        let velocity = match parent {
            Some(p) if kind == BodyKind::Dynamic => at_point(&p, pose.translation),
            _ => Velocity::default(),
        };
        let s = MOTION_SCALE as f64;
        let offset = Transform {
            translation: hunk.pivot.map(|c| (-(c as f64) / s) as f32),
            rotation: Transform::IDENTITY.rotation,
        };
        // Continuous collision for what falls: a cell is small beside a
        // fall's speed at the world's base unit.
        let desc = BodyDesc::new(kind)
            .with_ccd(true)
            .at(pose)
            .with_velocity(velocity)
            .with_mass(mass)
            .with_collider(ColliderDesc::new(ColliderShape::Shared { shape }).at(offset));
        let body = match self.world.spawn(desc) {
            Ok(body) => body,
            Err(e) => {
                self.release_shape(hunk.content)?;
                return Err(e.into());
            },
        };
        self.hunks.insert(
            hunk.id,
            Body {
                body,
                content: hunk.content,
                pivot: hunk.pivot,
                revision: hunk.revision,
            },
        );
        self.world.refresh_queries();
        Ok(())
    }

    /// Removes a hunk's body, if it has one; its joints go with it.
    ///
    /// # Errors
    ///
    /// Conatus refuses the despawn.
    pub fn clear_hunk(&mut self, id: HunkId) -> Result<(), TactileError> {
        if let Some(b) = self.hunks.remove(&id) {
            self.world.despawn(b.body)?;
            self.release_shape(b.content)?;
            self.world.refresh_queries();
        }
        Ok(())
    }

    /// Replaces this world's joints with the site's. A ground anchor joins
    /// the ground's own body; a hinge's axis is the site-frame image of `x`
    /// under its cube rotation, at the poses the bodies hold now.
    ///
    /// # Errors
    ///
    /// A joint names a hunk this world does not hold, or conatus refuses it.
    pub fn set_joints(&mut self, joints: &[Joint]) -> Result<(), TactileError> {
        for id in std::mem::take(&mut self.joints) {
            if self.world.joint(id).is_some() {
                self.world.remove_joint(id)?;
            }
        }
        for joint in joints {
            let (a, mut frame_a) = self.anchor(joint.a)?;
            let (b, mut frame_b) = self.anchor(joint.b)?;
            let kind = match joint.kind {
                JointKind::Fixed => Kind::Fixed,
                JointKind::Ball => Kind::Ball,
                JointKind::Hinge { axis, min, max } => {
                    let q = f32_quat(axis.quat());
                    frame_a.rotation = mul(conj(self.rotation(a)), q);
                    frame_b.rotation = mul(conj(self.rotation(b)), q);
                    let turn = |v: i32| (f64::from(v) / 65_536.0 * std::f64::consts::TAU) as f32;
                    let pi = std::f32::consts::PI;
                    let [lo, hi] = [turn(min).clamp(-pi, pi), turn(max).clamp(-pi, pi)];
                    Kind::Hinge {
                        limits: Some([lo.min(hi), hi]),
                    }
                },
            };
            let id = self
                .world
                .spawn_joint(JointDesc::new(a, b, frame_a, frame_b, kind))?;
            self.joints.push(id);
        }
        Ok(())
    }

    /// Poses a held hunk on its holder for the next step, as a kinematic
    /// target.
    ///
    /// # Errors
    ///
    /// The hunk has no body here, or conatus refuses the pose.
    pub fn hold(&mut self, id: HunkId, placement: &Placement) -> Result<(), TactileError> {
        let body = self.body(id)?;
        let pose = self.transform(placement);
        Ok(self.world.set_next_kinematic_transform(body, pose)?)
    }

    /// A logged push: wakes a resting hunk's fixed body to dynamic and
    /// applies `impulse`, in cell-masses per second.
    ///
    /// # Errors
    ///
    /// The hunk has no body here, or conatus refuses the impulse.
    pub fn push(&mut self, id: HunkId, impulse: [f32; 3]) -> Result<(), TactileError> {
        let body = self.body(id)?;
        if self
            .world
            .state(body)
            .is_some_and(|s| s.kind == BodyKind::Fixed)
        {
            self.world.set_kind(body, BodyKind::Dynamic)?;
        }
        Ok(self.world.apply_impulse(body, impulse)?)
    }

    /// Re-seats a dynamic hunk's body at the placement `hunk` was admitted
    /// at, keeping its velocity, and takes its revision: a peer's local
    /// body carried on from each admitted fact (brief §9, peers).
    ///
    /// # Errors
    ///
    /// The hunk has no body here, or conatus refuses the pose.
    pub fn seat(&mut self, hunk: &Hunk) -> Result<(), TactileError> {
        let pose = self.transform(&hunk.placement);
        let b = self.hunks.get_mut(&hunk.id).ok_or(TactileError::Hunk {
            id: hunk.id,
            why: "no body here",
        })?;
        b.revision = hunk.revision;
        let body = b.body;
        self.world.set_transform(body, pose, true)?;
        self.world.refresh_queries();
        Ok(())
    }

    /// Steps every body `dt` seconds.
    ///
    /// # Errors
    ///
    /// Conatus refuses the step.
    pub fn step(&mut self, dt: f32) -> Result<(), TactileError> {
        self.world.step(dt)?;
        Ok(())
    }

    /// Each dynamic hunk quantized for handback, in id order: its id, the
    /// revision it moved from, its placement, and whether conatus has it
    /// asleep.
    pub fn moved(&self) -> Vec<(HunkId, u64, Placement, bool)> {
        self.hunks
            .iter()
            .filter_map(|(id, b)| {
                let state = self.world.state(b.body)?;
                (state.kind == BodyKind::Dynamic)
                    .then(|| {
                        Some((
                            *id,
                            b.revision,
                            self.placement(&state.transform)?,
                            state.sleeping,
                        ))
                    })
                    .flatten()
            })
            .collect()
    }

    /// The pose of a placement in this world.
    pub(super) fn transform(&self, p: &Placement) -> Transform {
        let s = MOTION_SCALE as f64;
        Transform {
            translation: [0, 1, 2]
                .map(|k| ((p.at[k] - self.frame[k] * MOTION_SCALE) as f64 / s) as f32),
            rotation: f32_quat(p.orientation.quat()),
        }
    }

    /// A pose quantized: the position rounded half away from zero to
    /// 1/`MOTION_SCALE`, the rotation to a Q30 quat in canonical sign.
    fn placement(&self, t: &Transform) -> Option<Placement> {
        let s = MOTION_SCALE as f64;
        let at = [0, 1, 2].map(|k| {
            self.frame[k] * MOTION_SCALE + (f64::from(t.translation[k]) * s).round() as i64
        });
        let [x, y, z, w] = t.rotation;
        let q = Quat::normalized([w, x, y, z].map(|c| (f64::from(c) * ONE as f64).round() as i64))?;
        Some(Placement {
            at,
            orientation: Orientation::Free(q.canonical()),
        })
    }

    fn body(&self, id: HunkId) -> Result<BodyId, TactileError> {
        self.hunks
            .get(&id)
            .map(|b| b.body)
            .ok_or(TactileError::Hunk {
                id,
                why: "no body here",
            })
    }

    fn rotation(&self, body: BodyId) -> [f32; 4] {
        self.world
            .state(body)
            .map_or(Transform::IDENTITY.rotation, |s| s.transform.rotation)
    }

    /// A joint end as a body and its frame in that body.
    fn anchor(&self, end: Anchor) -> Result<(BodyId, Transform), TactileError> {
        let s = MOTION_SCALE as f64;
        let (body, translation) = match end {
            Anchor::Ground(p) => (
                self.terrain_body,
                [0, 1, 2].map(|k| ((p[k] - self.frame[k] * MOTION_SCALE) as f64 / s) as f32),
            ),
            Anchor::Hunk(id, local) => {
                let b = self.hunks.get(&id).ok_or(TactileError::Hunk {
                    id,
                    why: "a joint to a hunk not held here",
                })?;
                (
                    b.body,
                    [0, 1, 2].map(|k| ((local[k] - b.pivot[k]) as f64 / s) as f32),
                )
            },
        };
        Ok((
            body,
            Transform {
                translation,
                rotation: Transform::IDENTITY.rotation,
            },
        ))
    }

    fn shape(&mut self, id: HunkId, content: &HunkContent) -> Result<ShapeId, TactileError> {
        let at = content.volume_ref();
        if let Some((shape, holders)) = self.shapes.get_mut(&at) {
            *holders += 1;
            return Ok(*shape);
        }
        let occupied: Vec<[i32; 3]> = content.solid().map(|(v, _)| v.map(|c| c as i32)).collect();
        if occupied.is_empty() {
            return Err(TactileError::Hunk {
                id,
                why: "a hunk with no solid voxel",
            });
        }
        let shape = self.world.insert_shape(ColliderShape::VoxelGrid {
            cell_size: [1.0; 3],
            occupied,
        })?;
        self.shapes.insert(at, (shape, 1));
        Ok(shape)
    }

    fn release_shape(&mut self, at: VolumeRef) -> Result<(), TactileError> {
        let Some((shape, holders)) = self.shapes.get_mut(&at) else {
            return Ok(());
        };
        *holders -= 1;
        if *holders == 0 {
            let shape = *shape;
            self.shapes.remove(&at);
            self.world.remove_shape(shape)?;
        }
        Ok(())
    }
}

/// A body's velocity carried to a point: `v + ω × (p − x)`.
fn at_point(state: &BodyState, p: [f32; 3]) -> Velocity {
    let v = state.velocity;
    let x = state.transform.translation;
    let r = [p[0] - x[0], p[1] - x[1], p[2] - x[2]];
    let w = v.angular;
    Velocity {
        linear: [
            v.linear[0] + w[1] * r[2] - w[2] * r[1],
            v.linear[1] + w[2] * r[0] - w[0] * r[2],
            v.linear[2] + w[0] * r[1] - w[1] * r[0],
        ],
        angular: w,
    }
}

/// A Q30 quat as conatus's `[x, y, z, w]`.
pub(super) fn f32_quat(q: Quat) -> [f32; 4] {
    let [w, x, y, z] = q.parts().map(|c| (c as f64 / ONE as f64) as f32);
    [x, y, z, w]
}

pub(super) fn conj(q: [f32; 4]) -> [f32; 4] {
    [-q[0], -q[1], -q[2], q[3]]
}

pub(super) fn mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}
