use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use cambium::GenetAppRunner;
use genet_livery::{
    Device, InteractionStates, LiveryLayout, StylePlane, StyleSet, TextSystem, ViewportSizes,
    emit_paint_list_with_text_system_scrolled_with_images, layout_with_text_system, resolve_styles,
};
use genet_scripted_dom::{NodeId, ScriptedDom};
use mesocosm_runtime::{Review, Trend};
use mesocosm_views::{Board, BoardChild};
use paint_list_api::{DeviceIntSize, PaintList as _};

use crate::chrome::{Chrome, Raster};

const WIDTH: u32 = 620;
const HEIGHT: u32 = 420;

type Runner = GenetAppRunner<Board, fn(&Board) -> BoardChild, BoardChild>;

pub fn board_of(
    review: &Review,
    proposed: &[mesocosm_runtime::Proposed],
    trend: &Trend,
    selected: usize,
) -> Board {
    let mut board = Board::of(
        review.tick,
        &review.lineage,
        review.program.as_deref(),
        trend,
    );
    if let Some(mind) = &review.leaning {
        board.facts.push(("its mind".into(), mesocosm_views::mind_words(mind)));
    }
    board.readings = mesocosm_views::evidence_words(&review.readings, &review.lineage);
    board.rows = review
        .offers
        .iter()
        .enumerate()
        .map(|(index, offer)| {
            let mut row = mesocosm_views::row_words_of(offer, index == selected, review.sheet.as_ref(), review.budget);
            if let (Some(had), Some(offered)) = (&review.leaning, &offer.leaning) {
                row.preview = mesocosm_views::mind_change_words(had, offered);
            }
            let mine = proposed.iter().filter(|p| p.offer == index);
            let authored: Vec<String> = mine.map(mesocosm_views::authored_words).collect();
            if !authored.is_empty() {
                row.source = format!("{}; {}", row.source, authored.join("; "));
            }
            row
        })
        .collect();
    board.commit = review
        .offers
        .get(selected)
        .and_then(mesocosm_views::commit_words);
    board
}

pub struct BoardChrome {
    runner: Runner,
    raster: Raster,
    text: TextSystem,
    style_set: StyleSet,
    device: Device,
    generation: u64,
    shown: Option<Board>,
}

impl BoardChrome {
    pub fn new(chrome: &Chrome) -> Self {
        let dom = Rc::new(RefCell::new(ScriptedDom::new()));
        let runner = Runner::new(
            dom,
            mesocosm_views::board_root as fn(&Board) -> BoardChild,
            Board::default(),
        );
        Self {
            runner,
            raster: Raster::new(chrome.device(), "board", WIDTH, HEIGHT),
            text: TextSystem::new(),
            style_set: StyleSet::cambium(&[mesocosm_views::board_css()]),
            device: Device::screen(WIDTH as f32, HEIGHT as f32),
            generation: 0,
            shown: None,
        }
    }

    pub fn refresh(
        &mut self,
        chrome: &Chrome,
        review: Option<&Review>,
        proposed: &[mesocosm_runtime::Proposed],
        trend: &Trend,
        selected: usize,
    ) {
        let board = review.map(|review| board_of(review, proposed, trend, selected));
        if self.shown == board {
            return;
        }
        if let Some(board) = &board {
            self.runner.update(|state| *state = board.clone());
            self.shown = board.clone().into();
            self.raster_panel(chrome);
        } else {
            self.shown = None;
        }
    }

    pub fn standing(&self) -> bool {
        self.shown.is_some()
    }

    pub fn probe(&self, frame: (u32, u32)) -> (cambium::DomHandle, [f32; 4], &'static str) {
        let (x, y, w, h) = Self::placement(frame);
        (self.runner.dom(), [x, y, w, h], mesocosm_views::board_css())
    }

    fn raster_panel(&mut self, chrome: &Chrome) {
        self.generation = self.generation.saturating_add(1);
        let dom = self.runner.dom();
        let dom = dom.borrow();
        let width = WIDTH as f32;
        let height = HEIGHT as f32;

        let styles = resolve_styles(
            &*dom,
            &self.style_set,
            &self.device,
            &InteractionStates::default(),
        );
        let Ok((styles, fragments)) = layout_with_text_system(
            &*dom,
            &styles,
            width,
            height,
            ViewportSizes::uniform(width, height),
            &mut self.text,
            &HashMap::new(),
        ) else {
            eprintln!("board: the panel did not lay out");
            return;
        };
        let list = self.emit(&dom, &styles, &fragments);
        let translated = paint_list_render::translate_paint_cmd_stream(
            list.viewport(),
            list.commands(),
            list.fonts(),
            list.images(),
        );
        let translated = match translated {
            Ok(translated) => translated,
            Err(error) => {
                eprintln!("board: the panel did not translate: {error}");
                return;
            },
        };
        chrome.raster(&self.raster, &translated.scene);
    }

    fn emit(
        &mut self,
        dom: &ScriptedDom,
        styles: &StylePlane<NodeId>,
        fragments: &LiveryLayout<NodeId>,
    ) -> genet_livery::LiveryPaintList {
        emit_paint_list_with_text_system_scrolled_with_images(
            dom,
            styles,
            fragments,
            DeviceIntSize::new(WIDTH as i32, HEIGHT as i32),
            self.generation,
            &mut self.text,
            &HashMap::new(),
            &HashMap::new(),
        )
    }

    fn placement(frame: (u32, u32)) -> (f32, f32, f32, f32) {
        let x = (frame.0 as f32 - WIDTH as f32) / 2.0;
        let y = (frame.1 as f32 - HEIGHT as f32) / 2.0;
        (x.max(0.0), y.max(0.0), WIDTH as f32, HEIGHT as f32)
    }

    pub fn composite(
        &self,
        chrome: &Chrome,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        frame: (u32, u32),
    ) {
        if !self.standing() {
            return;
        }
        chrome.draw(
            encoder,
            target,
            self.raster.sample_view(),
            Self::placement(frame),
            frame,
        );
    }
}
