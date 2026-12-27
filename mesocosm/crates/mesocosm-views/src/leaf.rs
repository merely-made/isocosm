use sceno::{Footprint, Scene, Vec2};
use sprigging::{ColorF, Leaf, PaintCx, Path, Size, SizeHint, solid_stroke};

const FILL_ALPHA: f32 = 0.35;

const MARKER_RADIUS: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoldMark {
    pub at: (f32, f32),
    pub land: f32,
    pub hosts: f32,
}

const LAND_COLOUR: (f32, f32, f32) = (0.96, 0.62, 0.16);
const HOST_COLOUR: (f32, f32, f32) = (0.25, 0.85, 0.9);

pub struct MinimapLeaf {
    scene: Scene,
    presented: Option<scenery::SceneView>,
    tints: Vec<Option<ColorF>>,
    player: Option<(f32, f32)>,
    holds: Vec<HoldMark>,
    pub(crate) population: crate::minimap::bands::PopulationMap,
    dirty: bool,
}

impl MinimapLeaf {
    pub fn new(scene: Scene, tints: Vec<Option<ColorF>>, player: Option<(f32, f32)>) -> Self {
        Self {
            scene,
            presented: None,
            tints,
            player,
            holds: Vec::new(),
            population: Default::default(),
            dirty: true,
        }
    }

    pub fn with_holds(mut self, holds: Vec<HoldMark>) -> Self {
        self.holds = holds;
        self
    }

    pub fn holds(&self) -> &[HoldMark] {
        &self.holds
    }

    pub fn update(
        &mut self,
        scene: Scene,
        tints: Vec<Option<ColorF>>,
        player: Option<(f32, f32)>,
        holds: Vec<HoldMark>,
    ) {
        if self.scene != scene {
            self.presented = None;
            self.scene = scene;
        } else if self.tints == tints && self.player == player && self.holds == holds {
            return;
        }
        self.tints = tints;
        self.player = player;
        self.holds = holds;
        self.dirty = true;
    }

    pub fn refresh_from(&mut self, fresh: MinimapLeaf) {
        if self.population != fresh.population {
            self.population = fresh.population;
            self.dirty = true;
        }
        self.update(fresh.scene, fresh.tints, fresh.player, fresh.holds);
    }

    pub fn pick(&self, at: (f32, f32)) -> Option<sceno::InstanceId> {
        self.presented.as_ref()?.item_at(Vec2::new(at.0, at.1))
    }

    fn present(&mut self, size: sceno::Size2) {
        if self
            .presented
            .as_ref()
            .is_some_and(|view| view.size() == size)
        {
            return;
        }
        let settings = scenery::FitSettings {
            extent: scenery::FitExtent::SceneBounds,
            align: (scenery::Align::Start, scenery::Align::Start),
            ..Default::default()
        };
        self.presented = None;
        let camera = scenery::fit_rect(
            &scenery::Camera::default(),
            size,
            self.scene.bounds,
            &settings,
        )
        .unwrap_or_default();
        let mut scene = self.scene.clone();
        for item in &mut scene.items {
            item.footprint = Footprint::Circle { radius: 1.5 };
        }
        let Ok(snapshot) = scenotime::SceneSnapshot::from_dense(
            scenotime::SceneEpoch(1),
            scenotime::Revision(0),
            scene,
        ) else {
            return;
        };
        let settings = scenery::ViewSettings {
            pose: scenery::Pose {
                sizing: scenery::Sizing::Screen,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut view = scenery::SceneView::new(scenery::ViewId::mint(), size, settings);
        view.set_camera(camera);
        view.present(&scenery::ViewInput::new(
            snapshot.epoch,
            snapshot.revision,
            &snapshot.tables,
        ));
        self.presented = Some(view);
    }
}

impl Leaf for MinimapLeaf {
    fn measure(&mut self, known: SizeHint, available: SizeHint) -> Size {
        let side = known
            .width
            .or(known.height)
            .or_else(|| {
                available
                    .width
                    .map(|w| w.min(available.height.unwrap_or(w)))
            })
            .unwrap_or(160.0);
        Size {
            width: known.width.unwrap_or(side),
            height: known.height.unwrap_or(side),
        }
    }

    fn paint(&mut self, cx: &mut PaintCx<'_>) {
        let size = cx.size();
        self.present(sceno::Size2::new(size.width, size.height));
        let Some(view) = &self.presented else { return };
        let camera = view.camera();
        // Regions and marks must share the same presented parent transforms.
        for shape in view.ground_shapes() {
            let scenery::view::GroundPart::Region(id) = shape.part else {
                continue;
            };
            let scenery::Outline::Shape(outline) = &shape.outline else {
                continue;
            };
            let Footprint::Polygon { points } = outline.as_ref() else {
                continue;
            };
            let mut points = points.iter().map(|&p| shape.to_screen.apply(p));
            let Some(first) = points.next() else { continue };
            let mut path = Path::new().move_to(first.x, first.y);
            for p in points {
                path = path.line_to(p.x, p.y);
            }
            let path = path.close().build();
            let tint = self.tints.get(id.0 as usize).copied().flatten();
            let fill = tint.map(|t| ColorF::new(t.r, t.g, t.b, t.a * FILL_ALPHA));
            let edge = tint.unwrap_or(ColorF::new(0.5, 0.5, 0.5, 1.0));
            cx.path(path, fill, Some(solid_stroke(edge, 1.0)));
        }

        for item in view.items_in_view() {
            let centre = item.centre();
            cx.fill_path(
                Path::circle(centre.x, centre.y, item.bounds.size.w * 0.5),
                ColorF::new(0.85, 0.85, 0.85, 0.9),
            );
        }

        self.population.paint(cx, |p| camera.to_screen(p));
        for mark in &self.holds {
            let Vec2 { x, y } = camera.to_screen(Vec2::new(mark.at.0, mark.at.1));
            if mark.land > 0.0 {
                let (r, g, b) = LAND_COLOUR;
                cx.path(
                    Path::circle(x, y, 3.0 + 5.0 * mark.land),
                    None,
                    Some(solid_stroke(ColorF::new(r, g, b, mark.land), 2.0)),
                );
            }
            if mark.hosts > 0.0 {
                let (r, g, b) = HOST_COLOUR;
                let size = 2.5 + 2.5 * mark.hosts;
                let (cx0, cy0) = (x + 6.0, y - 6.0);
                let diamond = Path::new()
                    .move_to(cx0, cy0 - size)
                    .line_to(cx0 + size, cy0)
                    .line_to(cx0, cy0 + size)
                    .line_to(cx0 - size, cy0)
                    .close()
                    .build();
                cx.fill_path(diamond, ColorF::new(r, g, b, mark.hosts));
            }
        }

        if let Some((wx, wz)) = self.player {
            let Vec2 { x, y } = camera.to_screen(Vec2::new(wx, wz));
            cx.fill_path(
                Path::circle(x, y, MARKER_RADIUS),
                ColorF::new(1.0, 1.0, 1.0, 1.0),
            );
        }

        self.dirty = false;
    }

    fn paint_dirty(&self) -> bool {
        self.dirty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf(holds: Vec<HoldMark>) -> MinimapLeaf {
        let score = crate::minimap::minimap_score_of(&[(1, Vec2::new(0.0, 0.0))]);
        MinimapLeaf::new(scenomise::solve(&score), vec![None], None).with_holds(holds)
    }

    fn painted(leaf: &mut MinimapLeaf) -> usize {
        let mut cmds = Vec::new();
        let mut cx = PaintCx::new(
            &mut cmds,
            Size {
                width: 160.0,
                height: 160.0,
            },
        );
        leaf.paint(&mut cx);
        cmds.len()
    }

    #[test]
    fn picks_use_the_presented_mark_and_expire_on_replacement() {
        let mut map = leaf(vec![]);
        assert!(map.pick((80., 80.)).is_none());
        painted(&mut map);
        let body = map.presented.as_ref().unwrap().items().next().unwrap();
        let at = body.centre();
        assert_eq!(map.pick((at.x, at.y)), Some(body.instance));
        assert!(map.pick((at.x + body.bounds.size.w, at.y)).is_none());
        map.update(Scene::new(), vec![], None, vec![]);
        assert!(map.pick((at.x, at.y)).is_none());
    }

    #[test]
    fn moving_the_player_keeps_the_presented_geometry_and_pick() {
        let mut map = leaf(vec![]);
        painted(&mut map);
        let frame = map.presented.as_ref().unwrap();
        let stamp = frame.stamp();
        let item = frame.items().next().unwrap();
        let at = item.centre();
        let expected = Some(item.instance);
        map.update(map.scene.clone(), vec![None], Some((2., 3.)), vec![]);
        assert!(map.paint_dirty());
        assert_eq!(map.pick((at.x, at.y)), expected);
        painted(&mut map);
        assert_eq!(map.presented.as_ref().unwrap().stamp(), stamp);
        assert_eq!(map.pick((at.x, at.y)), expected);
    }

    #[test]
    fn held_marks_add_paint_and_a_changed_mark_repaints() {
        let bare = painted(&mut leaf(vec![]));
        let ring = HoldMark {
            at: (0.0, 0.0),
            land: 0.5,
            hosts: 0.0,
        };
        let both = HoldMark { hosts: 1.0, ..ring };
        let with_ring = painted(&mut leaf(vec![ring]));
        let with_both = painted(&mut leaf(vec![both]));
        assert!(
            with_ring > bare && with_both > with_ring,
            "{bare} {with_ring} {with_both}"
        );
        let mut settled = leaf(vec![ring]);
        painted(&mut settled);
        assert!(!settled.paint_dirty());
        settled.refresh_from(leaf(vec![ring]));
        assert!(
            !settled.paint_dirty(),
            "an identical projection stays settled"
        );
        settled.refresh_from(leaf(vec![both]));
        assert!(settled.paint_dirty(), "a new mark repaints");
    }
}
