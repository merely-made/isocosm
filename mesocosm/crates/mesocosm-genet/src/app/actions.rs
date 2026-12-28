use cambium_genet_winit_host::{Key, NamedKey};
use mesocosm_runtime::{Checkpoint, Occasion};

use super::Host;
use crate::input;

pub const PUMP_STEPS_PER_FRAME: u64 = 25;

#[derive(Clone, Copy, Debug)]
pub enum Pump {
    Demo { step: u64, until: u64 },
}

impl Host {
    pub(super) fn time_key(&mut self, key: &Key) -> bool {
        self.runtime.input_now();
        if self.runtime.passing_settings().is_some()
            && matches!(key, Key::Character(s) if s.as_str() == ";") {
            self.runtime.hold_play_speed(!self.runtime.play_speed_held());
            return true;
        }
        false
    }

    pub(super) fn press_key(&mut self, key: &Key) {
        if self.time_key(key) { return; }
        if self.try_continuation_key(key) { return; }
        if self.try_directing_key(key) { return; }
        if self.try_camera_key(key) || self.try_dev_key(key) {
            return;
        }
        if self.continuation_open() { return; }
        if self.move_board_cursor(key) { return; }
        self.press_world(key);
    }

    pub(super) fn input_context(&self) -> mesocosm_runtime::Context {
        mesocosm_runtime::Context { focus: self.follow, row: self.board_row, dev: self.config.dev }
    }

    pub(super) fn press_world(&mut self, key: &Key) {
        let Some(press) = input::lower(key) else { return };
        let context = self.input_context();
        if let Err(why) = self.runtime.press(&press, &context) {
            eprintln!("input: {why:?}");
        }
    }

    fn move_board_cursor(&mut self, key: &Key) -> bool {
        if !input::board_cursor(key) { return false; }
        let rows = match (self.runtime.review(), self.runtime.checkpoint()) {
            (Some(review), _) => review.offers.len(),
            (None, Some(Checkpoint { occasion: Occasion::Loss(_), heirs, .. })) if heirs.len() > 1 => heirs.len(),
            _ => return false,
        };
        self.board_row = (self.board_row + 1) % rows.max(1);
        true
    }

    pub(super) fn run_action(&mut self, label: &str) -> bool {
        if let Some(value) = label.trim().strip_prefix("zoom ") {
            if let Ok(half) = value.parse::<f32>() && half.is_finite() && (8.0..=2048.0).contains(&half) {
                self.config.slab_half_height=half;
                return true;
            }
            return false;
        }
        let (name, rest) = match label.trim().split_once(char::is_whitespace) {
            Some((name, rest)) => (name, rest.trim()),
            None => (label.trim(), ""),
        };
        if let Some(view) = name.strip_prefix("view-").and_then(isometer::View::parse) {
            self.view = view;
            return true;
        }
        if let Some(key) = key_named(name) {
            self.press_key(&key);
            self.note_outcomes();
            return true;
        }
        match name {
            "graft-preview" | "graft" if !rest.is_empty() =>
                self.graft_file(std::path::Path::new(rest), name == "graft"),
            "follow" => match rest.parse::<u64>() {
                Ok(id) => {
                    self.follow = Some(id);
                    self.follow_lost = None;
                    true
                },
                Err(_) => false,
            },
            "follow-nearest" => match self.nearest_neighbour() {
                Some(id) => {
                    self.follow = Some(id);
                    self.follow_lost = None;
                    self.events.push(format!("followed-nearest {id}"));
                    true
                },
                None => {
                    self.events
                        .push("follow-nearest: nobody else is alive here".to_string());
                    false
                },
            },
            "demo" => match rest.parse::<u64>() {
                Ok(until) => {
                    self.pump = (until > 0).then_some(Pump::Demo { step: 0, until });
                    true
                },
                Err(_) => false,
            },
            _ => false,
        }
    }

    fn nearest_neighbour(&self) -> Option<u64> {
        let scene = self.scene.as_ref()?;
        scene
            .bodies
            .iter()
            .find(|body| body.alive && Some(body.id) != scene.played)
            .map(|body| body.id)
    }

    pub(super) fn pump_frame(&mut self) {
        let Some(Pump::Demo { mut step, until }) = self.pump.take() else {
            return;
        };
        let end = (step + PUMP_STEPS_PER_FRAME).min(until);
        while step < end {
            crate::played::demo_step(&mut self.runtime, step);
            step += 1;
            self.steps += 1;
        }
        self.pump = if step >= until {
            self.events.push(format!("demo-finished {step} steps"));
            None
        } else {
            Some(Pump::Demo { step, until })
        };
        self.note_outcomes();
    }
}

pub(super) fn key_named(name: &str) -> Option<Key> {
    match name {
        "space" => Some(Key::Named(NamedKey::Space)),
        "enter" => Some(Key::Named(NamedKey::Enter)),
        "tab" => Some(Key::Named(NamedKey::Tab)),
        "up" => Some(Key::Named(NamedKey::ArrowUp)),
        "down" => Some(Key::Named(NamedKey::ArrowDown)),
        "left" => Some(Key::Named(NamedKey::ArrowLeft)),
        "right" => Some(Key::Named(NamedKey::ArrowRight)),
        "pageup" => Some(Key::Named(NamedKey::PageUp)),
        "pagedown" => Some(Key::Named(NamedKey::PageDown)),
        ";" | "e" | "q" | "s" | "t" | "r" | "z" | "v" | "y" | "c" | "p" | "." | "," | "[" | "]" | "n" | "b" | "m"
        | "x" | "f" | "k" | "g" | "i" | "j" | "l" | "u" | "w" | "o" | "+" | "-" | "=" | "a" | "d" | "h"
        | "1" | "2" | "3" | "4" | "9" | "0" => Some(Key::Character(name.into())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_documented_dev_key_is_an_act_name() {
        for name in ["p", ".", ",", "[", "]", "n", "b", "m", "x", "f", "k", "g"] {
            let key = key_named(name).expect("a documented dev key");
            assert!(input::dev_key(&key).is_some(), "{name}");
        }
        assert!(key_named("follow").is_none(), "a host action, not a key");
    }
}
