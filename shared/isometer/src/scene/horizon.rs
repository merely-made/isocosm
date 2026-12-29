use std::{
    cell::Cell,
    collections::BTreeSet,
    fmt,
    ops::Range,
};

use super::{AtlasLimits, BRICK_BYTES, BrickSource, FramedBricks, coordinates, framed_bricks};
use crate::SlabCamera;

mod ground;
mod volume;
#[cfg(test)]
mod tests;

pub use ground::GroundBacking;
pub use volume::VolumeBacking;

/// Signed 64-bit native brick address (safe across 2^30-cell worlds per axis).
pub type HorizonKey = [i64; 3];

/// Structured D2 shortfall reported when examined ground and the coarsest
/// visible horizon cannot fit simultaneously within the atlas budget.
#[derive(Clone, Debug, PartialEq)]
pub struct HorizonShortfall {
    pub centre: [f32; 3],
    pub near_grain: i64,
    pub horizon_grain: i64,
    pub examined_required_bytes: u64,
    pub horizon_required_bytes: u64,
    pub required_bytes: u64,
    pub available_bytes: u64,
    pub missing_precision: String,
}

impl fmt::Display for HorizonShortfall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "terrain at {:?}: examined ground (grain {}) needs {} bytes, horizon (grain {}) needs {} bytes, {} required together, {} available ({})",
            self.centre,
            self.near_grain,
            self.examined_required_bytes,
            self.horizon_grain,
            self.horizon_required_bytes,
            self.required_bytes,
            self.available_bytes,
            self.missing_precision,
        )
    }
}

impl std::error::Error for HorizonShortfall {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HorizonStats {
    pub cell: [i64; 2],
    pub anchor: HorizonKey,
    pub bricks: [usize; 2],
    pub atlas_bytes: [u64; 2],
    pub examined_radius: i64,
    pub examined_centre: [i64; 2],
    pub mid_rings_dropped: u32,
    pub sites: usize,
    pub centre_site: Option<u64>,
}

pub trait HorizonBacking {
    fn bounds_world(&self) -> Option<[[i64; 3]; 2]>;
    fn preview_only(&self, _x:i64, _z:i64)->bool { false }
    fn has_preview(&self)->bool { false }
    fn datum(&self) -> i64;
    fn side(&self) -> i64;
    fn site_at(&self, x: i64, z: i64) -> Option<u64>;
    fn prepare(&mut self, camera: SlabCamera, grain: i64, max_bricks: usize) -> Result<(), String>;
    fn column_layers(&self, cell: i64, column: [i64; 2]) -> Range<i64>;
    fn fill_brick(&self, cell: i64, key: HorizonKey, out: &mut [u8]);
}

pub struct HorizonResidency<B = VolumeBacking> {
    backing: B,
    grant: Cell<[u64; 2]>,
}

pub struct HorizonBand<'a, B> {
    backing: &'a B,
    cell: i64,
    anchor: HorizonKey,
    inner: [[i64; 2]; 2],
    fine: bool,
    bounds: Option<[[i16; 3]; 2]>,
}

impl<B> HorizonBand<'_, B> {
    pub const fn cell(&self) -> i64 {
        self.cell
    }

    pub const fn anchor(&self) -> HorizonKey {
        self.anchor
    }

    pub const fn fine(&self) -> bool {
        self.fine
    }

    pub fn site_at(&self, x: i64, z: i64) -> Option<u64>
    where
        B: HorizonBacking,
    {
        self.backing.site_at(x, z)
    }

    pub fn rebased_camera(&self, camera: SlabCamera) -> SlabCamera {
        let shift = [0, 1, 2].map(|k| (self.anchor[k] * 8 * self.cell) as f32);
        let mut out = camera;
        out.centre = [0, 1, 2].map(|k| camera.centre[k] - shift[k]);
        out.sightline = out.sightline.map(|mut s| {
            s.target = [0, 1, 2].map(|k| s.target[k] - shift[k]);
            s
        });
        out
    }
}

impl HorizonResidency<VolumeBacking> {
    pub fn new(root: isometer_space::volume::Volume) -> Self {
        Self::with_backing(VolumeBacking::new(root))
    }
}

impl HorizonResidency<GroundBacking> {
    pub fn for_ground(ground: std::sync::Arc<isometer_core::ground::Ground>) -> Self {
        Self::with_backing(GroundBacking::new(ground))
    }

    pub fn update_ground(&mut self, ground: std::sync::Arc<isometer_core::ground::Ground>) {
        self.backing.replace(ground);
    }

    pub fn update_chart(&mut self,origin:[i64;3],window:[[i64;2];2],side:i64,samples:i64,
        tiles:impl Iterator<Item=([i64;2],Vec<(i64,u8)>)>) {
        self.backing.set_chart(origin,window,side,samples,tiles);
    }
}

impl<B: HorizonBacking> HorizonResidency<B> {
    pub fn with_backing(backing: B) -> Self {
        Self {
            backing,
            grant: Cell::new([0; 2]),
        }
    }

    pub fn backing(&self) -> &B {
        &self.backing
    }

    pub fn backing_mut(&mut self) -> &mut B {
        &mut self.backing
    }

    /// Selects non-overlapping near (examined + admitted middle detail) and
    /// coarse horizon brick sets in `i64` native coordinates, reserving
    /// examined ground and coarse horizon together (D2).
    pub fn frame(
        &mut self,
        camera: SlabCamera,
        initial: i64,
        limits: AtlasLimits,
    ) -> Result<([HorizonBand<'_, B>; 2], [FramedBricks; 2], HorizonStats), String> {
        let cell = initial.max(1);
        if !cell.cast_unsigned().is_power_of_two() || cell > 1 << 30 {
            return Err("invalid terrain grain".into());
        }
        let rows = u64::from(limits.max_rows());
        let slots = if rows > 0 {
            (limits.max_bricks() as u64 + 1) / rows
        } else {
            let defaults = AtlasLimits::DEFAULT;
            (defaults.max_bricks() as u64 + 1) / u64::from(defaults.max_rows())
        };
        if rows == 0 || slots == 0 {
            return Err(HorizonShortfall {
                centre: camera.centre,
                near_grain: cell,
                horizon_grain: 2 * cell,
                examined_required_bytes: BRICK_BYTES as u64,
                horizon_required_bytes: BRICK_BYTES as u64,
                required_bytes: 2 * BRICK_BYTES as u64,
                available_bytes: limits.max_atlas_bytes,
                missing_precision: "zero atlas rows available".into(),
            }
            .to_string());
        }
        let row_bytes = slots * BRICK_BYTES as u64;
        self.backing.prepare(camera, cell, limits.max_bricks())?;

        let world_bounds = self.backing.bounds_world();
        let side = self.backing.side().max(8 * cell);
        let mut outer = (2 * cell).min(side.max(cell));
        let mut rings = (camera.half_height * 0.6 / (16 * cell) as f32).ceil().max(1.0) as i64;
        let mut mid_rings_dropped = 0u32;
        let mut best: Option<(u64, [u64; 2], i64)> = None;

        loop {
            let edge = (16 * cell).max(outer);
            let centre = [camera.centre[0], camera.centre[2]]
                .map(|v| (v / edge as f32).round() as i64 * edge);
            let radius = rings * edge;
            let inner = [centre.map(|v| v - radius), centre.map(|v| v + radius)];

            // Rebase only when the active world window exceeds safe i16 brick bounds.
            let compute_anchor = |grain: i64| -> HorizonKey {
                let Some([lo, hi]) = world_bounds else {
                    return [0; 3];
                };
                let lo_b = lo.map(|v| v.div_euclid(8 * grain));
                let hi_b = hi.map(|v| v.div_euclid(8 * grain));
                if lo_b
                    .into_iter()
                    .chain(hi_b)
                    .all(|k| k >= i64::from(i16::MIN) / 2 && k <= i64::from(i16::MAX) / 2)
                {
                    [0; 3]
                } else {
                    let c = [
                        camera.centre[0].floor() as i64,
                        camera.centre[1].floor() as i64,
                        camera.centre[2].floor() as i64,
                    ];
                    c.map(|v| v.div_euclid(8 * grain))
                }
            };

            let near_anchor = compute_anchor(cell);
            let outer_anchor = compute_anchor(outer);
            let band_bounds = |grain: i64, anchor: HorizonKey, fine: bool| -> Option<[[i16; 3]; 2]> {
                let [lo, hi] = world_bounds?;
                let mut b = [lo, hi].map(|p| {
                    std::array::from_fn(|k| {
                        let rel = p[k].div_euclid(8 * grain) - anchor[k];
                        rel.clamp(i64::from(i16::MIN + 1), i64::from(i16::MAX - 1)) as i16
                    })
                });
                if fine {
                    for (j, k) in [(0, 0), (1, 2)] {
                        let lo_k = (inner[0][j].div_euclid(8 * grain) - anchor[k])
                            .clamp(i64::from(i16::MIN + 1), i64::from(i16::MAX - 1))
                            as i16;
                        let hi_k = ((inner[1][j] - 1).div_euclid(8 * grain) - anchor[k])
                            .clamp(i64::from(i16::MIN + 1), i64::from(i16::MAX - 1))
                            as i16;
                        b[0][k] = b[0][k].max(lo_k);
                        b[1][k] = b[1][k].min(hi_k);
                    }
                }
                (0..3).all(|i| b[0][i] <= b[1][i]).then_some(b)
            };

            let bands = [
                HorizonBand {
                    backing: &self.backing,
                    cell,
                    anchor: near_anchor,
                    inner,
                    fine: true,
                    bounds: band_bounds(cell, near_anchor, true),
                },
                HorizonBand {
                    backing: &self.backing,
                    cell: outer,
                    anchor: outer_anchor,
                    inner,
                    fine: false,
                    bounds: band_bounds(outer, outer_anchor, false),
                },
            ];

            let frames = std::array::from_fn(|i| {
                let rebased = bands[i].rebased_camera(camera);
                framed_bricks(
                    coordinates::camera(rebased, bands[i].cell as f32),
                    8.0 / bands[i].cell as f32,
                    &bands[i],
                    limits.max_bricks(),
                )
            });
            let required = frames.each_ref().map(|f| {
                if f.keys.is_empty() && f.overflow == 0 {
                    0
                } else {
                    (f.keys.len() as u64 + f.overflow as u64 + 1).div_ceil(slots)
                }
            });
            let total = required[0] + required[1];
            if total > rows {
                if best.is_none_or(|(lowest, _, _)| total < lowest) {
                    best = Some((total, required, outer));
                }
                if rings > 1 {
                    let next = (rings + 1) / 2;
                    mid_rings_dropped = mid_rings_dropped.saturating_add((rings - next) as u32);
                    rings = next;
                    continue;
                }
                if outer < side && outer < 16 * cell {
                    outer *= 2;
                    continue;
                }
                let (least, split, grain) = best.unwrap();
                return Err(HorizonShortfall {
                    centre: camera.centre,
                    near_grain: cell,
                    horizon_grain: grain,
                    examined_required_bytes: split[0] * row_bytes,
                    horizon_required_bytes: split[1] * row_bytes,
                    required_bytes: least * row_bytes,
                    available_bytes: rows * row_bytes,
                    missing_precision: format!(
                        "cannot reserve both examined radius {radius} and horizon grain {grain} after dropping {mid_rings_dropped} middle rings"
                    ),
                }
                .to_string());
            }

            let mut grant = self.grant.get();
            if grant.iter().sum::<u64>() != rows * row_bytes
                || grant.iter().zip(required).any(|(g, n)| *g < n * row_bytes)
            {
                if total == 0 {
                    grant = [rows * row_bytes, 0];
                } else if required[1] == 0 {
                    grant = [rows * row_bytes, 0];
                } else if required[0] == 0 {
                    grant = [0, rows * row_bytes];
                } else {
                    let fine = required[0] + (rows - total) * required[0] / total;
                    grant = [fine * row_bytes, (rows - fine) * row_bytes];
                }
            }

            let mut sites = BTreeSet::new();
            for (band, frame) in bands.iter().zip(&frames) {
                let e = 8 * band.cell;
                for key in &frame.keys {
                    let native = [0, 1, 2].map(|k| i64::from(key[k]) + band.anchor[k]);
                    for x in [0, e - band.cell] {
                        for z in [0, e - band.cell] {
                            if let Some(site) = self.backing.site_at(native[0] * e + x, native[2] * e + z) {
                                sites.insert(site);
                            }
                        }
                    }
                }
            }
            self.grant.set(grant);
            let stats = HorizonStats {
                cell: [cell, outer],
                anchor: near_anchor,
                atlas_bytes: grant,
                examined_radius: radius,
                examined_centre: centre,
                mid_rings_dropped,
                bricks: frames.each_ref().map(|f| f.keys.len()),
                sites: sites.len(),
                centre_site: self.backing.site_at(
                    camera.centre[0].floor() as i64,
                    camera.centre[2].floor() as i64,
                ),
            };
            return Ok((bands, frames, stats));
        }
    }
}

impl<B: HorizonBacking> BrickSource for HorizonBand<'_, B> {
    fn cell_size(&self) -> f32 {
        self.cell as f32
    }

    fn bounds(&self) -> Option<[[i16; 3]; 2]> {
        self.bounds
    }

    fn layers(&self, key: [i16; 2]) -> Range<i16> {
        let native = [
            i64::from(key[0]) + self.anchor[0],
            i64::from(key[1]) + self.anchor[2],
        ];
        let base = native.map(|v| v * 8 * self.cell);
        let inside = (0..2).all(|i| {
            base[i] >= self.inner[0][i] && base[i] + 8 * self.cell <= self.inner[1][i]
        });
        if inside != self.fine && (self.fine || !self.backing.has_preview()) {
            return 0..0;
        }
        let range = self.backing.column_layers(self.cell, native);
        if range.is_empty() {
            return 0..0;
        }
        let start = (range.start - self.anchor[1])
            .clamp(i64::from(i16::MIN + 1), i64::from(i16::MAX - 1)) as i16;
        let end = (range.end - self.anchor[1])
            .clamp(i64::from(i16::MIN + 1), i64::from(i16::MAX)) as i16;
        if start < end { start..end } else { 0..0 }
    }

    fn fill(&self, key: [i16; 3], out: &mut [u8]) {
        out.fill(0);
        let native = [0, 1, 2].map(|k| i64::from(key[k]) + self.anchor[k]);
        let [bx, _, bz] = native.map(|v| v * 8 * self.cell);
        if !self.fine
            && (0..2).all(|i| bx >= self.inner[0][i] && bx + 8 * self.cell <= self.inner[1][i])
            && (0..2).all(|i| bz >= self.inner[0][i] && bz + 8 * self.cell <= self.inner[1][i])
        {
            return;
        }
        let mut raw = [0u8; BRICK_BYTES];
        self.backing.fill_brick(self.cell, native, &mut raw);
        if self.fine {
            out.copy_from_slice(&raw);
            return;
        }
        for z in 0..8i64 {
            for x in 0..8i64 {
                let p = [bx + x * self.cell, bz + z * self.cell];
                if !self.backing.preview_only(p[0]+self.cell/2,p[1]+self.cell/2) && (0..2).all(|i| (self.inner[0][i]..self.inner[1][i]).contains(&p[i])) {
                    continue;
                }
                for y in 0..8usize {
                    let idx = y * 64 + (z * 8 + x) as usize;
                    out[idx] = raw[idx];
                }
            }
        }
    }
}
