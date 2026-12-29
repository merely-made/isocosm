use std::collections::BTreeMap;

use isometer_core::legs::UNIT as LEG_UNIT;
use isometer_render::skinned::{Bone, JointPose, Pose, Skeleton};

use super::circuit::{AxialKind, EffectorKey, EffectorKind, IkChain, MotorCircuit};
use super::{MotorInput, OscillatorState};

type Mat4 = [[f32; 4]; 4];

const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub(super) fn body_to_world(
    body_pt: [f32; 3],
    origin: [f32; 3],
    scale: f32,
    yaw_radians: f32,
) -> [f32; 3] {
    let (s, c) = yaw_radians.sin_cos();
    let rx = c * body_pt[0] + s * body_pt[2];
    let rz = -s * body_pt[0] + c * body_pt[2];
    [
        origin[0] + rx * scale,
        origin[1] + body_pt[1] * scale,
        origin[2] + rz * scale,
    ]
}

pub(super) fn world_to_body(
    world_pt: [f32; 3],
    origin: [f32; 3],
    scale: f32,
    yaw_radians: f32,
) -> [f32; 3] {
    let inv = 1.0 / scale.max(1e-4);
    let dx = (world_pt[0] - origin[0]) * inv;
    let dy = (world_pt[1] - origin[1]) * inv;
    let dz = (world_pt[2] - origin[2]) * inv;
    let (s, c) = yaw_radians.sin_cos();
    [c * dx - s * dz, dy, s * dx + c * dz]
}

fn v_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn v_add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn v_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn v_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn v_len(a: [f32; 3]) -> f32 {
    v_dot(a, a).sqrt()
}

fn v_norm(a: [f32; 3]) -> [f32; 3] {
    let l = v_len(a);
    if l > 1e-6 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0, -1.0, 0.0]
    }
}

fn quat_normalize(q: [f32; 4]) -> [f32; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3])
        .sqrt()
        .max(1e-6);
    q.map(|c| c / len)
}

fn quat_yxz(yaw: f32, pitch: f32, roll: f32) -> [f32; 4] {
    let (sy, cy) = (yaw * 0.5).sin_cos();
    let (sp, cp) = (pitch * 0.5).sin_cos();
    let (sr, cr) = (roll * 0.5).sin_cos();
    quat_normalize([
        cy * sp * cr + sy * cp * sr,
        sy * cp * cr - cy * sp * sr,
        cy * cp * sr - sy * sp * cr,
        cy * cp * cr + sy * sp * sr,
    ])
}

fn quat_from_arc(from: [f32; 3], to: [f32; 3]) -> [f32; 4] {
    let f = v_norm(from);
    let t = v_norm(to);
    let d = v_dot(f, t);
    if d >= 0.999_99 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    if d <= -0.999_99 {
        let ortho = if f[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        };
        let axis = v_norm(v_cross(f, ortho));
        return [axis[0], axis[1], axis[2], 0.0];
    }
    let c = v_cross(f, t);
    quat_normalize([c[0], c[1], c[2], 1.0 + d])
}

fn mat_from_quat_trans(q: [f32; 4], t: [f32; 3]) -> Mat4 {
    let [x, y, z, w] = quat_normalize(q);
    let (x2, y2, z2) = (x + x, y + y, z + z);
    let (xx, xy, xz) = (x * x2, x * y2, x * z2);
    let (yy, yz, zz) = (y * y2, y * z2, z * z2);
    let (wx, wy, wz) = (w * x2, w * y2, w * z2);
    [
        [1.0 - (yy + zz), xy + wz, xz - wy, 0.0],
        [xy - wz, 1.0 - (xx + zz), yz + wx, 0.0],
        [xz + wy, yz - wx, 1.0 - (xx + yy), 0.0],
        [t[0], t[1], t[2], 1.0],
    ]
}

fn mat_translate(t: [f32; 3]) -> Mat4 {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [t[0], t[1], t[2], 1.0],
    ]
}

fn mat_mul(a: Mat4, b: Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

fn mat_rigid_inv(m: Mat4) -> Mat4 {
    let r0 = [m[0][0], m[1][0], m[2][0], 0.0];
    let r1 = [m[0][1], m[1][1], m[2][1], 0.0];
    let r2 = [m[0][2], m[1][2], m[2][2], 0.0];
    let t = [m[3][0], m[3][1], m[3][2]];
    let it = [
        -(r0[0] * t[0] + r1[0] * t[1] + r2[0] * t[2]),
        -(r0[1] * t[0] + r1[1] * t[1] + r2[1] * t[2]),
        -(r0[2] * t[0] + r1[2] * t[1] + r2[2] * t[2]),
        1.0,
    ];
    [r0, r1, r2, it]
}

fn mat_transform_pt(m: Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}

fn quat_from_mat3(m: Mat4) -> [f32; 4] {
    let (m00, m11, m22) = (m[0][0], m[1][1], m[2][2]);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [(m[1][2] - m[2][1]) / s, (m[2][0] - m[0][2]) / s, (m[0][1] - m[1][0]) / s, 0.25 * s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [0.25 * s, (m[1][0] + m[0][1]) / s, (m[2][0] + m[0][2]) / s, (m[1][2] - m[2][1]) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m[1][0] + m[0][1]) / s, 0.25 * s, (m[2][1] + m[1][2]) / s, (m[2][0] - m[0][2]) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m[2][0] + m[0][2]) / s, (m[2][1] + m[1][2]) / s, 0.25 * s, (m[0][1] - m[1][0]) / s]
    };
    quat_normalize(q)
}

fn hinge_delta(hinge: [f32; 3], rot: [f32; 4]) -> Mat4 {
    mat_mul(
        mat_translate(hinge),
        mat_mul(
            mat_from_quat_trans(rot, [0.0; 3]),
            mat_translate([-hinge[0], -hinge[1], -hinge[2]]),
        ),
    )
}

fn clamp_leg_target(chain: &IkChain, target_sole: [f32; 3]) -> [i64; 3] {
    let inv = 1.0 / LEG_UNIT as f32;
    let ankle_off = chain.leg.ankle_offset.map(|v| v as f32 * inv);
    let desired_ankle = v_add(target_sole, ankle_off);
    let delta = v_sub(desired_ankle, chain.rest_shoulder);
    let dist = v_len(delta);
    let a = chain.leg.lengths[0] as f32 * inv;
    let b = chain.leg.lengths[1] as f32 * inv;
    let min_d = ((a - b).abs() + 0.02).max(0.02);
    let max_d = (a + b - 0.02).max(min_d + 0.01);
    let clamped_ankle = if dist < 1e-5 {
        [chain.rest_shoulder[0], chain.rest_shoulder[1] - min_d, chain.rest_shoulder[2]]
    } else {
        let d = dist.clamp(min_d, max_d) / dist;
        [
            chain.rest_shoulder[0] + delta[0] * d,
            chain.rest_shoulder[1] + delta[1] * d,
            chain.rest_shoulder[2] + delta[2] * d,
        ]
    };
    v_sub(clamped_ankle, ankle_off).map(|v| (v * LEG_UNIT as f32).round() as i64)
}

pub(super) fn solve_bones(
    circuit: &MotorCircuit,
    skeleton: &Skeleton,
    oscillators: &BTreeMap<EffectorKey, OscillatorState>,
    global_phase: f32,
    input: MotorInput,
) -> Option<Vec<Bone>> {
    let n = skeleton.len();
    if n == 0 {
        return None;
    }
    let seed_phase = ((input.motion_seed >> 8) & 0xffff) as f32 / 65536.0 * std::f32::consts::TAU;
    let idle_rate = 0.85 + (((input.motion_seed >> 24) & 0xff) as f32 / 255.0) * 0.45;
    let idle_active = input.motion_seed != 0 || input.time_seconds != 0.0;
    let idle_t = if idle_active { input.time_seconds * idle_rate + seed_phase } else { 0.0 };
    let breath = if idle_active { idle_t.sin() * 0.022 } else { 0.0 };
    let head_poise = if idle_active { (idle_t * 0.47).sin() * 0.038 } else { 0.0 };
    let walk_amp = input.walk_amplitude.clamp(0.0, 1.0);

    let (local_deltas, root_scale_y) = build_local_deltas(
        circuit,
        oscillators,
        global_phase,
        input,
        idle_active,
        idle_t,
        breath,
        head_poise,
        walk_amp,
        n,
    );

    let mut frames: Vec<Mat4> = Vec::with_capacity(n);
    for (i, joint) in skeleton.joints.iter().enumerate() {
        let rest_m = joint.rest.to_cols_array_2d();
        let base = match joint.parent {
            Some(p) => mat_mul(frames[p], rest_m),
            None => rest_m,
        };
        frames.push(mat_mul(base, local_deltas[i]));
    }

    apply_ik_chains(circuit, skeleton, oscillators, &mut frames, input, idle_active, walk_amp);

    let mut pose = Pose::rest(skeleton);
    for (i, joint) in skeleton.joints.iter().enumerate() {
        let parent_f = joint.parent.map_or(IDENTITY, |p| frames[p]);
        let inv_rest = mat_rigid_inv(joint.rest.to_cols_array_2d());
        let local_m = mat_mul(inv_rest, mat_mul(mat_rigid_inv(parent_f), frames[i]));
        pose.joints[i] = JointPose {
            translation: [local_m[3][0], local_m[3][1], local_m[3][2]],
            rotation: quat_from_mat3(local_m),
            scale: if i == 0 { [1.0, root_scale_y, 1.0] } else { [1.0; 3] },
        };
    }
    pose.bones(skeleton).ok()
}

#[allow(clippy::too_many_arguments)]
fn build_local_deltas(
    circuit: &MotorCircuit,
    oscillators: &BTreeMap<EffectorKey, OscillatorState>,
    global_phase: f32,
    input: MotorInput,
    idle_active: bool,
    idle_t: f32,
    breath: f32,
    head_poise: f32,
    walk_amp: f32,
    n: usize,
) -> (Vec<Mat4>, f32) {
    let walk_rad = global_phase * std::f32::consts::TAU;
    let mut local_deltas: Vec<Mat4> = vec![IDENTITY; n];
    let mut root_scale_y = 1.0;

    for (a_idx, axial) in circuit.axial.iter().enumerate() {
        match axial.kind {
            AxialKind::Root => {
                let bob = if walk_amp > 0.0 { (walk_rad * 2.0).cos() * circuit.gait.body_bob * walk_amp } else { 0.0 };
                let sway_yaw = if circuit.ik_chains.is_empty() && circuit.pendulums.is_empty() {
                    walk_rad.sin() * circuit.gait.spine_wave * 0.45 * walk_amp
                } else {
                    walk_rad.cos() * circuit.gait.spine_wave * 0.4 * walk_amp
                };
                local_deltas[axial.joint] = mat_from_quat_trans(quat_yxz(sway_yaw, breath * 0.55, 0.0), [0.0, bob, 0.0]);
                root_scale_y = 1.0 + breath * 0.35;
            }
            AxialKind::Head => {
                let counter_yaw = head_poise - walk_rad.cos() * 0.035 * walk_amp;
                let nod = (idle_t * 0.71).cos() * (if idle_active { 0.018 } else { 0.0 })
                    + (walk_rad * 2.0).sin() * 0.025 * walk_amp;
                local_deltas[axial.joint] = mat_from_quat_trans(quat_yxz(counter_yaw, nod, 0.0), [0.0; 3]);
            }
            AxialKind::Spine | AxialKind::Tail => {
                let wave_phase = oscillators
                    .values()
                    .zip(&circuit.oscillators)
                    .find_map(|(st, spec)| (spec.kind == EffectorKind::SpineWave(a_idx)).then_some(st.phase))
                    .unwrap_or_else(|| (global_phase - axial.chain_progress * 0.35).rem_euclid(1.0));
                let amp = if axial.kind == AxialKind::Tail {
                    (0.14 * walk_amp + if idle_active { 0.05 } else { 0.0 }).min(0.32)
                } else {
                    circuit.gait.spine_wave * walk_amp
                };
                let yaw = if walk_amp > 0.01 {
                    (wave_phase * std::f32::consts::TAU).sin() * amp
                } else if axial.kind == AxialKind::Tail && idle_active {
                    (idle_t * 0.83).sin() * 0.06
                } else {
                    0.0
                };
                local_deltas[axial.joint] = mat_from_quat_trans(quat_yxz(yaw, 0.0, 0.0), [0.0; 3]);
            }
            AxialKind::Rigid => {}
        }
    }

    for spec in &circuit.oscillators {
        let Some(st) = oscillators.get(&spec.key) else { continue };
        match spec.kind {
            EffectorKind::GroundPendulum(p_idx) => {
                let limb = circuit.pendulums[p_idx];
                let pitch = st.contact.map_or(0.0, |contact| {
                    let target_body = world_to_body(contact.current_world, input.origin, input.scale, input.yaw_radians);
                    let rest_sole = limb.rest_sole.unwrap_or(target_body);
                    ((target_body[2] - rest_sole[2]) / limb.length_cells.max(1.0)).clamp(-0.75, 0.75)
                });
                local_deltas[limb.joint] = hinge_delta(limb.hinge_local, quat_yxz(0.0, pitch, breath * 0.25 * limb.side_sign));
            }
            EffectorKind::UpperAppendage(p_idx) => {
                let limb = circuit.pendulums[p_idx];
                let cyc = (st.phase * std::f32::consts::TAU).sin();
                let rot = if limb.is_wing_or_fin {
                    let flap = cyc * 0.42 * walk_amp + breath * 1.4 * limb.side_sign;
                    quat_yxz(0.0, cyc * 0.12 * walk_amp, flap * limb.side_sign)
                } else {
                    quat_yxz(0.0, cyc * 0.34 * walk_amp, breath * 0.35 * limb.side_sign)
                };
                local_deltas[limb.joint] = hinge_delta(limb.hinge_local, rot);
            }
            EffectorKind::IkLeg(_) | EffectorKind::SpineWave(_) => {}
        }
    }

    (local_deltas, root_scale_y)
}

fn apply_ik_chains(
    circuit: &MotorCircuit,
    skeleton: &Skeleton,
    oscillators: &BTreeMap<EffectorKey, OscillatorState>,
    frames: &mut [Mat4],
    input: MotorInput,
    idle_active: bool,
    walk_amp: f32,
) {
    let inv = 1.0 / LEG_UNIT as f32;
    for spec in &circuit.oscillators {
        let EffectorKind::IkLeg(c_idx) = spec.kind else { continue };
        let Some(contact) = oscillators.get(&spec.key).and_then(|st| st.contact) else { continue };
        let chain = &circuit.ik_chains[c_idx];
        let target_body = world_to_body(contact.current_world, input.origin, input.scale, input.yaw_radians);
        let parent_delta = match skeleton.joints[chain.upper_joint].parent {
            Some(p) => mat_mul(frames[p], mat_rigid_inv(skeleton.joints[p].bind.to_cols_array_2d())),
            None => IDENTITY,
        };
        let trunk_target = mat_transform_pt(mat_rigid_inv(parent_delta), target_body);
        if walk_amp <= 1e-5 && !idle_active && v_len(v_sub(trunk_target, chain.rest_sole)) < 1e-3 {
            continue;
        }
        let sole_fixed = clamp_leg_target(chain, trunk_target);
        let Some([knee_fixed, ankle_fixed]) = chain.leg.solve(sole_fixed) else { continue };
        let solved_knee = knee_fixed.map(|v| v as f32 * inv);
        let solved_ankle = ankle_fixed.map(|v| v as f32 * inv);

        let q_upper = quat_from_arc(
            v_sub(chain.rest_knee, chain.rest_shoulder),
            v_sub(solved_knee, chain.rest_shoulder),
        );
        let upper_bind = skeleton.joints[chain.upper_joint].bind.to_cols_array_2d();
        frames[chain.upper_joint] = mat_mul(parent_delta, mat_mul(hinge_delta(chain.rest_shoulder, q_upper), upper_bind));

        let q_lower = quat_from_arc(
            v_sub(chain.rest_ankle, chain.rest_knee),
            v_sub(solved_ankle, solved_knee),
        );
        let lower_bind = skeleton.joints[chain.lower_joint].bind.to_cols_array_2d();
        let lower_move = mat_mul(
            mat_translate(solved_knee),
            mat_mul(
                mat_from_quat_trans(q_lower, [0.0; 3]),
                mat_translate([-chain.rest_knee[0], -chain.rest_knee[1], -chain.rest_knee[2]]),
            ),
        );
        frames[chain.lower_joint] = mat_mul(parent_delta, mat_mul(lower_move, lower_bind));

        let foot_pitch = if contact.planted { 0.0 } else { -0.14 * walk_amp };
        let foot_bind = skeleton.joints[chain.foot_joint].bind.to_cols_array_2d();
        let foot_move = mat_mul(
            mat_translate(solved_ankle),
            mat_mul(
                mat_from_quat_trans(quat_yxz(0.0, foot_pitch, 0.0), [0.0; 3]),
                mat_translate([-chain.rest_ankle[0], -chain.rest_ankle[1], -chain.rest_ankle[2]]),
            ),
        );
        frames[chain.foot_joint] = mat_mul(parent_delta, mat_mul(foot_move, foot_bind));
    }
}
