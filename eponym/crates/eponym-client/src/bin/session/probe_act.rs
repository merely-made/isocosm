use std::time::Instant;

use isometer::core::PartId;
use eponym_play::timed_action::Direction;

use super::super::{CHARGE_INTERVAL, SessionApp};

const MOVE_STEPS: usize = 8;
const CHARGE_TICKS: usize = 4;

pub(super) fn act(state: &mut SessionApp, label: &str) -> bool {
    if let Some(value) = label.strip_prefix("overview-zoom ") {
        let Ok(half_height) = value.parse::<f32>() else { return false; };
        if !(2.0..=30.0).contains(&half_height) {
            return false;
        }
        state.model.borrow_mut().camera.half_height = half_height;
        return true;
    }
    let toward = match label {
        "move-forward" => Some([0, 0, 1]),
        "move-back" => Some([0, 0, -1]),
        "move-left" => Some([-1, 0, 0]),
        "move-right" => Some([1, 0, 0]),
        _ => None,
    };
    if let Some(toward) = toward {
        for _ in 0..MOVE_STEPS {
            state.move_played(toward);
        }
        return true;
    }
    let aim = match label {
        "aim-forward" => Some(Direction::Forward),
        "aim-back" => Some(Direction::Backward),
        "aim-left" => Some(Direction::Left),
        "aim-right" => Some(Direction::Right),
        _ => None,
    };
    if let Some(direction) = aim {
        state.prepare(direction);
        return true;
    }
    match label {
        "join-2" => state.join_limb(PartId(2)),
        "charge" => {
            state.begin_charge();
            for _ in 0..CHARGE_TICKS {
                state.last_charge = Instant::now() - CHARGE_INTERVAL;
                state.tick_charge();
            }
            state.charging = false;
        },
        "strike" => state.release(),
        "take" => state.take_dressing(),
        "rest" => state.rest(),
        "injure" => state.injure(),
        "revise-canon" => state.revise_canon(),
        "save" => state.save(),
        "minute" => state.minute_now(),
        "body-quality" => state.cycle_body_quality(),
        "view-overview" | "view-over-the-shoulder" | "view-first-person" => {
            let want = label.trim_start_matches("view-").replace('-', " ");
            while state.model.borrow().view.name() != want {
                state.cycle_view();
            }
        },
        "speed-1" | "speed-2" | "speed-4" | "speed-8" => {
            let factor = label.trim_start_matches("speed-").parse().unwrap_or(1);
            state.set_speed(cosmograph_host::drive::Speed::from_factor(factor).unwrap_or(cosmograph_host::drive::Speed::X1));
        },
        "load" => state.load(),
        _ => return false,
    }
    true
}
