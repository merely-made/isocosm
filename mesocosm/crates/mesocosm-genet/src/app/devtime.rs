use super::Host;
use crate::input;

const DEV_SPEED_LADDER: [(f64, &str); 5] = [
    (0.25, "1/4"),
    (0.5, "1/2"),
    (1.0, "1"),
    (2.0, "2"),
    (4.0, "4"),
];

pub(super) const DEV_SPEED_DEFAULT_IDX: usize = 2;

impl Host {
    pub(super) fn try_camera_key(&mut self, key: &winit::keyboard::Key) -> bool {
        if let winit::keyboard::Key::Character(c) = key {
            if c.eq_ignore_ascii_case(crate::input::VIEW_KEY) {
                self.view = self.view.next();
                return true;
            }
            if c.eq_ignore_ascii_case("o") {
                if self.config.slab_half_height > crate::section::SLAB_HALF_HEIGHT * 2.0 {
                    self.config.slab_half_height = crate::section::SLAB_HALF_HEIGHT;
                    self.pan = crate::section::Pan::default();
                } else if let Some(scene) = &self.scene {
                    if !self.config.camera.is_surface() {
                        self.config.camera = crate::section::CameraMode::default();
                    }
                    let v = &scene.window;
                    let mid = [0, 1].map(|k| (v.min[k] + v.max[k]) / 2);
                    let at = v.to_ground([
                        mid[0],
                        v.surface(mid[0], mid[1]).unwrap_or(v.datum) + 1,
                        mid[1],
                    ]);
                    let followed = self.follow_at();
                    let delta = [0, 1, 2].map(|i| (at[i] - followed[i]) as f32);
                    let [right, up, _] = self.config.camera.basis();
                    self.pan = crate::section::Pan {
                        x: (0..3).map(|i| delta[i] * right[i]).sum(),
                        y: if v.chart.is_some() {
                            (delta[0]*up[0]+delta[2]*up[2])/up[0].hypot(up[2])
                        } else {(0..3).map(|i| delta[i] * up[i]).sum()},
                    };
                    self.config.slab_half_height =
                        ((v.max[0] - v.min[0]).max(v.max[1] - v.min[1]) as f32 * 0.8)
                            .clamp(8.0, 2048.0);
                }
                return true;
            }
            let factor = match c.as_str() {
                "+" | "=" => Some(0.5),
                "-" | "_" => Some(2.0),
                _ => None,
            };
            if let Some(factor) = factor {
                self.config.slab_half_height =
                    (crate::section::half_height_or_default(self.config.slab_half_height) * factor)
                        .clamp(8.0, 2048.0);
                return true;
            }
        }
        if matches!(key, winit::keyboard::Key::Character(c) if c.eq_ignore_ascii_case("c")) {
            self.config.camera = if self.config.camera.is_surface() {
                crate::section::CameraMode::Oblique
            } else {
                crate::section::CameraMode::default()
            };
            return true;
        }
        let backwards = match key {
            winit::keyboard::Key::Character(c) if matches!(c.as_str(), "z" | "Z") => true,
            winit::keyboard::Key::Character(c) if matches!(c.as_str(), "v" | "V") => false,
            _ => return false,
        };
        if !self.config.camera.is_terrarium() && !self.config.camera.is_surface() {
            return true;
        }
        self.config.camera = self.config.camera.quarter_turn(backwards);
        true
    }

    pub(super) fn dev_paced_elapsed(&self, elapsed_us: u64) -> u64 {
        if !self.config.dev {
            elapsed_us
        } else if self.dev_paused {
            0
        } else {
            let (multiplier, _) = DEV_SPEED_LADDER[self.dev_speed_idx];
            ((elapsed_us as f64) * multiplier) as u64
        }
    }

    pub(super) fn try_dev_key(&mut self, key: &winit::keyboard::Key) -> bool {
        if !self.config.dev {
            return false;
        }
        let Some(action) = input::dev_key(key) else {
            return false;
        };
        match action {
            input::DevKey::TogglePause => self.dev_paused = !self.dev_paused,
            input::DevKey::Step => self.dev_step(1),
            input::DevKey::StepN => self.dev_step(super::DEV_STEP_N),
            input::DevKey::SlowDown => self.dev_speed_idx = self.dev_speed_idx.saturating_sub(1),
            input::DevKey::SpeedUp => {
                self.dev_speed_idx = (self.dev_speed_idx + 1).min(DEV_SPEED_LADDER.len() - 1);
            },
            input::DevKey::FollowNext | input::DevKey::FollowBack | input::DevKey::FollowSelf => {
                self.follow_key(action)
            },
            action if action.changes_the_world() => self.press_world(key),
            _ => {},
        }
        true
    }

    fn dev_step(&mut self, n: u64) {
        let taken = self.runtime.step(n);
        self.steps += taken;
        self.dev_manual_steps += taken;
    }

    pub(super) fn dev_reading(
        &self,
        sim: &cosmograph::simulation::Simulation,
        inspection: Option<mesocosm_views::PartInspection>,
    ) -> Option<mesocosm_views::Dev> {
        if !self.config.dev {
            return None;
        }
        let (follow, lost) = self.follow_reading(sim);
        Some(mesocosm_views::Dev {
            running: !self.dev_paused,
            speed: DEV_SPEED_LADDER[self.dev_speed_idx].1,
            tick: sim.state().tick,
            manual_steps: self.dev_manual_steps,
            follow,
            lost,
            inspection,
        })
    }
}
