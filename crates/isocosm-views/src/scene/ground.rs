use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

use isometer::core::ground::BRICK;
use isometer::lens::AtlasLimits;
use isometer::{
    FramedBricks, PagedTerrain, Residency, ResidencySettings, ResidencyStats, SlabCamera,
    framed_bricks,
};
use isocosm_core::MapDocument;

use super::columns::{BoardBricks, ColumnChange, TileColumns};
use super::site::{SiteCells, SiteColumns};
use super::overlay::Overlays;
use super::terrain::surface_of;

pub const RESIDENCY_MARGIN: f32 = BRICK as f32;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroundCost {
    pub columns: Duration,
    pub diff: Duration,
    pub tiles: Option<usize>,
    pub fill: Duration,
    pub slots: Option<usize>,
    pub residency: ResidencyStats,
}

impl GroundCost {
    pub fn line(&self) -> String {
        let ms = |time: Duration| time.as_secs_f32() * 1e3;
        let tiles = match self.tiles {
            Some(tiles) => format!("{tiles} tiles"),
            None => "a new board".to_owned(),
        };
        let upload = match (self.slots, self.residency.rebuilt) {
            (Some(slots), _) => format!("{slots} slots"),
            (None, Some(why)) => format!("whole map ({})", format!("{why:?}").to_lowercase()),
            (None, None) => "whole map".to_owned(),
        };
        let held = self.residency;
        format!(
            "columns {:.2} ms, diff {:.2} ms, {tiles}; fill {:.2} ms, {upload}; resident {} of {} \
             (+{} -{}, {} refreshed, {} past the atlas)",
            ms(self.columns),
            ms(self.diff),
            ms(self.fill),
            held.resident,
            held.capacity,
            held.loaded,
            held.evicted,
            held.refreshed,
            held.overflow,
        )
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Pending {
    columns: Duration,
    diff: Duration,
    tiles: Option<usize>,
}

enum Shape {
    Tiles(TileColumns),
    Site(SiteColumns),
}

impl Shape {
    fn of(map: &MapDocument, overlays: &Overlays, site: Option<&Rc<SiteCells>>) -> Self {
        match site {
            Some(cells) => Self::Site(SiteColumns::of(cells, map, overlays)),
            None => Self::Tiles(TileColumns::of(map, overlays)),
        }
    }

    fn changed(&self, before: &Self) -> Option<ColumnChange> {
        match (self, before) {
            (Self::Tiles(now), Self::Tiles(was)) => now.changed(was),
            (Self::Site(now), Self::Site(was)) => now.changed(was),
            _ => None,
        }
    }
}

pub struct BoardGround {
    shape: Shape,
    revision: u64,
    focus: Option<i32>,
    dirty: Vec<[i16; 3]>,
    residency: RefCell<Residency>,
    seen: u64,
    pending: Option<Pending>,
    cost: GroundCost,
}

impl BoardGround {
    pub fn new(
        map: &MapDocument,
        overlays: &Overlays,
        revision: u64,
        settings: ResidencySettings,
        limits: AtlasLimits,
    ) -> Self {
        Self::on(map, overlays, None, revision, settings, limits)
    }

    pub fn on(
        map: &MapDocument,
        overlays: &Overlays,
        site: Option<&Rc<SiteCells>>,
        revision: u64,
        settings: ResidencySettings,
        limits: AtlasLimits,
    ) -> Self {
        let started = Instant::now();
        let shape = Shape::of(map, overlays, site);
        Self {
            pending: Some(Pending {
                columns: started.elapsed(),
                ..Pending::default()
            }),
            shape,
            revision,
            focus: overlays.focus,
            dirty: Vec::new(),
            residency: RefCell::new(Residency::new(settings, limits)),
            seen: 0,
            cost: GroundCost::default(),
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn cost(&self) -> GroundCost {
        let mut cost = self.cost;
        cost.residency.overflow = self.residency.borrow().overflow();
        cost
    }

    pub fn set_residency(&mut self, settings: ResidencySettings) {
        self.residency.borrow_mut().set_settings(settings);
    }

    pub fn capacity(&self) -> usize {
        self.residency.borrow().capacity()
    }

    pub fn limits(&self) -> AtlasLimits {
        self.residency.borrow().limits()
    }

    pub fn set_limits(&mut self, limits: AtlasLimits) {
        self.residency.borrow_mut().set_limits(limits);
    }

    pub fn resident(&self) -> BTreeSet<[i16; 3]> {
        self.residency.borrow().resident().clone()
    }

    pub fn dirty(&self) -> &[[i16; 3]] {
        &self.dirty
    }

    pub fn bricks(&self) -> BoardBricks<'_> {
        match &self.shape {
            Shape::Tiles(columns) => BoardBricks::new(columns, self.focus.map(surface_of)),
            Shape::Site(columns) => {
                BoardBricks::of_site(columns, self.focus.map(|level| columns.ceiling_of(level)))
            },
        }
    }

    pub fn site(&self) -> Option<&SiteColumns> {
        match &self.shape {
            Shape::Site(columns) => Some(columns),
            Shape::Tiles(_) => None,
        }
    }

    pub fn framed(&self, camera: SlabCamera, bricks: &BoardBricks<'_>) -> FramedBricks {
        framed_bricks(camera, RESIDENCY_MARGIN, bricks, self.capacity())
    }

    pub fn terrain<'a>(
        &'a self,
        bricks: &'a BoardBricks<'a>,
        framed: &'a FramedBricks,
    ) -> PagedTerrain<'a> {
        PagedTerrain::new(&self.residency, bricks, framed, self.revision)
    }

    pub fn sync(
        &mut self,
        map: &MapDocument,
        overlays: &Overlays,
        site: Option<&Rc<SiteCells>>,
        revision: u64,
    ) {
        let focus_moved = self.focus != overlays.focus;
        if self.revision == revision && !focus_moved {
            return;
        }
        let started = Instant::now();
        let shape = Shape::of(map, overlays, site);
        let read = started.elapsed();
        let started = Instant::now();
        let change = shape.changed(&self.shape);
        let diff = started.elapsed();
        let tiles = match change {
            Some(change) => {
                let mut dirty: BTreeSet<_> = self.dirty.iter().copied().collect();
                dirty.extend(change.bricks);
                self.dirty = dirty.into_iter().collect();
                Some(change.tiles)
            },
            None => {
                self.dirty.clear();
                self.residency.borrow_mut().rebuild();
                None
            },
        };
        if focus_moved {
            self.residency.borrow_mut().rebuild();
        }
        self.shape = shape;
        self.revision = revision;
        self.focus = overlays.focus;
        self.pending = Some(Pending {
            columns: read,
            diff,
            tiles,
        });
    }

    pub fn uploaded(&mut self, fill: Duration) {
        self.dirty.clear();
        let residency = self.residency.borrow();
        let moved = residency.changes() != self.seen;
        self.seen = residency.changes();
        if !moved && self.pending.is_none() {
            return;
        }
        let pending = self.pending.take().unwrap_or(Pending {
            tiles: Some(0),
            ..Pending::default()
        });
        let last = residency.stats();
        let (slots, stats) = if moved {
            let slots = last
                .rebuilt
                .is_none()
                .then_some(last.loaded + last.refreshed);
            (slots, last)
        } else {
            let still = ResidencyStats {
                resident: last.resident,
                capacity: last.capacity,
                overflow: last.overflow,
                extent: last.extent,
                ..ResidencyStats::default()
            };
            (Some(0), still)
        };
        self.cost = GroundCost {
            columns: pending.columns,
            diff: pending.diff,
            tiles: pending.tiles,
            fill,
            slots,
            residency: stats,
        };
    }
}
