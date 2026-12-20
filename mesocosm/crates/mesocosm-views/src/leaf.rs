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
    tints: Vec<Option<ColorF>>,
    player: Option<(f32, f32)>,
    holds: Vec<HoldMark>,
    size: Size,
    dirty: bool,
}

impl MinimapLeaf {
    pub fn new(scene: Scene, tints: Vec<Option<ColorF>>, player: Option<(f32, f32)>) -> Self {
        Self {
            scene,
            tints,
            player,
            holds: Vec::new(),
            size: Size {
                width: 160.0,
                height: 160.0,
            },
            dirty: true,
        }
    }

    pub fn with_holds(mut self, holds: Vec<HoldMark>) -> Self {
        self.holds = holds;
        self
    }

    pub fn holds(&self) -> &[HoldMark] { &self.holds }

    pub fn update(&mut self, scene: Scene, tints: Vec<Option<ColorF>>, player: Option<(f32, f32)>,
        holds: Vec<HoldMark>) {
        if self.scene == scene && self.tints == tints && self.player == player && self.holds == holds {
            return;
        }
        self.scene = scene;
        self.tints = tints;
        self.player = player;
        self.holds = holds;
        self.dirty = true;
    }

    pub fn refresh_from(&mut self, fresh: MinimapLeaf) {
        self.update(fresh.scene, fresh.tints, fresh.player, fresh.holds);
    }

    fn to_px(&self, p: Vec2) -> (f32, f32) {
        let bounds = self.scene.bounds;
        let scale = (self.size.width / bounds.size.w.max(1.0))
            .min(self.size.height / bounds.size.h.max(1.0));
        (
            (p.x - bounds.origin.x) * scale,
            (p.y - bounds.origin.y) * scale,
        )
    }

    fn polygon_path(&self, points: &[Vec2]) -> Option<sprigging::PathData> {
        let (first, rest) = points.split_first()?;
        let (x, y) = self.to_px(*first);
        let mut path = Path::new().move_to(x, y);
        for p in rest {
            let (x, y) = self.to_px(*p);
            path = path.line_to(x, y);
        }
        Some(path.close().build())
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
        self.size = Size {
            width: side,
            height: side,
        };
        self.size
    }

    fn paint(&mut self, cx: &mut PaintCx<'_>) {
        self.size = cx.size();

        for (index, region) in self.scene.regions.iter().enumerate() {
            let Some(Footprint::Polygon { points }) = &region.contour else {
                continue;
            };
            let Some(path) = self.polygon_path(points) else {
                continue;
            };
            let tint = self.tints.get(index).copied().flatten();
            let fill = tint.map(|t| ColorF::new(t.r, t.g, t.b, t.a * FILL_ALPHA));
            let edge = tint.unwrap_or(ColorF::new(0.5, 0.5, 0.5, 1.0));
            cx.path(path, fill, Some(solid_stroke(edge, 1.0)));
        }

        for item in &self.scene.items {
            if !item.visible {
                continue;
            }
            let (x, y) = self.to_px(Vec2::new(
                item.transform.translate.x,
                item.transform.translate.y,
            ));
            cx.fill_path(Path::circle(x, y, 1.5), ColorF::new(0.85, 0.85, 0.85, 0.9));
        }

        for mark in &self.holds {
            let (x, y) = self.to_px(Vec2::new(mark.at.0, mark.at.1));
            if mark.land > 0.0 {
                let (r, g, b) = LAND_COLOUR;
                cx.path(Path::circle(x, y, 3.0 + 5.0 * mark.land), None,
                    Some(solid_stroke(ColorF::new(r, g, b, mark.land), 2.0)));
            }
            if mark.hosts > 0.0 {
                let (r, g, b) = HOST_COLOUR;
                let size = 2.5 + 2.5 * mark.hosts;
                let (cx0, cy0) = (x + 6.0, y - 6.0);
                let diamond = Path::new().move_to(cx0, cy0 - size).line_to(cx0 + size, cy0)
                    .line_to(cx0, cy0 + size).line_to(cx0 - size, cy0).close().build();
                cx.fill_path(diamond, ColorF::new(r, g, b, mark.hosts));
            }
        }

        if let Some((wx, wz)) = self.player {
            let (x, y) = self.to_px(Vec2::new(wx, wz));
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
        let mut cx = PaintCx::new(&mut cmds, Size { width: 160.0, height: 160.0 });
        leaf.paint(&mut cx);
        cmds.len()
    }

    #[test]
    fn held_marks_add_paint_and_a_changed_mark_repaints() {
        let bare = painted(&mut leaf(vec![]));
        let ring = HoldMark { at: (0.0, 0.0), land: 0.5, hosts: 0.0 };
        let both = HoldMark { hosts: 1.0, ..ring };
        let with_ring = painted(&mut leaf(vec![ring]));
        let with_both = painted(&mut leaf(vec![both]));
        assert!(with_ring > bare && with_both > with_ring, "{bare} {with_ring} {with_both}");
        let mut settled = leaf(vec![ring]);
        painted(&mut settled);
        assert!(!settled.paint_dirty());
        settled.refresh_from(leaf(vec![ring]));
        assert!(!settled.paint_dirty(), "an identical projection stays settled");
        settled.refresh_from(leaf(vec![both]));
        assert!(settled.paint_dirty(), "a new mark repaints");
    }
}
