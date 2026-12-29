use std::cell::RefCell;
use std::rc::Rc;

use isomere::host::{
    CaptureNames, CloseDisposition, CloseRequest, FocusedTextSlot, KeyPress, Product,
};
use isocosm_views::{MapProducer, UiChild, UiState};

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
    type Producer = Rc<RefCell<MapProducer>>;

    const LOG_PREFIX: &'static str = "isocosm";
    const PUBLISHES_ERROR: bool = false;

    fn viewport_keys(&self, ctx: &Ctx<'_>, keys: &mut Vec<u64>) {
        if !ctx.runner.state().editing_world() { ctx.runner.state().encounter_keys(keys); }
    }

    fn producer(&self, ctx: &Ctx<'_>, key: u64) -> Option<Self::Producer> {
        self.0.borrow_mut().family_scenes.producer(key, ctx.runner.state())
    }

    fn frame(&mut self, ctx: &mut Ctx<'_>) -> bool {
        let mut app = self.0.borrow_mut();
        app.sync_viewport(ctx);
        let changed = app.editor.present(ctx);
        if ctx.runner.state().editing_world() { return changed; }
        app.family_scenes.sync(ctx.runner.state());
        changed
    }

    fn after_dispatch(&mut self, ctx: &mut Ctx<'_>) {
        self.0.borrow_mut().after_dispatch(ctx);
    }

    fn after_frame(&mut self, _ctx: &mut Ctx<'_>) {}

    fn after_wake(&mut self, ctx: &mut Ctx<'_>) {
        let mut app = self.0.borrow_mut();
        let shown = app.family_table.is_some() || app.family_guest.is_some();
        if shown || app.devices.changed() {
            app.after_dispatch(ctx);
        }
    }

    fn close_request(&mut self, _ctx: &mut Ctx<'_>, _request: CloseRequest) -> CloseDisposition {
        let mut app = self.0.borrow_mut();
        app.family_table = None;
        app.devices.stop();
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
