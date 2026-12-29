use super::*;
use isocosm_core::table_map::{CHART_SAMPLES as N, ChartTile, MapRegion};

/// The chart has the *baseline* of known regions. Do not include a
/// neighbour's current stores, buildings, loose objects or inhabitants.
pub(super) fn preview(
    session: &Session,
    site: Id,
    regions: &[MapRegion],
    depth: i64,
) -> Result<Vec<ChartTile>, String> {
    let atlas = session.sim.atlas()?;
    let base = Volume::charted_region(&atlas, site, depth, &BTreeMap::new(), 1)?;
    let Some(chart) = base.chart else {
        return Ok(vec![]);
    };
    let mut tiles = Vec::new();
    for (offset, tile) in chart.visible([-1; 2], [1; 2]) {
        if !regions.iter().any(|r| r.site == tile.site) {
            continue;
        }
        let volume = chart.volume(tile.site)?;
        let centre = |i| (2 * i + 1) * chart.side() / (2 * N);
        let mut heights = Vec::with_capacity((N * N) as usize);
        for z in 0..N {
            for x in 0..N {
                let [x, z] = tile.local([centre(x), centre(z)]);
                let sample = volume
                    .surface(x, z)
                    .and_then(|y| volume.material([x, y, z]).map(|m| (y, m)));
                heights.push(sample.unwrap_or((0, 0)));
            }
        }
        tiles.push(ChartTile { offset, heights });
    }
    Ok(tiles)
}
