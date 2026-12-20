use std::cell::RefCell;
use std::rc::Rc;

use isocosm_views::{
    BoardBodyQuality, BoardHandle, BoardHybridStats, BoardProducer, BoardSource, BoardView,
    GroundCost, ResidencySettings, ScenePick, UiState,
};

use crate::Ctx;

pub(crate) fn enabled() -> bool {
    std::env::var_os("ISOCOSM_SCENE_BOARD").is_some()
}

pub(crate) struct SceneBoard {
    view: BoardHandle,
    producer: Rc<RefCell<BoardProducer>>,
    scale: u32,
    reported: Option<String>,
    costed: Option<GroundCost>,
    body_costed: Option<BoardHybridStats>,
    preferences: crate::terrain_preferences::Preferences,
    preview: (BoardHandle, Rc<RefCell<BoardProducer>>),
}

fn residency() -> ResidencySettings {
    let mut settings = ResidencySettings::default();
    let asked = std::env::var("ISOCOSM_SCENE_HEADROOM").ok();
    if let Some(layers) = asked.and_then(|value| value.trim().parse().ok()) {
        settings.headroom = layers;
        eprintln!("[isocosm] scene board headroom {layers} layers");
    }
    settings
}

fn body_quality_override() -> Option<BoardBodyQuality> {
    match std::env::var("ISOCOSM_SCENE_TOKEN_QUALITY").as_deref() {
        Ok("hybrid") => Some(BoardBodyQuality::Hybrid),
        Ok("live") => Some(BoardBodyQuality::Live),
        Err(std::env::VarError::NotPresent) => None,
        _ => {
            eprintln!("[isocosm] ISOCOSM_SCENE_TOKEN_QUALITY wants live or hybrid");
            None
        },
    }
}

impl SceneBoard {
    pub(crate) fn new(ui: &mut UiState) -> Self {
        let preferences = crate::terrain_preferences::Preferences::local(ui);
        if let Some(quality) = body_quality_override() {
            ui.scene_body_quality = quality;
        }
        let mut board = BoardView::new(ui.map.clone());
        board.sync(ui);
        let view = board.into_handle();
        let preview_view = BoardView::new(isocosm_core::MapDocument::new("look preview", 1, 1))
            .into_handle();
        let preview_producer = Rc::new(RefCell::new(BoardProducer::new(BoardSource::new(
            preview_view.clone(),
        ))));
        let mut source = BoardSource::new(view.clone()).with_residency(residency());
        source.set_body_quality(ui.scene_body_quality);
        Self {
            preview: (preview_view, preview_producer),
            view,
            producer: Rc::new(RefCell::new(BoardProducer::new(source))),
            scale: 1,
            reported: None,
            costed: None,
            body_costed: None,
            preferences,
        }
    }

    pub(crate) fn producer(&self) -> Rc<RefCell<BoardProducer>> {
        self.producer.clone()
    }

    pub(crate) fn preview_producer(&self) -> Rc<RefCell<BoardProducer>> {
        self.preview.1.clone()
    }

    pub(crate) fn pick(&self) -> ScenePick {
        ScenePick::new(self.producer.clone())
    }

    pub(crate) fn report_ground(&mut self, ctx: &mut Ctx<'_>) {
        let source = self.producer.borrow();
        if let Some(window) = ctx.window.filter(|_| source.source().hybrid_needs_frame()) {
            window.request_redraw();
        }
        let cost = source.source().ground_cost();
        if let Some(limit) = source.source().atlas_device_budget() {
            let omitted = cost.map_or(0, |cost| cost.residency.overflow);
            let current = &ctx.runner.state().terrain_settings;
            if current.device_budget != Some(limit) || current.omitted != omitted {
                ctx.runner
                    .update(|ui| ui.terrain_settings.report(limit, omitted));
                if let Some(window) = ctx.window {
                    window.request_redraw();
                }
            }
        }
        if std::env::var_os("ISOCOSM_PROFILE").is_none() {
            return;
        }
        if self.costed != cost {
            self.costed = cost;
            if let Some(cost) = cost {
                eprintln!("[isocosm] scene board ground: {}", cost.line());
            }
        }
        let body_cost = source
            .source()
            .hybrid_stats()
            .filter(|stats| *stats != BoardHybridStats::default());
        if self.body_costed != body_cost {
            self.body_costed = body_cost;
            if let Some(stats) = body_cost {
                eprintln!("[isocosm] scene board bodies: {stats:?}");
            }
        }
    }

    pub(crate) fn save_preferences(&mut self, ctx: &mut Ctx<'_>) {
        if let Err(error) = self.preferences.save_changed(ctx.runner.state()) {
            eprintln!("[isocosm] could not save terrain memory preference: {error}");
            ctx.runner.update(|ui| {
                ui.status = format!("Terrain memory applies this session; saving failed: {error}")
            });
        }
    }

    pub(crate) fn sync(&mut self, ctx: &mut Ctx<'_>) {
        self.save_preferences(ctx);
        let state = ctx.runner.state();
        {
            let mut producer = self.producer.borrow_mut();
            producer.source_mut().set_atlas_budget(state.terrain_settings.budget_bytes());
            producer.source_mut().set_body_quality(state.scene_body_quality);
        }
        self.view.borrow_mut().sync(state);
        let device = ctx
            .window
            .map_or(1.0, |window| window.scale_factor() as f32);
        let scale = (device * ctx.ui_zoom).round().max(1.0) as u32;
        let state = ctx.runner.state();
        if state.character_open || state.look_open {
            let (w, h) = isocosm_views::LOOK_PREVIEW_SIZE;
            self.preview.0.borrow_mut().sync_preview(state, (w as f32, h as f32));
        }
        if self.scale != scale {
            self.scale = scale;
            self.producer.borrow_mut().set_render_scale(scale);
            self.preview.1.borrow_mut().set_render_scale(scale);
            eprintln!(
                "[isocosm] scene board render scale {scale} (device {device}, zoom {})",
                ctx.ui_zoom
            );
        }
        let producer=self.producer.borrow();
        let error=producer.last_error().or_else(||producer.source().native_error()).map(str::to_owned);
        if self.reported != error {
            if let Some(why) = &error {
                eprintln!("[isocosm] scene board: {why}");
            }
            self.reported = error;
        }
    }
}
