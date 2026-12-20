use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use cambium::GenetAppRunner;
use genet_livery::{
    Device, InteractionStates, LiveryLayout, StylePlane, StyleSet, TextSystem, ViewportSizes,
    emit_paint_list_with_text_system_scrolled_with_images, layout_with_text_system, resolve_styles,
};
use genet_scripted_dom::{NodeId, ScriptedDom};
use mesocosm_views::{Dev, DevChild};
use paint_list_api::{DeviceIntSize, PaintList as _};
use workbench::{ContentSource, SplitAxis, Tile, TileId, TileTree};

use crate::chrome::{Chrome, Raster};

const WIDTH: u32 = 300;
const HEIGHT: u32 = 332;

const MARGIN: f32 = 12.0;

const DEV_TILE: TileId = TileId(1);

type Runner = GenetAppRunner<Dev, fn(&Dev) -> DevChild, DevChild>;

pub struct DevChrome {
    runner: Runner,
    raster: Raster,
    text: TextSystem,
    style_set: StyleSet,
    device: Device,
    generation: u64,
    shown: Option<Dev>,
    tree: TileTree,
}

impl DevChrome {
    pub fn new(chrome: &Chrome) -> Self {
        let dom = Rc::new(RefCell::new(ScriptedDom::new()));
        let runner = Runner::new(
            dom,
            mesocosm_views::dev_root as fn(&Dev) -> DevChild,
            Dev::default(),
        );
        Self {
            runner,
            raster: Raster::new(chrome.device(), "dev", WIDTH, HEIGHT),
            text: TextSystem::new(),
            style_set: StyleSet::cambium(&[mesocosm_views::dev_css()]),
            device: Device::screen(WIDTH as f32, HEIGHT as f32),
            generation: 0,
            shown: None,
            tree: TileTree::single(Tile {
                id: DEV_TILE,
                title: "dev".into(),
                content: ContentSource::Open {
                    kind: "mesocosm.dev".into(),
                    id: "dev".into(),
                },
                accent: None,
            }),
        }
    }

    pub fn refresh(&mut self, chrome: &Chrome, dev: &Dev) {
        if self.shown.as_ref() == Some(dev) {
            return;
        }
        self.runner.update(|state| *state = dev.clone());
        self.shown = Some(dev.clone());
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
            eprintln!("dev: the panel did not lay out");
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
                eprintln!("dev: the panel did not translate: {error}");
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

    fn placement(&self, frame: (u32, u32)) -> (f32, f32, f32, f32) {
        let x = frame.0 as f32 - WIDTH as f32 - MARGIN;
        let under_the_minimap = MARGIN + crate::hud::SIDE as f32 + MARGIN;
        let lowest = (frame.1 as f32 - HEIGHT as f32 - MARGIN).max(0.0);
        let dock = (
            x.max(0.0),
            under_the_minimap.min(lowest),
            WIDTH as f32,
            HEIGHT as f32,
        );
        rect_of(&self.tree, DEV_TILE, dock).unwrap_or(dock)
    }

    pub fn probe(&self, frame: (u32, u32)) -> (cambium::DomHandle, [f32; 4], &'static str) {
        let (x, y, w, h) = self.placement(frame);
        (self.runner.dom(), [x, y, w, h], mesocosm_views::dev_css())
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
            self.placement(frame),
            frame,
        );
    }
}

fn rect_of(
    tree: &TileTree,
    id: TileId,
    dock: (f32, f32, f32, f32),
) -> Option<(f32, f32, f32, f32)> {
    match tree {
        TileTree::Stack(stack) => stack.tabs.iter().any(|tab| tab.id == id).then_some(dock),
        TileTree::Split { axis, children } => {
            let (x, y, w, h) = dock;
            let mut offset = 0.0f32;
            for branch in children {
                let child_dock = match axis {
                    SplitAxis::Row => (x + offset * w, y, branch.fraction * w, h),
                    SplitAxis::Column => (x, y + offset * h, w, branch.fraction * h),
                };
                if let Some(rect) = rect_of(&branch.tree, id, child_dock) {
                    return Some(rect);
                }
                offset += branch.fraction;
            }
            None
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(id: TileId) -> Tile {
        Tile {
            id,
            title: "t".into(),
            content: ContentSource::Open {
                kind: "x".into(),
                id: "y".into(),
            },
            accent: None,
        }
    }

    #[test]
    fn a_single_tile_stack_takes_the_whole_dock() {
        let tree = TileTree::single(tile(DEV_TILE));
        let dock = (10.0, 20.0, 200.0, 128.0);
        assert_eq!(rect_of(&tree, DEV_TILE, dock), Some(dock));
    }

    #[test]
    fn a_row_split_divides_the_dock_by_each_childs_fraction() {
        let left = TileId(1);
        let right = TileId(2);
        let tree = TileTree::split(
            SplitAxis::Row,
            vec![
                workbench::TileBranch::new(0.25, TileTree::single(tile(left))),
                workbench::TileBranch::new(0.75, TileTree::single(tile(right))),
            ],
        );
        let dock = (0.0, 0.0, 400.0, 100.0);
        assert_eq!(rect_of(&tree, left, dock), Some((0.0, 0.0, 100.0, 100.0)));
        assert_eq!(
            rect_of(&tree, right, dock),
            Some((100.0, 0.0, 300.0, 100.0))
        );
    }

    #[test]
    fn a_column_split_divides_height_instead_of_width() {
        let top = TileId(1);
        let bottom = TileId(2);
        let tree = TileTree::split(
            SplitAxis::Column,
            vec![
                workbench::TileBranch::new(0.5, TileTree::single(tile(top))),
                workbench::TileBranch::new(0.5, TileTree::single(tile(bottom))),
            ],
        );
        let dock = (0.0, 0.0, 100.0, 200.0);
        assert_eq!(rect_of(&tree, top, dock), Some((0.0, 0.0, 100.0, 100.0)));
        assert_eq!(
            rect_of(&tree, bottom, dock),
            Some((0.0, 100.0, 100.0, 100.0))
        );
    }

    #[test]
    fn an_id_not_in_the_tree_resolves_to_nothing() {
        let tree = TileTree::single(tile(DEV_TILE));
        assert_eq!(rect_of(&tree, TileId(99), (0.0, 0.0, 1.0, 1.0)), None);
    }
}
