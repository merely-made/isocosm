use super::*;

impl App {
    pub(crate) fn maybe_turns_selftest(&mut self, ctx: &mut Ctx<'_>) {
        if !self.turns_selftest || self.turns_fired {
            return;
        }
        if !self
            .started
            .is_some_and(|started| started.elapsed() > Duration::from_secs(2))
        {
            return;
        }

        let trigger = {
            let dom = ctx.runner.dom();
            let dom = dom.borrow();
            dom.all_with_class(dom.document(), "disclosure-trigger")
                .into_iter()
                .next()
        };
        let Some((x, y, width, height)) = trigger.and_then(|node| ctx.painted_rect(node)) else {
            eprintln!("[isocosm] turns selftest: disclosure trigger has no painted box");
            self.turns_fired = true;
            return;
        };
        let (x, y) = (x + width / 2.0, y + height / 2.0);
        ctx.pointer.push(HostPointer::Moved(x, y));
        ctx.pointer.push(HostPointer::Press(x, y));
        ctx.pointer.push(HostPointer::Release(x, y));
        self.turns_fired = true;
        eprintln!("[isocosm] turns selftest: clicked disclosure trigger at ({x:.1}, {y:.1})");
    }

    pub(crate) fn maybe_cmd_selftest(&mut self, ctx: &mut Ctx<'_>) {
        if !self.cmd_selftest || self.cmd_fired {
            return;
        }
        if !self
            .started
            .is_some_and(|t| t.elapsed() > Duration::from_secs(2))
        {
            return;
        }
        self.cmd_fired = true;
        let before = Some(&*ctx.runner)
            .map(|r| r.state().map.tokens.len())
            .unwrap_or(0);

        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.spawn_query("gobl"));
        }
        self.pump_sheets(ctx);

        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.find_query("sword"));
            eprintln!(
                "[isocosm] cmd selftest: find 'sword' -> {} results, first: {:?}",
                runner.state().command_results.len(),
                runner.state().command_results.first(),
            );
        }

        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| {
                ui.choose_generator(
                    "cmd-selftest".to_owned(),
                    "isocosm.cmd-selftest/v1".to_owned(),
                    "What should I prepare for the next scene?".to_owned(),
                )
            });
        }
        self.pump_generators(ctx);
        self.pump_generators(ctx);
        eprintln!(
            "[isocosm] cmd selftest: receipt selection = {:?}",
            self.last_generator_selection
                .as_ref()
                .map(|selection| (selection.candidate_id(), selection.receipt()))
        );
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.discard_generation_preview());
        }

        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.start_generator("npc"));
        }
        self.pump_generators(ctx);
        let previewed = Some(&*ctx.runner).and_then(|r| r.state().generator_preview.clone());
        eprintln!("[isocosm] cmd selftest: gen npc preview = {previewed:?}");
        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.commit_generation_preview());
        }
        self.pump_generators(ctx);
        self.pump_sheets(ctx);

        {
            let runner = &*ctx.runner;
            let ui = runner.state();
            let newest = ui.map.tokens.last();
            eprintln!(
                "[isocosm] cmd selftest: tokens {} -> {} | newest {:?} sheet name {:?} hp {:?} | status: {}",
                before,
                ui.map.tokens.len(),
                newest.map(|t| (t.id.0, t.sprite.clone(), t.at)),
                newest
                    .and_then(|t| ui.map.sheet(t.id))
                    .and_then(|s| s.text("name").map(str::to_owned)),
                newest
                    .and_then(|t| ui.map.sheet(t.id))
                    .and_then(|s| s.int("hp_current")),
                ui.status,
            );
        }
    }

    pub(crate) fn maybe_compendium_selftest(&mut self, ctx: &mut Ctx<'_>) {
        if !self.compendium_selftest || self.compendium_fired {
            return;
        }
        if !self
            .started
            .is_some_and(|t| t.elapsed() > Duration::from_secs(2))
        {
            return;
        }
        self.compendium_fired = true;

        {
            let runner = &mut *ctx.runner;
            runner.update(|ui| ui.open_compendium());
        }
        let seam = hooks::focused_text(&*ctx.runner).is_some();
        let lane = caret_lane(&*ctx.runner);
        let (before, _) = compendium_index(&*ctx.runner);

        {
            let runner = &mut *ctx.runner;
            type_text(runner, "gob");
        }

        let (rows, first) = compendium_index(&*ctx.runner);
        let query = ctx.runner.state().compendium_search.text().to_owned();
        eprintln!(
            "[isocosm] compendium selftest: caret in {lane:?} (host seam sees it: {seam}) | \
             typed {query:?} | index {before} -> {rows} rows | first row {first:?}"
        );
    }

    pub(crate) fn maybe_whisper_selftest(&mut self, ctx: &mut Ctx<'_>) {
        if !self.whisper_selftest || self.whisper_fired {
            return;
        }
        if !self
            .started
            .is_some_and(|t| t.elapsed() > Duration::from_secs(2))
        {
            return;
        }
        self.whisper_fired = true;

        const DRAFT: &str = "meet me at the gate";
        {
            let runner = &mut *ctx.runner;
            deliver_key(runner, &KeyPress::new(Key::Character("w".to_owned())));
        }
        let opened = ctx.runner.state().composing;
        let seam = hooks::focused_text(&*ctx.runner).is_some();
        let lane = caret_lane(&*ctx.runner);

        {
            let runner = &mut *ctx.runner;
            type_text(runner, DRAFT);
        }

        let (logical_w, logical_h) = ctx.logical_size;
        let zoom = ctx.ui_zoom;
        let runner = &*ctx.runner;
        let ui = runner.state();
        eprintln!(
            "[isocosm] whisper selftest: layout {logical_w:.1}x{logical_h:.1} at zoom \
             {zoom:.4} (device scale {:.2}, board scale {:.5}, pixel grid {}) | \
             `w` opened the lane: {opened} | caret in {lane:?} \
             (host seam sees it: {seam}) at byte {} of {} | draft {:?} | to {:?} | \
             unsent (messages {}, outbox {}) | status: {}",
            ui.pixel_grid.0,
            ui.board_scale,
            if ui.integer_pixel_rounding {
                "on"
            } else {
                "off"
            },
            ui.whisper_draft.caret(),
            ui.whisper_draft.text().len(),
            ui.whisper_draft.text(),
            ui.whisper_target,
            ui.messages.len(),
            ui.whisper_outbox.len(),
            ui.status,
        );
    }
}
