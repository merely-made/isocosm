use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use cambium::GenetAppRunner;
use genet_livery::{
    Device, InteractionStates, LiveryLayout, StylePlane, StyleSet, TextSystem, ViewportSizes,
    emit_paint_list_with_text_system_scrolled_with_images, layout_with_text_system, resolve_styles,
};
use genet_scripted_dom::{NodeId, ScriptedDom};
use cosmograph::schema::Id;
use cosmograph::simulation::Simulation;
use mesocosm_runtime::{Refusal, Trend};
use mesocosm_views::{Vitals, VitalsChild};
use paint_list_api::{DeviceIntSize, PaintList as _};

use crate::chrome::{Chrome, Raster};

const WIDTH: u32 = 300;
const HEIGHT: u32 = 360;

const MARGIN: f32 = 12.0;

const NOTICE_STEPS: u64 = 5;

type Runner = GenetAppRunner<Vitals, fn(&Vitals) -> VitalsChild, VitalsChild>;

pub struct VitalsChrome {
    runner: Runner,
    raster: Raster,
    text: TextSystem,
    style_set: StyleSet,
    device: Device,
    generation: u64,
    shown: Option<Vitals>,
    notice: Option<(String, u64)>,
    high_water: u64,
}

impl VitalsChrome {
    pub fn new(chrome: &Chrome) -> Self {
        let dom = Rc::new(RefCell::new(ScriptedDom::new()));
        let runner = Runner::new(
            dom,
            mesocosm_views::vitals_root as fn(&Vitals) -> VitalsChild,
            Vitals::default(),
        );
        Self {
            runner,
            raster: Raster::new(chrome.device(), "vitals", WIDTH, HEIGHT),
            text: TextSystem::new(),
            style_set: StyleSet::cambium(&[mesocosm_views::vitals_css()]),
            device: Device::screen(WIDTH as f32, HEIGHT as f32),
            generation: 0,
            shown: None,
            notice: None,
            high_water: 0,
        }
    }

    pub fn refresh<E>(
        &mut self,
        chrome: &Chrome,
        sim: &Simulation,
        critter: Option<Id>,
        fresh: &[(E, Result<String, Refusal>)],
        steps: u64,
        trend: &Trend,
        terms: &mesocosm_runtime::TermTable,
    ) {
        let held = critter
            .and_then(|c| sim.state().population.get(c))
            .filter(|e| e.alive)
            .map(mesocosm_views::held_mg);
        match held {
            Some(energy) => self.high_water = self.high_water.max(energy),
            None => self.high_water = 0,
        }
        if let Some(words) = mesocosm_views::notice_in(fresh) {
            self.notice = Some((words, steps + NOTICE_STEPS));
        }
        if self
            .notice
            .as_ref()
            .is_some_and(|(_, until)| steps >= *until)
        {
            self.notice = None;
        }

        let reading = mesocosm_views::vitals_of_with_terms(
            sim,
            critter,
            self.high_water,
            self.notice.as_ref().map(|(words, _)| words.clone()),
            Some(trend),
            terms,
        );
        if self.shown.as_ref() == Some(&reading) {
            return;
        }
        self.runner.update(|vitals| *vitals = reading.clone());
        self.shown = Some(reading);
        self.raster_panel(chrome);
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
            eprintln!("vitals: the panel did not lay out");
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
                eprintln!("vitals: the panel did not translate: {error}");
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
        let y = frame.1 as f32 - HEIGHT as f32 - MARGIN;
        (MARGIN, y.max(0.0), WIDTH as f32, HEIGHT as f32)
    }

    pub fn probe(&self, frame: (u32, u32)) -> (cambium::DomHandle, [f32; 4], &'static str) {
        let (x, y, w, h) = Self::placement(frame);
        (
            self.runner.dom(),
            [x, y, w, h],
            mesocosm_views::vitals_css(),
        )
    }

    pub fn composite(
        &self,
        chrome: &Chrome,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        frame: (u32, u32),
    ) {
        chrome.draw(
            encoder,
            target,
            self.raster.sample_view(),
            Self::placement(frame),
            frame,
        );
    }
}
