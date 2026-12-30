use std::collections::BTreeMap;

use isometer_core::PartId;
use isometer_lens::BrickMap;
use isometer_render::skinned::{Bone, Skeleton};

mod circuit;
mod ik;
#[cfg(test)]
mod tests;

pub use circuit::{
    AxialKind, AxialNode, EffectorKey, EffectorKind, GaitRow, IkChain, MotorCircuit,
    OscillatorSpec, PendulumLimb, PhaseCoupling,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootContact {
    pub part: PartId,
    pub planted_world: [f32; 3],
    pub swing_from_world: [f32; 3],
    pub current_world: [f32; 3],
    pub planted: bool,
    pub slip: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotorInput {
    pub origin: [f32; 3],
    pub scale: f32,
    pub yaw_radians: f32,
    pub motion_seed: u64,
    pub time_seconds: f32,
    pub walk_phase: Option<f32>,
    pub walk_amplitude: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct OscillatorState {
    phase: f32,
    learned_offset: f32,
    contact: Option<FootContact>,
}

#[derive(Clone, Debug, Default)]
pub struct MotorState {
    pub phase: f32,
    pub heading_rad: f32,
    pub speed_cells_per_s: f32,
    pub planted_soles: Vec<[f32; 3]>,
    oscillators: BTreeMap<EffectorKey, OscillatorState>,
    last_origin: Option<[f32; 3]>,
    last_time: Option<f32>,
    initialized_revision: Option<u64>,
}

pub fn sample_terrain_height(
    terrain: Option<(&BrickMap, f32)>,
    world_x: f32,
    nominal_y: f32,
    world_z: f32,
    max_step_cells: i32,
) -> f32 {
    let Some((map, cell_size)) = terrain else {
        return nominal_y;
    };
    let cell = cell_size.max(1e-4);
    let cx = (world_x / cell).floor() as i32;
    let cz = (world_z / cell).floor() as i32;
    let base_cy = (nominal_y / cell).round() as i32;
    let span = max_step_cells.clamp(1, 8);
    for dy in (-span - 2..=span).rev() {
        let cy = base_cy + dy;
        let below = map.material_at([cx, cy - 1, cz]);
        let here = map.material_at([cx, cy, cz]);
        if below != 0 && here == 0 {
            return cy as f32 * cell;
        }
    }
    nominal_y
}

fn wrap_unit(v: f32) -> f32 {
    v.rem_euclid(1.0)
}

fn wrap_signed(v: f32) -> f32 {
    (v + 0.5).rem_euclid(1.0) - 0.5
}

fn horiz_dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dz = a[2] - b[2];
    (dx * dx + dz * dz).sqrt()
}

struct StepEnv<'a> {
    input: MotorInput,
    scale: f32,
    active_amp: f32,
    duty: f32,
    stride_cells: f32,
    step_height: f32,
    base_ground_y: f32,
    max_step_cells: i32,
    forward_world: [f32; 3],
    explicit_drive: Option<f32>,
    terrain: Option<(&'a BrickMap, f32)>,
}

impl MotorState {
    #[must_use]
    pub fn born() -> Self {
        Self::default()
    }

    pub fn reset_personal_offsets(&mut self) {
        for osc in self.oscillators.values_mut() {
            osc.learned_offset = 0.0;
        }
    }

    #[must_use]
    pub fn learned_offset(&self, key: EffectorKey) -> Option<f32> {
        self.oscillators.get(&key).map(|osc| osc.learned_offset)
    }

    pub fn contacts(&self) -> impl Iterator<Item = FootContact> + '_ {
        self.oscillators.values().filter_map(|osc| osc.contact)
    }

    pub fn posed_feet_sim(
        &self,
        origin_world: [f32; 3],
        scale: f32,
        site_window_min: [i64; 3],
    ) -> BTreeMap<PartId, [i64; 3]> {
        let _ = (origin_world, scale);
        let mut out = BTreeMap::new();
        for contact in self.contacts() {
            let sim_at = [0, 1, 2].map(|k| {
                let world_cells = site_window_min[k] as f64 + f64::from(contact.current_world[k]);
                (world_cells * (isometer_core::legs::UNIT as f64)).round() as i64
            });
            out.insert(contact.part, sim_at);
        }
        out
    }

    pub fn posed_feet_body_local(
        &self,
        origin: [f32; 3],
        scale: f32,
        yaw_radians: f32,
    ) -> BTreeMap<PartId, [i64; 3]> {
        let mut out = BTreeMap::new();
        for contact in self.contacts() {
            let body_pt = ik::world_to_body(contact.current_world, origin, scale, yaw_radians);
            let fixed = body_pt.map(|v| (v * isometer_core::legs::UNIT as f32).round() as i64);
            out.insert(contact.part, fixed);
        }
        out
    }

    pub fn evaluate(
        &mut self,
        circuit: &MotorCircuit,
        skeleton: &Skeleton,
        revision: u64,
        input: MotorInput,
        terrain: Option<(&BrickMap, f32)>,
    ) -> Option<Vec<Bone>> {
        self.rebind(circuit, revision, input.motion_seed);
        let dt = self.measure_motion(circuit, input);
        self.step_oscillators(circuit, input, dt, terrain);
        ik::solve_bones(circuit, skeleton, &self.oscillators, self.phase, input)
    }

    fn rebind(&mut self, circuit: &MotorCircuit, revision: u64, seed: u64) {
        if self.initialized_revision == Some(revision)
            && self.oscillators.len() == circuit.oscillators.len()
        {
            return;
        }
        let seed_offset = ((seed >> 8) & 0xffff) as f32 / 65536.0;
        let mut next = BTreeMap::new();
        for (idx, spec) in circuit.oscillators.iter().enumerate() {
            let entry = self.oscillators.get(&spec.key).copied().unwrap_or_else(|| {
                let base_phase = circuit
                    .gait
                    .leg_phases
                    .get(idx)
                    .copied()
                    .unwrap_or(spec.initial_phase);
                OscillatorState {
                    phase: wrap_unit(base_phase + seed_offset),
                    learned_offset: 0.0,
                    contact: None,
                }
            });
            next.insert(spec.key, entry);
        }
        self.oscillators = next;
        self.initialized_revision = Some(revision);
    }

    fn measure_motion(&mut self, circuit: &MotorCircuit, input: MotorInput) -> f32 {
        let raw_dt = match self.last_time {
            Some(prev) if input.time_seconds >= prev => (input.time_seconds - prev).min(0.25),
            _ => 0.0,
        };
        self.last_time = Some(input.time_seconds);
        self.heading_rad = input.yaw_radians;

        let moved = self
            .last_origin
            .map_or(0.0, |prev| horiz_dist(input.origin, prev));
        self.last_origin = Some(input.origin);

        let ref_leg = (circuit.reference_leg_cells * input.scale).max(0.5);
        let natural_speed = 1.6 * ref_leg.sqrt();
        if raw_dt > 1e-4 && moved > 1e-5 {
            let measured = (moved / raw_dt).min(natural_speed * 4.0);
            self.speed_cells_per_s = self.speed_cells_per_s * 0.55 + measured * 0.45;
        } else if input.walk_amplitude > 0.01 {
            self.speed_cells_per_s = natural_speed * input.walk_amplitude.clamp(0.0, 1.5);
        } else if raw_dt > 1e-4 {
            self.speed_cells_per_s *= (1.0 - raw_dt * 8.0).max(0.0);
        } else {
            self.speed_cells_per_s = 0.0;
        }
        raw_dt
    }

    fn step_oscillators(
        &mut self,
        circuit: &MotorCircuit,
        input: MotorInput,
        dt: f32,
        terrain: Option<(&BrickMap, f32)>,
    ) {
        let scale = input.scale.max(1e-4);
        let ref_leg = (circuit.reference_leg_cells * scale).max(0.5);
        let froude = (self.speed_cells_per_s / (9.81 * ref_leg).sqrt()).clamp(0.0, 1.2);
        let seed_rate = 0.88 + (((input.motion_seed >> 24) & 0xff) as f32 / 255.0) * 0.24;
        let stride_cells = (circuit.stride_length_cells * scale).max(0.35);
        let active_amp = input
            .walk_amplitude
            .clamp(0.0, 1.0)
            .max((self.speed_cells_per_s / (stride_cells * 1.8)).clamp(0.0, 1.0));
        let duty = (circuit.gait.duty_factor - 0.16 * (froude - 0.35).max(0.0)).clamp(0.36, 0.82);
        let freq_hz = if active_amp > 0.01 {
            (self.speed_cells_per_s / stride_cells).max(0.85 * seed_rate)
        } else {
            0.0
        };
        let explicit_drive = input.walk_phase.filter(|_| dt <= 1e-5);
        if let Some(p) = explicit_drive {
            self.phase = wrap_unit(p);
        } else if dt > 0.0 && freq_hz > 0.0 {
            self.phase = wrap_unit(self.phase + freq_hz * dt);
        }

        let prev: Vec<OscillatorState> = circuit
            .oscillators
            .iter()
            .map(|s| self.oscillators.get(&s.key).copied().unwrap_or_default())
            .collect();
        let prev_swing: Vec<bool> = prev
            .iter()
            .map(|s| active_amp > 0.01 && s.phase >= duty)
            .collect();

        let env = StepEnv {
            input,
            scale,
            active_amp,
            duty,
            stride_cells,
            step_height: circuit.gait.step_height,
            base_ground_y: input.origin[1] + circuit.ground_offset_cells * scale,
            max_step_cells: (circuit.reference_leg_cells * 0.75).ceil() as i32,
            forward_world: [input.yaw_radians.sin(), 0.0, input.yaw_radians.cos()],
            explicit_drive,
            terrain,
        };

        self.planted_soles.clear();
        let mut next_states = Vec::with_capacity(circuit.oscillators.len());
        for (i, spec) in circuit.oscillators.iter().enumerate() {
            let mut st = advance_phase(prev[i], spec, &prev, &prev_swing, &env, freq_hz, froude, dt);
            if let Some(rest_sole) = spec.rest_sole_body {
                let contact = update_foot_contact(&mut st, spec, rest_sole, &prev_swing, &env);
                if contact.planted {
                    self.planted_soles.push(contact.current_world);
                }
                st.contact = Some(contact);
            }
            next_states.push((spec.key, st));
        }
        for (k, st) in next_states {
            self.oscillators.insert(k, st);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn advance_phase(
    mut st: OscillatorState,
    spec: &OscillatorSpec,
    prev: &[OscillatorState],
    prev_swing: &[bool],
    env: &StepEnv<'_>,
    freq_hz: f32,
    froude: f32,
    dt: f32,
) -> OscillatorState {
    if let Some(p) = env.explicit_drive {
        st.phase = wrap_unit(p + spec.initial_phase + st.learned_offset);
    } else if env.active_amp > 0.01 && dt > 0.0 {
        let mut dphi = freq_hz * dt;
        for c in &spec.couplings {
            if let Some(nb) = prev.get(c.neighbor) {
                let err = wrap_signed(nb.phase - st.phase - (c.preferred_offset + st.learned_offset));
                dphi += c.gain * err * dt;
            }
        }
        let mut candidate = st.phase + dphi.max(0.0);
        if st.phase < env.duty && candidate >= env.duty && froude < 0.75 {
            let blocked = spec.couplings.iter().any(|c| {
                c.inhibit_simultaneous_swing
                    && prev_swing.get(c.neighbor).copied().unwrap_or(false)
            });
            let overstretched = st.contact.is_some_and(|ct| ct.slip > 1.2);
            if blocked && !overstretched {
                candidate = (env.duty - 1e-3).max(st.phase);
            }
        }
        st.phase = wrap_unit(candidate);
    }
    st
}

fn update_foot_contact(
    st: &mut OscillatorState,
    spec: &OscillatorSpec,
    rest_sole: [f32; 3],
    prev_swing: &[bool],
    env: &StepEnv<'_>,
) -> FootContact {
    let ideal_world = ik::body_to_world(
        rest_sole,
        env.input.origin,
        env.scale,
        env.input.yaw_radians,
    );
    let ideal_ground = sample_terrain_height(
        env.terrain,
        ideal_world[0],
        env.base_ground_y,
        ideal_world[2],
        env.max_step_cells,
    );
    let ideal_planted = [ideal_world[0], ideal_ground, ideal_world[2]];
    let max_reach = (spec.reach_cells * env.scale).max(0.25);
    let stride_half = 0.5 * env.stride_cells * env.active_amp;

    let mut contact = st.contact.unwrap_or(FootContact {
        part: spec.part,
        planted_world: ideal_planted,
        swing_from_world: ideal_planted,
        current_world: ideal_planted,
        planted: true,
        slip: 0.0,
    });
    let stretch = horiz_dist(contact.planted_world, ideal_planted);
    contact.slip = stretch / max_reach;

    if env.active_amp <= 0.01 {
        contact.planted = true;
        if stretch > max_reach * 0.85 {
            contact.planted_world = ideal_planted;
        } else {
            contact.planted_world[1] = sample_terrain_height(
                env.terrain,
                contact.planted_world[0],
                env.base_ground_y,
                contact.planted_world[2],
                env.max_step_cells,
            );
        }
        contact.current_world = contact.planted_world;
        return contact;
    }

    if st.phase < env.duty && contact.slip <= 1.35 {
        if !contact.planted {
            contact.planted = true;
            contact.planted_world = [
                contact.current_world[0],
                sample_terrain_height(
                    env.terrain,
                    contact.current_world[0],
                    env.base_ground_y,
                    contact.current_world[2],
                    env.max_step_cells,
                ),
                contact.current_world[2],
            ];
        }
        if env.explicit_drive.is_some() {
            let stance_u = (st.phase / env.duty.max(1e-3)).clamp(0.0, 1.0);
            let offset = (0.5 - stance_u) * 2.0 * stride_half;
            let px = ideal_world[0] + env.forward_world[0] * offset;
            let pz = ideal_world[2] + env.forward_world[2] * offset;
            let py = sample_terrain_height(env.terrain, px, env.base_ground_y, pz, env.max_step_cells);
            contact.planted_world = [px, py, pz];
        }
        contact.current_world = contact.planted_world;
        return contact;
    }

    if contact.slip > 1.35 && st.phase < env.duty {
        st.phase = env.duty;
        let colliding = spec.couplings.iter().any(|c| {
            c.inhibit_simultaneous_swing && prev_swing.get(c.neighbor).copied().unwrap_or(false)
        });
        if colliding {
            st.learned_offset = (st.learned_offset + 0.025).clamp(-0.2, 0.2);
        }
    }
    swing_foot_contact(contact, st.phase, ideal_world, stride_half, env)
}

fn swing_foot_contact(
    mut contact: FootContact,
    phase: f32,
    ideal_world: [f32; 3],
    stride_half: f32,
    env: &StepEnv<'_>,
) -> FootContact {
    if contact.planted {
        contact.planted = false;
        contact.swing_from_world = contact.current_world;
    }
    let swing_u = ((phase - env.duty).max(0.0) / (1.0 - env.duty).max(1e-3)).clamp(0.0, 1.0);
    let smooth_u = swing_u * swing_u * (3.0 - 2.0 * swing_u);
    let tx = ideal_world[0] + env.forward_world[0] * stride_half;
    let tz = ideal_world[2] + env.forward_world[2] * stride_half;
    let ty = sample_terrain_height(env.terrain, tx, env.base_ground_y, tz, env.max_step_cells);
    let from = if env.explicit_drive.is_some() {
        let fx = ideal_world[0] - env.forward_world[0] * stride_half;
        let fz = ideal_world[2] - env.forward_world[2] * stride_half;
        let fy = sample_terrain_height(env.terrain, fx, env.base_ground_y, fz, env.max_step_cells);
        [fx, fy, fz]
    } else {
        contact.swing_from_world
    };
    let arc = (swing_u * std::f32::consts::PI).sin() * env.step_height * env.scale * env.active_amp;
    contact.current_world = [
        from[0] + (tx - from[0]) * smooth_u,
        from[1] + (ty - from[1]) * smooth_u + arc,
        from[2] + (tz - from[2]) * smooth_u,
    ];
    contact
}
