use std::{
    cell::RefCell,
    collections::BTreeMap,
    ops::Range,
};

use isometer_space::volume::{Volume, chart::Tile};

use super::HorizonBacking;
use super::HorizonKey;
use crate::SlabCamera;

pub struct VolumeBacking {
    root: Volume,
    tiles: BTreeMap<[i64; 2], (Tile, Volume)>,
    window: Option<[[i64; 2]; 2]>,
    layers: RefCell<BTreeMap<(i64, [i64; 2]), Range<i64>>>,
}

impl VolumeBacking {
    pub fn new(root: Volume) -> Self {
        Self {
            root,
            tiles: BTreeMap::new(),
            window: None,
            layers: RefCell::new(BTreeMap::new()),
        }
    }

    pub fn locate(&self, x: i64, z: i64) -> Option<(&Volume, [i64; 2])> {
        let side = self.root.max[0];
        let p = [x, z].map(|v| v + side / 2);
        let (tile, volume) = self.tiles.get(&p.map(|v| v.div_euclid(side)))?;
        Some((volume, tile.local(p.map(|v| v.rem_euclid(side)))))
    }
}

impl HorizonBacking for VolumeBacking {
    fn bounds_world(&self) -> Option<[[i64; 3]; 2]> {
        if self.tiles.is_empty() {
            return None;
        }
        let side = self.root.max[0];
        let mut low = [i64::MAX; 3];
        let mut high = [i64::MIN; 3];
        for (&[x, z], (_, v)) in &self.tiles {
            let a = [
                x * side - side / 2,
                v.datum - self.root.datum,
                z * side - side / 2,
            ];
            let b = [
                a[0] + side - 1,
                v.ceiling() - self.root.datum - 1,
                a[2] + side - 1,
            ];
            for i in 0..3 {
                low[i] = low[i].min(a[i]);
                high[i] = high[i].max(b[i]);
            }
        }
        Some([low, high])
    }

    fn datum(&self) -> i64 {
        self.root.datum
    }

    fn side(&self) -> i64 {
        self.root.max[0]
    }

    fn site_at(&self, x: i64, z: i64) -> Option<u64> {
        self.locate(x, z).map(|(v, _)| v.site)
    }

    fn prepare(&mut self, camera: SlabCamera, grain: i64, max_bricks: usize) -> Result<(), String> {
        if self.layers.get_mut().len() > 4 * max_bricks.max(1) {
            self.layers.get_mut().clear();
        }
        let chart = self
            .root
            .chart
            .as_ref()
            .ok_or("horizon volume backing needs a site chart")?;
        let side = chart.side();
        let w = camera.window();
        let bounds = [-1., 1.].map(|sign| {
            [0, 2].map(|k| {
                let reach = (0..3).map(|a| w.axes[a][k].abs() * w.half[a]).sum::<f32>();
                ((w.centre[k] + sign * (reach + 16. * grain as f32 + 16.)) as i64 + side / 2)
                    .div_euclid(side)
            })
        });
        if self.window == Some(bounds) {
            return Ok(());
        }
        let [lo, hi] = bounds;
        self.tiles
            .retain(|p, _| (0..2).all(|i| (lo[i]..=hi[i]).contains(&p[i])));
        for (p, tile) in chart.visible(lo, hi) {
            if let std::collections::btree_map::Entry::Vacant(slot) = self.tiles.entry(p) {
                let volume = if tile.site == self.root.site {
                    self.root.clone()
                } else {
                    chart.volume(tile.site)?
                };
                slot.insert((tile, volume));
            }
        }
        self.window = Some(bounds);
        self.layers.get_mut().clear();
        Ok(())
    }

    fn column_layers(&self, cell: i64, column: [i64; 2]) -> Range<i64> {
        if let Some(r) = self.layers.borrow().get(&(cell, column)) {
            return r.clone();
        }
        let base = column.map(|v| v * 8 * cell);
        let mut low = i64::MAX;
        let mut high = i64::MIN;
        for z in 0..8 {
            for x in 0..8 {
                if let Some((v, [sx, sz])) = self.locate(base[0] + x * cell, base[1] + z * cell)
                    && let Some(top) = v.surface(sx, sz)
                {
                    low = low.min(v.datum);
                    high = high.max(top);
                }
            }
        }
        let layer = |y: i64| (y - self.root.datum).div_euclid(8 * cell);
        let range = if low <= high {
            layer(low)..layer(high) + 1
        } else {
            0..0
        };
        self.layers.borrow_mut().insert((cell, column), range.clone());
        range
    }

    fn fill_brick(&self, cell: i64, key: HorizonKey, out: &mut [u8]) {
        let [bx, by, bz] = key.map(|v| v * 8 * cell);
        let bottom = by + self.root.datum;
        for z in 0..8 {
            for x in 0..8 {
                let Some((v, [sx, sz])) = self.locate(bx + x * cell, bz + z * cell) else {
                    continue;
                };
                for (y, material) in v
                    .brick_column(sx, sz, bottom, cell)
                    .into_iter()
                    .enumerate()
                {
                    out[y * 64 + (z * 8 + x) as usize] = material;
                }
            }
        }
    }
}
