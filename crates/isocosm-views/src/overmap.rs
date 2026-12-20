use std::collections::BTreeMap;

use cambium::{
    GraphAtlasEvent, GraphCanvasNode, GraphCanvasRelation, GraphCanvasSubgraph, GraphCanvasSwatch,
    Slider, clickable, el, graph_atlas_swatch, graph_canvas_swatch_with_drag_and_relations, lens,
    segmented_control, slider, text,
};
use isocosm_campaign::{Overmap, OvermapEdge};
use sceno::{
    Arrangement, Footprint, Geographic, Placement, Representation, Score, ScoreItem, SourceRef,
    Spiral, Vec2,
};

use crate::board::UiChild;
use crate::state::UiState;

pub const OVERMAP_LEAF_KEY: u64 = 8001;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OvermapNodeKind {
    Here,
    Elsewhere,
}

pub const OVERMAP_CANVAS: (u32, u32) = (440, 300);

pub const ISOCOSM_OVERMAP_ADAPTER: &str = "isocosm.overmap";

fn overmap_relation_id(index: usize, edge: &OvermapEdge) -> String {
    format!(
        "route:{index}:{}:{}:{}:{}",
        edge.from, edge.to, edge.weight, edge.directed
    )
}

mod atlas;
mod atlas_terrain;
mod atlas_view;
mod overlay;
mod scene;
mod swatch;

pub use atlas::{
    AtlasBounds, AtlasProjection, AtlasRoute, AtlasSite, AtlasTerrainCell, atlas_projection,
};
pub(crate) use atlas_view::AtlasTerrainCache;
pub use atlas_view::overmap_atlas;
pub use overlay::overmap_overlay;
pub use scene::{overmap_positions, overmap_score};
pub use swatch::{overmap_home_positions, overmap_swatch};
