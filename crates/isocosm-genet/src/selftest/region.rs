use super::*;
use std::time::{Duration, Instant};

const REGION_SELFTEST_TIMEOUT: Duration = Duration::from_secs(90);

pub(crate) struct RegionSelftest {
    party: String,
    step: u8,
    started: Option<Instant>,
    asked: bool,
    done: bool,
}

impl RegionSelftest {
    pub(crate) fn from_env() -> Option<Self> {
        std::env::var("ISOCOSM_REGION_SELFTEST").ok()
            .map(|party| Self { party, step: 0, started: None, asked: false, done: false })
    }

    pub(crate) fn done(&self) -> bool {
        self.done
    }

    fn drive(&mut self, app: &mut App, ctx: &mut Ctx<'_>) {
        if self.done {
            return;
        }
        let started = *self.started.get_or_insert_with(Instant::now);
        assert!(started.elapsed() < REGION_SELFTEST_TIMEOUT,
            "region selftest saw no adventure projection; status={:?}", ctx.runner.state().status);
        if started.elapsed() < Duration::from_secs(2) {
            return;
        }
        if self.party == "picker" {
            self.pick(app, ctx);
            return;
        }
        if !self.asked {
            let id = isocosm_native::ADVENTURE;
            if !ctx.runner.state().vtt_projections.iter().any(|view| view.id == id) {
                return;
            }
            ctx.runner.update(|ui| ui.select_vtt_projection(id));
            self.asked = true;
            return;
        }
        if ctx.runner.state().vtt_selected_projection == isocosm_native::ADVENTURE {
            eprintln!("[isocosm] region selftest: GM adventure projection selected for {}", self.party);
            self.done = true;
            ctx.runner.update(|ui| ui.status = "GM adventure projection: places and polities".into());
        }
    }
}

impl RegionSelftest {
    fn pick(&mut self, app: &mut App, ctx: &mut Ctx<'_>) {
        let ui = ctx.runner.state();
        match self.step {
            0 => {
                let Some(index) = ui.native.quickstarts.iter().position(|q| q.name == "Mill Ford") else { return };
                ctx.runner.update(|ui| { ui.open_generator(); ui.request_quickstart(index); });
            },
            1 => {
                if ui.native.world.is_none() { return; }
                eprintln!("[isocosm] region selftest: {}", ui.status);
                assert!(ui.native.table.is_some() && !ui.map.tokens.is_empty(), "a founded world opened without its board");
                let token = ui.map.tokens[0].clone();
                let from = token.at;
                ctx.runner.update(|ui| {
                    ui.close_generator();
                    ui.mode = isocosm_views::EditMode::Play;
                    ui.centre_board();
                    ui.select_token(token.id);
                    ui.click_tile((from.0 + 1, from.1));
                });
            },
            2 => {
                let token = ui.map.tokens.first().expect("the moved person is still on the board");
                eprintln!("[isocosm] region selftest: {} at {:?}", ui.turn_name(token.id), token.at);
                ctx.runner.update(|ui| ui.save_requested = true);
            },
            _ => {
                eprintln!("[isocosm] region selftest: {}", ui.status);
                self.done = true;
                return;
            },
        }
        app.after_dispatch(ctx);
        self.step += 1;
    }
}

impl App {
    pub(crate) fn maybe_region_selftest(&mut self, ctx: &mut Ctx<'_>) {
        let Some(mut test) = self.region_selftest.take() else {
            return;
        };
        test.drive(self, ctx);
        self.region_selftest = Some(test);
    }
}
