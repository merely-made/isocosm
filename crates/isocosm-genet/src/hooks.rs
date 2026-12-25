use std::cell::RefCell;
use std::rc::Rc;

use cambium_genet_winit_host::{HostWake, HostWindow, Init, Key, KeyPress, NamedKey};

use isocosm_views::{BoardKey, NamedPress, Press};

use super::*;

mod text;

pub(crate) use text::focused_text;
use text::{Lane, focused_lane};

fn plain_char(press: &KeyPress, want: &str) -> bool {
    matches!(&press.key, Key::Character(c) if c == want) && !press.modifiers.ctrl
}

fn named(press: &KeyPress, want: NamedKey) -> bool {
    matches!(&press.key, Key::Named(k) if *k == want)
}

pub(crate) fn key_intercept(runner: &mut Runner, press: &KeyPress) -> bool {
    if runner.state().picking_target() && named(press, NamedKey::Escape) {
        runner.update(|ui| ui.cancel_action_pick());
        return true;
    }
    if runner.state().context_menu.is_some() && named(press, NamedKey::Escape) {
        runner.update(|ui| ui.close_context_menu());
        return true;
    }
    if let Some((_, lane)) = focused_lane(runner) {
        if named(press, NamedKey::Escape) {
            match lane {
                Lane::Command => runner.update(|ui| ui.command_cancel()),
                Lane::Whisper => runner.update(|ui| ui.compose_cancel()),
                Lane::Search => runner.update(|ui| ui.compendium_escape()),
                Lane::CharacterName | Lane::CharacterOwner => {
                    runner.update(|ui| ui.close_character())
                },
                Lane::VttPayload | Lane::StartName | Lane::Field(_) => {},
                Lane::MapName => runner.update(|ui| {
                    ui.map_key("escape", false);
                }),
            }
            return true;
        }
        if named(press, NamedKey::Enter) {
            match lane {
                Lane::Command => runner.update(|ui| ui.command_submit()),
                Lane::Whisper => runner.update(|ui| ui.compose_send()),
                Lane::Search => {},
                Lane::CharacterName | Lane::CharacterOwner => {
                    runner.update(|ui| ui.create_character())
                },
                Lane::VttPayload => {},
                Lane::MapName => runner.update(|ui| ui.map_name_entered()),
                Lane::StartName => runner.update(|ui| ui.create_campaign()),
                Lane::Field(key) => runner.update(|ui| ui.field_entered(&key)),
            }
            return true;
        }
        return false;
    }
    if runner.state().compendium_open {
        if named(press, NamedKey::Escape) {
            runner.update(|ui| ui.compendium_escape());
        }
        return true;
    }
    if runner.state().character_open {
        if named(press, NamedKey::Escape) {
            runner.update(|ui| ui.close_character());
        }
        return true;
    }
    if runner.state().look_open {
        if named(press, NamedKey::Escape) {
            runner.update(|ui| ui.cancel_look());
        }
        return true;
    }
    if runner.state().start.is_some() {
        return false;
    }
    if runner.state().table_map_shown() {
        let command = press.modifiers.ctrl || press.modifiers.meta;
        let key = match &press.key {
            Key::Character(character) => character.to_string(),
            Key::Named(NamedKey::ArrowLeft) => "left".into(),
            Key::Named(NamedKey::ArrowRight) => "right".into(),
            Key::Named(NamedKey::ArrowUp) => "up".into(),
            Key::Named(NamedKey::ArrowDown) => "down".into(),
            Key::Named(NamedKey::Escape) => "escape".into(),
            _ => return false,
        };
        let mut taken = false;
        runner.update(|ui| taken = ui.map_key(&key, command));
        return taken;
    }
    let Some(claimed) = board_press(press) else {
        return false;
    };
    let Some(command) = isocosm_views::KEYMAP.command(&claimed).copied() else {
        return false;
    };
    if !runner.state().vtt_projections.is_empty() {
        match command {
            BoardKey::Pan(dc, dr) => {
                runner.update(|ui| ui.pan_tiles(f32::from(dc), f32::from(dr)));
            },
            BoardKey::FogView | BoardKey::Focus => {},
            _ => runner.update(|ui| {
                ui.status = "legacy board actions are unavailable; use an action shown by the VTT projection".into();
            }),
        }
        return true;
    }
    match command {
        BoardKey::Command => runner.update(|ui| ui.start_command()),
        BoardKey::Whisper => runner.update(|ui| ui.start_compose()),
        BoardKey::Face => runner.update(|ui| ui.rotate_selected()),
        BoardKey::FogView => runner.update(|ui| ui.cycle_viewer()),
        BoardKey::Focus => runner.update(|ui| ui.cycle_focus_elevation()),
        BoardKey::EndTurn => runner.update(|ui| ui.end_turn()),
        BoardKey::Undo => runner.update(|ui| ui.undo()),
        BoardKey::Redo => runner.update(|ui| ui.redo()),
        BoardKey::Pan(dc, dr) => runner.update(|ui| ui.pan_tiles(f32::from(dc), f32::from(dr))),
    }
    true
}

fn board_press(press: &KeyPress) -> Option<Press> {
    match &press.key {
        Key::Character(character) if press.modifiers.ctrl => Some(Press::ctrl(character)),
        Key::Character(character) => Some(Press::plain(character)),
        Key::Named(NamedKey::Enter) => Some(Press::Named(NamedPress::Enter)),
        Key::Named(NamedKey::ArrowLeft) => Some(Press::Named(NamedPress::ArrowLeft)),
        Key::Named(NamedKey::ArrowRight) => Some(Press::Named(NamedPress::ArrowRight)),
        Key::Named(NamedKey::ArrowUp) => Some(Press::Named(NamedPress::ArrowUp)),
        Key::Named(NamedKey::ArrowDown) => Some(Press::Named(NamedPress::ArrowDown)),
        _ => None,
    }
}

pub(crate) fn init(
    app: &Rc<RefCell<App>>,
    window: &dyn HostWindow,
    commands: &cambium_genet_winit_host::WindowCommands,
    wake: &HostWake,
) -> Init<UiState, Logic> {
    let mut app = app.borrow_mut();
    app.family_wake = Some(wake.clone());
    let mut map = match std::env::var("ISOCOSM_SYNTH") {
        Ok(v) => {
            let n = v
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|&n| n > 1)
                .unwrap_or(30);
            synth_map(n, n)
        },
        Err(_) => demo_map(),
    };
    if app.terrain_receipt.is_some() {
        for row in 0..map.ground.height() {
            for col in 0..map.ground.width() {
                map.elevation.set(col, row, ((col / 6 + row / 9) % 8) as u8);
            }
        }
    }
    let can_restore = matches!(app.net_intent.as_ref(), None | Some(NetIntent::Host));
    let mut restore_status = None;
    let mut restored_public = None;
    let family_ledger = app.campaign_arg.as_deref().filter(|_| can_restore).map(crate::boot::family_path);
    let has_family_ledger = family_ledger.as_ref().is_some_and(|path| path.exists());
    if can_restore {
        if let Some(name) = app.campaign_arg.take() {
            match CampaignRepository::open(campaign_path(&name))
                .and_then(|repository| repository.load_checkpoint())
            {
                Ok(Some(checkpoint)) => {
                    app.campaign = checkpoint.private;
                    app.journal = checkpoint.public.journal.clone();
                    app.history = checkpoint.history;
                    app.history_origin = checkpoint.history_origin;
                    app.source_history_len = None;
                    app.source_history_attached = false;
                    restored_public = Some(checkpoint.public);
                    restore_status = Some(format!("restored campaign {name}"));
                },
                Ok(None) if has_family_ledger => {},
                Ok(None) => restore_status = Some(format!("campaign {name} has no checkpoint")),
                Err(error) => restore_status = Some(format!("campaign restore failed: {error}")),
            }
        }
    }
    let mut ui = UiState::new(map);
    ui.native.quickstarts = crate::quickstart::choices(&app.generator_catalog);
    if let Some(snapshot) = restored_public {
        ui.apply_snapshot(snapshot);
    }
    if has_family_ledger || (ui.native.world.is_some() && ui.native.table.is_some()) {
        match family_table::FamilyTable::open(
            ui.native.world.as_ref(),
            ui.native.table.as_ref(),
            family_ledger.as_deref(),
        ) {
            Ok(mut table) => match table.projections() {
                Ok(projections) => {
                    if let Some(file) = &family_ledger {
                        ui.name_campaign(crate::start::campaign_name(file));
                    }
                    ui.set_vtt_projections(projections);
                    ui.net_mode = NetMode::Remote;
                    app.family_table = Some(table);
                    ui.status = "Native table ready".into();
                },
                Err(error) => ui.status = format!("family projections unavailable: {error}"),
            },
            Err(error) => ui.status = format!("family table unavailable: {error}"),
        }
    }
    if app.wants_start(&ui) {
        app.offer_start(&mut ui);
    }
    ui.generator_choices = app.generator_catalog.choices();
    for diagnostic in app.generator_catalog.diagnostics() {
        eprintln!("[isocosm] content pack: {diagnostic}");
    }
    if let Some(status) = restore_status {
        ui.status = status;
    }
    ui.camera = (420.0, 140.0);
    let (width, height) = window.inner_size();
    let device = window.scale_factor() as f32;
    let available = (width as f32 / device, height as f32 / device);
    let zoom = cambium_genet_winit_host::fit_zoom(WINDOW_DESIGN_SIZE, available);
    let (logical_w, logical_h) = (available.0 / zoom, available.1 / zoom);
    ui.viewport = board_viewport((logical_w, logical_h), Some(window), zoom);
    app.last_viewport = ui.viewport;
    if app.terrain_receipt.is_some() {
        let centre = (
            ui.map.ground.width() as i32 / 2,
            ui.map.ground.height() as i32 / 2,
        );
        let (x, y) = ui.geo.tile_to_screen(centre, 0);
        ui.camera = (ui.viewport.0 / 2.0 - x, ui.viewport.1 / 2.0 - y);
    }
    ui.set_pixel_grid((device, zoom));
    let ids: Vec<_> = ui.map.tokens.iter().map(|t| t.id).collect();
    for id in ids {
        ui.turns.add(id);
    }
    let initial_snapshot = app.snapshot_of(&ui);
    if can_restore {
        app.ensure_history_origin(&initial_snapshot);
    }
    if let Some(origin) = app.history_origin.clone() {
        ui.set_overmap_source_history(Some(isonetry::GameSourceHistory::new(
            origin,
            app.history.clone(),
        )));
        app.source_history_len = Some(app.history.len());
        app.source_history_attached = true;
    }

    crate::peer_session::start(&mut app, &mut ui);
    app.started = Some(Instant::now());
    if let Some(v) = app.viewer_arg.take() {
        ui.viewer = Some(v);
        ui.recompute_fog();
    }
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    ui.reseed(seed);

    let system = srd_5e();
    ui.sheet_schema = schema_of(&system);
    ui.bestiary = bestiary_of();
    ui.emotes = app.pack_emotes.clone();
    ui.appearance = app.pack_appearance.clone();
    ui.spells = spells_of();
    ui.items = items_of();
    app.system = Some(system);
    app.show_table_board(&mut ui);
    if app.family_table.is_none() && !ui.invited_table && ui.start.is_none() && scene_board::enabled() {
        ui.scene_board = true;
        let board = scene_board::SceneBoard::new(&mut ui);
        ui.board_pick = Some(board.pick());
        app.scene_board = Some(board);
    }

    Init {
        state: ui,
        logic: Box::new({
            let commands = commands.clone();
            move |ui| isomere::host::game_window("I", "Isocosm", &commands, board_root(ui))
        }),
        sheet: app.sheet.clone(),
        fonts: Vec::new(),
        images: Vec::new(),
    }
}

impl App {
    fn sync_viewport(&mut self, ctx: &mut Ctx<'_>) {
        let viewport = board_viewport(ctx.logical_size, ctx.window, ctx.ui_zoom);
        if self.last_viewport == viewport {
            return;
        }
        self.last_viewport = viewport;
        ctx.runner.update(|ui| ui.viewport = viewport);
    }

    fn sync_board_scale(&mut self, ctx: &mut Ctx<'_>) {
        let device = ctx
            .window
            .map_or(1.0, |window| window.scale_factor() as f32);
        let grid = (device, ctx.ui_zoom);
        if ctx.runner.state().pixel_grid == grid {
            return;
        }
        ctx.runner.update(|ui| ui.set_pixel_grid(grid));
    }

    fn sync_overmap_leaf(&mut self, ctx: &mut Ctx<'_>) {
        if ctx.runner.state().overmap_open {
            match isocosm_views::overmap_swatch(ctx.runner.state()) {
                Some(mut swatch) => {
                    self.sync_atlas_labels(&mut swatch);
                    if self.last_overmap_swatch.as_ref() != Some(&swatch) {
                        ctx.leaves.insert(
                            isocosm_views::OVERMAP_LEAF_KEY,
                            Box::new(swatch.paint_leaf(overmap_node_color)),
                        );
                        self.last_overmap_swatch = Some(swatch);
                    }
                },
                None => {
                    ctx.leaves.remove(&isocosm_views::OVERMAP_LEAF_KEY);
                    self.last_overmap_swatch = None;
                },
            }
        } else if self.last_overmap_swatch.is_some() {
            ctx.leaves.remove(&isocosm_views::OVERMAP_LEAF_KEY);
            self.last_overmap_swatch = None;
        }
    }

    fn sync_atlas_labels(
        &mut self,
        swatch: &mut cambium::GraphCanvasSwatch<String, isocosm_views::OvermapNodeKind>,
    ) {
        let Some(atlas) = swatch.atlas.as_mut() else {
            return;
        };
        let color = sprigging::ColorF::new(0.92, 0.94, 0.98, 1.0);
        self.atlas_label_cache.retain(|key, _| {
            swatch
                .graph
                .nodes
                .iter()
                .any(|node| key == &format!("{}\u{1f}{}", node.id, node.label))
        });
        let mut callouts = Vec::new();
        for node in &swatch.graph.nodes {
            let cache_key = format!("{}\u{1f}{}", node.id, node.label);
            let callout = self.atlas_label_cache.entry(cache_key).or_insert_with(|| {
                atlas_labels::atlas_label_from_default_host_font(
                    node.id.clone(),
                    &node.label,
                    11.0,
                    sceno::Vec2::new(7.0, -6.0),
                    color,
                )
            });
            callouts.push(callout.clone());
        }
        atlas.callouts = callouts;
    }

    fn drive_beats(&mut self, ctx: &mut Ctx<'_>) -> bool {
        if ctx.runner.state().beats.is_empty() {
            self.beat_until = None;
            return false;
        }
        match self.beat_until {
            Some(until) if Instant::now() >= until => {
                self.beat_until = None;
                ctx.runner.update(|ui| ui.clear_beats());
                false
            },
            Some(_) => true,
            None => {
                self.beat_until = Some(Instant::now() + BEAT_HOLD);
                true
            },
        }
    }

    pub(crate) fn selftests_pending(&self) -> bool {
        self.terrain_receipt
            .as_ref()
            .is_some_and(|receipt| !receipt.done())
            || (self.travel_selftest && !self.travel_fired)
            || (self.cmd_selftest && !self.cmd_fired)
            || (self.watchtower_selftest && !self.watchtower_fired)
            || (self.convince_selftest && !self.convince_fired)
            || (self.storylet_selftest && !self.storylet_fired)
            || (self.overmap_selftest && !self.overmap_fired)
            || (self.compendium_selftest && !self.compendium_fired)
            || (self.whisper_selftest && !self.whisper_fired)
            || (self.turns_selftest && !self.turns_fired)
            || self.family_selftest.as_ref().is_some_and(|test| !test.done())
            || self.magic_selftest.as_ref().is_some_and(|test| !test.done())
            || self.region_selftest.as_ref().is_some_and(|test| !test.done())
            || self.look_selftest.as_ref().is_some_and(|test| !test.done())
            || self.pathfinder_selftest.as_ref().is_some_and(|test| !test.done())
            || self.ars_selftest.as_ref().is_some_and(|test| !test.done())
            || (self.select_selftest && !self.select_fired)
            || (self.overlay_selftest.is_some() && !self.overlay_fired)
            || (self.net.is_some() && self.net_selftest && !self.selftest_fired)
            || (self.combat_selftest && !(self.combat_swings == 0 && self.combat_emoted))
    }

    pub(crate) fn drive_selftests(&mut self, ctx: &mut Ctx<'_>) {
        self.maybe_combat_selftest(ctx);
        self.maybe_travel_selftest(ctx);
        self.maybe_cmd_selftest(ctx);
        self.maybe_watchtower_selftest(ctx);
        self.maybe_convince_selftest(ctx);
        self.maybe_storylet_selftest(ctx);
        self.maybe_overmap_selftest(ctx);
        self.maybe_compendium_selftest(ctx);
        self.maybe_whisper_selftest(ctx);
        self.maybe_turns_selftest(ctx);
        self.maybe_select_selftest(ctx);
        self.maybe_overlay_selftest(ctx);
        self.maybe_family_selftest(ctx);
        self.maybe_magic_selftest(ctx);
        self.maybe_region_selftest(ctx);
        if let Some(mut test) = self.look_selftest.take() {
            test.drive(ctx);
            self.look_selftest = Some(test);
        }
        self.maybe_pathfinder_selftest(ctx);
        self.maybe_ars_selftest(ctx);
        if self.net.is_some() {
            self.maybe_selftest(ctx);
        }
    }
}

impl App {
    pub(crate) fn frame_tick(&mut self, ctx: &mut Ctx<'_>) -> bool {
        if self.family_table.is_some() || ctx.runner.state().invited_table {
            if ctx.runner.state().shows_table_board() {
                self.sync_board_scale(ctx);
                self.sync_viewport(ctx);
                if let Some(mut board) = self.scene_board.take() {
                    board.sync(ctx);
                    self.scene_board = Some(board);
                }
            }
            return self.selftests_pending();
        }
        self.sync_board_scale(ctx);
        self.sync_viewport(ctx);
        let atlas_moving = self.drive_atlas_motion(ctx);
        self.sync_overmap_leaf(ctx);
        self.pump_native_scene(ctx);
        if let Some(mut board) = self.scene_board.take() {
            board.sync(ctx);
            self.scene_board = Some(board);
        }
        let selftests_pending = self.selftests_pending();
        let beating = self.drive_beats(ctx);
        beating || selftests_pending || atlas_moving
    }
}
