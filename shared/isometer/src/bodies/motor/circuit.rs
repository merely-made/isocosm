use std::collections::{BTreeMap, BTreeSet};

use isometer_core::legs::{self, Leg, UNIT as LEG_UNIT};
use isometer_core::{BodyDocument, PartId};
use isometer_render::skinned::{Skeleton, is_rigid_shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EffectorKey {
    pub origin: Option<u64>,
    pub part: PartId,
}

impl EffectorKey {
    pub fn of(doc: &BodyDocument, part: PartId) -> Self {
        let origin = doc.part(part).and_then(|p| p.origin);
        Self { origin, part }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GaitRow {
    pub duty_factor: f32,
    pub leg_phases: Vec<f32>,
    pub step_height: f32,
    pub body_bob: f32,
    pub spine_wave: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseCoupling {
    pub neighbor: usize,
    pub preferred_offset: f32,
    pub gain: f32,
    pub inhibit_simultaneous_swing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectorKind {
    IkLeg(usize),
    GroundPendulum(usize),
    UpperAppendage(usize),
    SpineWave(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct OscillatorSpec {
    pub key: EffectorKey,
    pub part: PartId,
    pub kind: EffectorKind,
    pub initial_phase: f32,
    pub rest_sole_body: Option<[f32; 3]>,
    pub reach_cells: f32,
    pub couplings: Vec<PhaseCoupling>,
}

#[derive(Clone, Debug)]
pub struct IkChain {
    pub upper_joint: usize,
    pub lower_joint: usize,
    pub foot_joint: usize,
    pub leg: Leg,
    pub rest_shoulder: [f32; 3],
    pub rest_knee: [f32; 3],
    pub rest_ankle: [f32; 3],
    pub rest_sole: [f32; 3],
    pub length_cells: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PendulumLimb {
    pub joint: usize,
    pub part: PartId,
    pub hinge_local: [f32; 3],
    pub rest_sole: Option<[f32; 3]>,
    pub length_cells: f32,
    pub side_sign: f32,
    pub is_wing_or_fin: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxialKind {
    Root,
    Head,
    Spine,
    Tail,
    Rigid,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxialNode {
    pub joint: usize,
    pub kind: AxialKind,
    pub chain_progress: f32,
}

#[derive(Clone, Debug)]
pub struct MotorCircuit {
    pub gait: GaitRow,
    pub ik_chains: Vec<IkChain>,
    pub pendulums: Vec<PendulumLimb>,
    pub axial: Vec<AxialNode>,
    pub oscillators: Vec<OscillatorSpec>,
    pub reference_leg_cells: f32,
    pub stride_length_cells: f32,
    pub ground_offset_cells: f32,
}

struct SupportCandidate {
    osc_kind: EffectorKind,
    key: EffectorKey,
    part: PartId,
    anchor: [f32; 3],
    rest_sole: [f32; 3],
    length_cells: f32,
}

impl MotorCircuit {
    pub fn of(doc: &BodyDocument, skeleton: &Skeleton) -> Self {
        let aabb = doc.aabb();
        let ground_y = aabb.min[1] as f32;
        let root_centre = doc.world_pivot(doc.root).unwrap_or([0; 3]).map(|v| v as f32);
        let (ik_chains, mut supports, mut claimed) = discover_ik_chains(doc, skeleton);
        let (pendulums, upper_appendages, axial) = classify_remaining_joints(
            doc,
            skeleton,
            root_centre,
            ground_y,
            &mut supports,
            &mut claimed,
        );
        wire_circuit(
            doc,
            &aabb,
            root_centre,
            ground_y,
            ik_chains,
            pendulums,
            axial,
            supports,
            upper_appendages,
        )
    }
}

fn discover_ik_chains(
    doc: &BodyDocument,
    skeleton: &Skeleton,
) -> (Vec<IkChain>, Vec<SupportCandidate>, BTreeSet<usize>) {
    let mut joint_by_part = BTreeMap::new();
    for (idx, joint) in skeleton.joints.iter().enumerate() {
        joint_by_part.insert(joint.part, idx);
    }
    let mut claimed = BTreeSet::new();
    let mut ik_chains = Vec::new();
    let mut supports = Vec::new();
    let inv = 1.0 / LEG_UNIT as f32;
    for leg in legs::chains(doc) {
        let (Some(&uj), Some(&lj), Some(&fj)) = (
            joint_by_part.get(&leg.upper),
            joint_by_part.get(&leg.lower),
            joint_by_part.get(&leg.foot),
        ) else {
            continue;
        };
        claimed.extend([uj, lj, fj]);
        let rest_shoulder = leg.shoulder.map(|v| v as f32 * inv);
        let rest_knee = leg.knee.map(|v| v as f32 * inv);
        let rest_sole = leg.sole.map(|v| v as f32 * inv);
        let rest_ankle = [0, 1, 2].map(|k| (leg.sole[k] + leg.ankle_offset[k]) as f32 * inv);
        let length_cells = (leg.lengths[0] + leg.lengths[1]).max(256) as f32 * inv;
        let idx = ik_chains.len();
        ik_chains.push(IkChain {
            upper_joint: uj,
            lower_joint: lj,
            foot_joint: fj,
            leg: leg.clone(),
            rest_shoulder,
            rest_knee,
            rest_ankle,
            rest_sole,
            length_cells,
        });
        supports.push(SupportCandidate {
            osc_kind: EffectorKind::IkLeg(idx),
            key: EffectorKey::of(doc, leg.foot),
            part: leg.foot,
            anchor: rest_shoulder,
            rest_sole,
            length_cells,
        });
    }
    (ik_chains, supports, claimed)
}

#[allow(clippy::type_complexity)]
fn classify_remaining_joints(
    doc: &BodyDocument,
    skeleton: &Skeleton,
    root_centre: [f32; 3],
    ground_y: f32,
    supports: &mut Vec<SupportCandidate>,
    claimed: &mut BTreeSet<usize>,
) -> (
    Vec<PendulumLimb>,
    Vec<(usize, PartId, [f32; 3])>,
    Vec<AxialNode>,
) {
    let children = skeleton.children();
    let mut pendulums = Vec::new();
    let mut upper = Vec::new();
    let mut axial = Vec::new();

    for (j_idx, joint) in skeleton.joints.iter().enumerate() {
        if claimed.contains(&j_idx) {
            continue;
        }
        let Some(part) = doc.part(joint.part) else {
            continue;
        };
        if j_idx == 0 || joint.parent.is_none() {
            axial.push(AxialNode { joint: j_idx, kind: AxialKind::Root, chain_progress: 0.0 });
            continue;
        }
        if is_rigid_shape(&part.shape) {
            axial.push(AxialNode { joint: j_idx, kind: AxialKind::Rigid, chain_progress: 0.0 });
            continue;
        }
        let pivot = doc.world_pivot(part.id).unwrap_or([0; 3]);
        let part_min_y = (pivot[1] - part.half_extent[1]) as f32;
        let rel = [
            pivot[0] as f32 - root_centre[0],
            pivot[1] as f32 - root_centre[1],
            pivot[2] as f32 - root_centre[2],
        ];
        let is_leaf = children[j_idx].is_empty();
        let shape = part.shape.as_str();
        let is_head = matches!(shape, "part-shape:snout" | "part-shape:jaw" | "part-shape:ear" | "part-shape:crest");
        let is_wing_fin = matches!(shape, "part-shape:wing" | "part-shape:fin" | "part-shape:pincer");
        let touches_ground = is_leaf
            && !is_head
            && !is_wing_fin
            && (part_min_y - ground_y).abs() <= 2.5
            && rel[1] < -0.5
            && (part.half_extent[1] >= part.half_extent[0].min(part.half_extent[2]) || rel[0].abs() > 0.5);

        if touches_ground {
            let length_cells = (part.half_extent[1] * 2).max(2) as f32;
            let rest_sole = [pivot[0] as f32, part_min_y, pivot[2] as f32];
            let p_idx = pendulums.len();
            let side_sign = if rel[0] < -0.25 { -1.0 } else if rel[0] > 0.25 { 1.0 } else { 0.0 };
            pendulums.push(PendulumLimb {
                joint: j_idx,
                part: part.id,
                hinge_local: [0.0, part.half_extent[1] as f32, 0.0],
                rest_sole: Some(rest_sole),
                length_cells,
                side_sign,
                is_wing_or_fin: false,
            });
            supports.push(SupportCandidate {
                osc_kind: EffectorKind::GroundPendulum(p_idx),
                key: EffectorKey::of(doc, part.id),
                part: part.id,
                anchor: [pivot[0] as f32, pivot[1] as f32 + part.half_extent[1] as f32, pivot[2] as f32],
                rest_sole,
                length_cells,
            });
            claimed.insert(j_idx);
        } else if is_wing_fin || (is_leaf && !is_head && rel[0].abs() > root_half_x(doc) * 0.75) {
            let side_sign = if rel[0] < 0.0 { -1.0 } else { 1.0 };
            let hinge_local = if is_wing_fin {
                [-side_sign * part.half_extent[0] as f32, 0.0, 0.0]
            } else {
                [0.0, part.half_extent[1] as f32, 0.0]
            };
            let length_cells = (part.half_extent[0].max(part.half_extent[1]) * 2).max(2) as f32;
            let p_idx = pendulums.len();
            pendulums.push(PendulumLimb {
                joint: j_idx,
                part: part.id,
                hinge_local,
                rest_sole: None,
                length_cells,
                side_sign,
                is_wing_or_fin: is_wing_fin,
            });
            upper.push((p_idx, joint.part, rel));
            claimed.insert(j_idx);
        } else if is_head || (rel[1] > 2.0 && rel[2] <= 2.0 && is_leaf) || (rel[2] < -2.0 && rel[0].abs() <= 2.0) {
            axial.push(AxialNode { joint: j_idx, kind: AxialKind::Head, chain_progress: 0.0 });
        } else {
            let kind = if is_leaf && rel[2] > 2.0 { AxialKind::Tail } else { AxialKind::Spine };
            axial.push(AxialNode { joint: j_idx, kind, chain_progress: chain_depth(skeleton, j_idx) as f32 });
        }
    }

    let max_depth = axial
        .iter()
        .filter(|a| matches!(a.kind, AxialKind::Spine | AxialKind::Tail))
        .map(|a| a.chain_progress)
        .fold(1.0f32, f32::max);
    for node in &mut axial {
        if matches!(node.kind, AxialKind::Spine | AxialKind::Tail) {
            node.chain_progress = (node.chain_progress / max_depth).clamp(0.0, 1.0);
        }
    }
    (pendulums, upper, axial)
}

fn root_half_x(doc: &BodyDocument) -> f32 {
    doc.part(doc.root).map_or(2.0, |p| p.half_extent[0].max(1) as f32)
}

fn chain_depth(skeleton: &Skeleton, mut idx: usize) -> usize {
    let mut d = 0;
    while let Some(p) = skeleton.joints[idx].parent {
        d += 1;
        idx = p;
    }
    d
}

#[allow(clippy::too_many_arguments)]
fn wire_circuit(
    doc: &BodyDocument,
    aabb: &isometer_core::Aabb,
    root_centre: [f32; 3],
    ground_y: f32,
    ik_chains: Vec<IkChain>,
    pendulums: Vec<PendulumLimb>,
    axial: Vec<AxialNode>,
    mut supports: Vec<SupportCandidate>,
    upper_appendages: Vec<(usize, PartId, [f32; 3])>,
) -> MotorCircuit {
    let support_count = supports.len();
    let body_span = ((aabb.max[2] - aabb.min[2]).max(aabb.max[0] - aabb.min[0])).max(2) as f32;
    let reference_leg_cells = if supports.is_empty() {
        (body_span * 0.35).max(1.0)
    } else {
        let sum: f32 = supports.iter().map(|s| s.length_cells).sum();
        (sum / supports.len() as f32).max(1.0)
    };
    let stride_length_cells = if supports.is_empty() {
        (body_span * 0.45).max(0.75)
    } else {
        (reference_leg_cells * 0.72).max(0.6)
    };
    let duty_factor = match support_count {
        0 => 0.5,
        1 => 0.52,
        2 => 0.60,
        3 => 0.66,
        4 => 0.62,
        _ => 0.56,
    };

    let (mut oscillators, leg_phases) = if support_count > 0 {
        wire_support_oscillators(&mut supports, root_centre)
    } else {
        (wire_spine_oscillators(doc, &axial, stride_length_cells), Vec::new())
    };

    for (p_idx, part_id, rel) in upper_appendages {
        let side_positive = rel[0] >= 0.0;
        let phase = if side_positive { 0.0 } else { 0.5 };
        let mut couplings = Vec::new();
        if let Some((leg_osc, _)) = oscillators.iter().enumerate().take(support_count).find(|(_, o)| {
            o.rest_sole_body.is_some_and(|sole| (sole[0] >= root_centre[0]) == side_positive)
        }) {
            couplings.push(PhaseCoupling {
                neighbor: leg_osc,
                preferred_offset: 0.5,
                gain: 2.0,
                inhibit_simultaneous_swing: false,
            });
        }
        oscillators.push(OscillatorSpec {
            key: EffectorKey::of(doc, part_id),
            part: part_id,
            kind: EffectorKind::UpperAppendage(p_idx),
            initial_phase: phase,
            rest_sole_body: None,
            reach_cells: pendulums[p_idx].length_cells * 0.5,
            couplings,
        });
    }

    let spine_wave = if support_count == 0 { 0.34 } else if support_count >= 4 { 0.07 } else { 0.03 };
    let step_height = (reference_leg_cells * 0.24).clamp(0.18, 2.5);
    let body_bob = if support_count == 0 { 0.02 } else { (reference_leg_cells * 0.045).clamp(0.03, 0.45) };

    MotorCircuit {
        gait: GaitRow { duty_factor, leg_phases, step_height, body_bob, spine_wave },
        ik_chains,
        pendulums,
        axial,
        oscillators,
        reference_leg_cells,
        stride_length_cells,
        ground_offset_cells: ground_y,
    }
}

fn wire_support_oscillators(
    supports: &mut [SupportCandidate],
    root_centre: [f32; 3],
) -> (Vec<OscillatorSpec>, Vec<f32>) {
    let n = supports.len();
    let left_n = supports.iter().filter(|s| s.anchor[0] < root_centre[0] - 0.25).count();
    let right_n = supports.iter().filter(|s| s.anchor[0] > root_centre[0] + 0.25).count();
    if n.is_multiple_of(2) && left_n == n / 2 && right_n == n / 2 {
        return wire_bilateral_supports(supports, root_centre);
    }
    wire_radial_supports(supports, root_centre)
}

fn wire_bilateral_supports(
    supports: &mut [SupportCandidate],
    root_centre: [f32; 3],
) -> (Vec<OscillatorSpec>, Vec<f32>) {
    supports.sort_by(|a, b| {
        a.anchor[2]
            .total_cmp(&b.anchor[2])
            .then((a.anchor[0] >= root_centre[0]).cmp(&(b.anchor[0] >= root_centre[0])))
    });
    let pairs = supports.len() / 2;
    let row_shift = match pairs {
        1 => 0.0,
        2 | 3 => 0.5,
        _ => 1.0 / (pairs as f32).min(4.0),
    };
    let mut leg_phases = Vec::with_capacity(supports.len());
    for pair in 0..pairs {
        let base = (pair as f32 * row_shift).rem_euclid(1.0);
        leg_phases.push(base);
        leg_phases.push((base + 0.5).rem_euclid(1.0));
    }
    let mut oscillators = Vec::with_capacity(supports.len());
    for (idx, sup) in supports.iter().enumerate() {
        let pair = idx / 2;
        let side = idx % 2;
        let mut couplings = vec![PhaseCoupling {
            neighbor: pair * 2 + (1 - side),
            preferred_offset: 0.5,
            gain: 2.6,
            inhibit_simultaneous_swing: true,
        }];
        if pair > 0 {
            couplings.push(PhaseCoupling {
                neighbor: (pair - 1) * 2 + side,
                preferred_offset: (1.0 - row_shift).rem_euclid(1.0),
                gain: 1.8,
                inhibit_simultaneous_swing: pairs <= 3,
            });
        }
        if pair + 1 < pairs {
            couplings.push(PhaseCoupling {
                neighbor: (pair + 1) * 2 + side,
                preferred_offset: row_shift,
                gain: 1.8,
                inhibit_simultaneous_swing: pairs <= 3,
            });
        }
        oscillators.push(OscillatorSpec {
            key: sup.key,
            part: sup.part,
            kind: sup.osc_kind,
            initial_phase: leg_phases[idx],
            rest_sole_body: Some(sup.rest_sole),
            reach_cells: (sup.length_cells * 0.65).max(0.5),
            couplings,
        });
    }
    (oscillators, leg_phases)
}

fn wire_radial_supports(
    supports: &mut [SupportCandidate],
    root_centre: [f32; 3],
) -> (Vec<OscillatorSpec>, Vec<f32>) {
    supports.sort_by(|a, b| {
        let ang_a = (a.anchor[2] - root_centre[2]).atan2(a.anchor[0] - root_centre[0]);
        let ang_b = (b.anchor[2] - root_centre[2]).atan2(b.anchor[0] - root_centre[0]);
        ang_a.total_cmp(&ang_b)
    });
    let n = supports.len();
    let step_offset = if n <= 1 { 0.0 } else { (n / 2).max(1) as f32 / n as f32 };
    let mut leg_phases = Vec::with_capacity(n);
    let mut oscillators = Vec::with_capacity(n);
    for (idx, sup) in supports.iter().enumerate() {
        let phase = (idx as f32 * step_offset).rem_euclid(1.0);
        leg_phases.push(phase);
        let mut couplings = Vec::new();
        if n >= 2 {
            couplings.push(PhaseCoupling {
                neighbor: (idx + 1) % n,
                preferred_offset: step_offset,
                gain: 2.4,
                inhibit_simultaneous_swing: true,
            });
            if n >= 3 {
                couplings.push(PhaseCoupling {
                    neighbor: (idx + n - 1) % n,
                    preferred_offset: (1.0 - step_offset).rem_euclid(1.0),
                    gain: 2.4,
                    inhibit_simultaneous_swing: true,
                });
            }
        }
        oscillators.push(OscillatorSpec {
            key: sup.key,
            part: sup.part,
            kind: sup.osc_kind,
            initial_phase: phase,
            rest_sole_body: Some(sup.rest_sole),
            reach_cells: (sup.length_cells * 0.65).max(0.5),
            couplings,
        });
    }
    (oscillators, leg_phases)
}

fn wire_spine_oscillators(
    doc: &BodyDocument,
    axial: &[AxialNode],
    stride_length_cells: f32,
) -> Vec<OscillatorSpec> {
    let mut oscillators: Vec<OscillatorSpec> = Vec::new();
    for (a_idx, node) in axial.iter().enumerate() {
        if matches!(node.kind, AxialKind::Spine | AxialKind::Tail) {
            let part = doc.parts.get(node.joint).map_or(doc.root, |p| p.id);
            let phase = (node.chain_progress * 0.65).rem_euclid(1.0);
            let mut couplings = Vec::new();
            if !oscillators.is_empty() {
                couplings.push(PhaseCoupling {
                    neighbor: oscillators.len() - 1,
                    preferred_offset: 0.82,
                    gain: 2.2,
                    inhibit_simultaneous_swing: false,
                });
            }
            oscillators.push(OscillatorSpec {
                key: EffectorKey::of(doc, part),
                part,
                kind: EffectorKind::SpineWave(a_idx),
                initial_phase: phase,
                rest_sole_body: None,
                reach_cells: stride_length_cells,
                couplings,
            });
        }
    }
    oscillators
}
