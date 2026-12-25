use std::cell::RefCell;
use std::rc::Rc;

use isomere::host::{
    CaptureNames, CloseDisposition, CloseRequest, FocusedTextSlot, KeyPress, Product,
};
use isocosm_views::{BOARD_SCENE_LEAF_KEY, BoardProducer, LOOK_PREVIEW_LEAF_KEY, UiChild, UiState};

use crate::{App, Ctx, Logic, Runner};

pub(crate) const CAPTURE: CaptureNames = CaptureNames {
    directory_var: "ISOCOSM_CAPTURE_DIR",
    every_frame_var: "ISOCOSM_CAPTURE_EVERY_FRAME",
    file: "isocosm_capture.png",
    log_prefix: "isocosm",
};

pub(crate) struct Isocosm(pub(crate) Rc<RefCell<App>>);

impl Product for Isocosm {
    type State = UiState;
    type Logic = Logic;
    type View = UiChild;
    type Producer = Rc<RefCell<BoardProducer>>;

    const LOG_PREFIX: &'static str = "isocosm";
    const PUBLISHES_ERROR: bool = false;

    fn viewport_keys(&self, ctx: &Ctx<'_>, keys: &mut Vec<u64>) {
        ctx.runner.state().encounter_keys(keys);
        if self.0.borrow().scene_board.is_some() {
            keys.push(BOARD_SCENE_LEAF_KEY);
            keys.push(LOOK_PREVIEW_LEAF_KEY);
        }
    }

    fn producer(&self, ctx: &Ctx<'_>, key: u64) -> Option<Self::Producer> {
        let mut app = self.0.borrow_mut();
        if key != BOARD_SCENE_LEAF_KEY && key != LOOK_PREVIEW_LEAF_KEY {
            return app.family_scenes.producer(key, ctx.runner.state());
        }
        let board = app.scene_board.as_ref()?;
        Some(if key == LOOK_PREVIEW_LEAF_KEY {
            board.preview_producer()
        } else {
            board.producer()
        })
    }

    fn frame(&mut self, ctx: &mut Ctx<'_>) -> bool {
        let mut app = self.0.borrow_mut();
        let profile = app.profile;
        app.family_scenes.set_profile(profile);
        let moving = app.family_scenes.sync(ctx.runner.state());
        app.frame_tick(ctx) || moving
    }

    fn capture_ready(&self, _ctx: &Ctx<'_>) -> bool {
        let app=self.0.borrow();
        !app.selftests_pending() && !app.family_scenes.moving()
    }

    fn after_dispatch(&mut self, ctx: &mut Ctx<'_>) {
        self.0.borrow_mut().after_dispatch(ctx);
    }

    fn after_frame(&mut self, ctx: &mut Ctx<'_>) {
        let mut app = self.0.borrow_mut();
        app.drive_selftests(ctx);
        let board_visible = app.family_table.is_none() || ctx.runner.state().shows_table_board();
        if let Some(board) = app.scene_board.as_mut().filter(|_| board_visible) {
            board.report_ground(ctx);
        }
        let started = app.started;
        if let Some(receipt) = app.terrain_receipt.as_mut() {
            receipt.drive(ctx, started);
        }
    }

    fn after_wake(&mut self, ctx: &mut Ctx<'_>) {
        let mut app = self.0.borrow_mut();
        if app.net.is_none() {
            if app.family_table.is_some() || app.family_guest.is_some() {
                app.after_dispatch(ctx);
            }
            return;
        }
        app.pump_net(ctx);
        app.pump_sheets(ctx);
        app.pump_generators(ctx);
        app.pump_storylets(ctx);
        app.refresh_source_history(ctx);
        app.sync_native_choreography(ctx);
    }

    fn close_request(&mut self, _ctx: &mut Ctx<'_>, _request: CloseRequest) -> CloseDisposition {
        CloseDisposition::Exit
    }

    fn focused_text(runner: &Runner) -> Option<FocusedTextSlot<UiState>> {
        crate::hooks::focused_text(runner)
    }

    fn key(&mut self, runner: &mut Runner, press: &KeyPress) -> bool {
        crate::hooks::key_intercept(runner, press)
    }

    fn profiling(&self) -> bool {
        self.0.borrow().profile
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_capture_variables_are_the_ones_every_receipt_was_taken_with() {
        assert_eq!(CAPTURE.directory_var, "ISOCOSM_CAPTURE_DIR");
        assert_eq!(CAPTURE.every_frame_var, "ISOCOSM_CAPTURE_EVERY_FRAME");
    }

    #[test]
    fn the_capture_file_and_prefix_are_unchanged() {
        assert_eq!(CAPTURE.file, "isocosm_capture.png");
        assert_eq!(CAPTURE.log_prefix, "isocosm");
        assert_eq!(Isocosm::LOG_PREFIX, CAPTURE.log_prefix);
    }
}
