use std::{ops::Range, sync::Arc};

use isometer_core::ground::{BRICK, Ground};

use super::{HorizonBacking, HorizonKey};
use crate::SlabCamera;

/// Bounded single-site `Ground` backing for `HorizonResidency`, used by
/// Isocosm `table_map` and Eponym `borrowed` / `residency`.
pub struct GroundBacking {
    chart: Option<Chart>,
    ground: Arc<Ground>,
    bounds: Option<[[i64; 3]; 2]>,
    revision: u64,
    side: i64,
}

struct Chart {
    origin:[i64;3],
    window:[[i64;2];2],
    side:i64, samples:i64,
    bounds:[[i64;3];2],
    tiles: std::collections::BTreeMap<[i64;2],Vec<(i64,u8)>>,
}

impl Chart {
    fn outside(&self,x:i64,z:i64)->bool {
        let p=[x+self.origin[0],z+self.origin[2]];
        (0..2).any(|i|!(self.window[0][i]..self.window[1][i]).contains(&p[i]))
    }
    fn sample(&self,x:i64,z:i64)->Option<(i64,u8)> {
        let p=[x+self.origin[0],z+self.origin[2]];
        let tile=self.tiles.get(&p.map(|v|v.div_euclid(self.side)))?;
        let [u,v]=p.map(|coord|coord.rem_euclid(self.side)*self.samples/self.side);
        let (y,m)=*tile.get((v*self.samples+u) as usize)?;
        (m!=0).then_some((y-self.origin[1],m))
    }
}

impl GroundBacking {
    pub(super) fn set_chart(&mut self,origin:[i64;3],window:[[i64;2];2],side:i64,samples:i64,
        tiles:impl Iterator<Item=([i64;2],Vec<(i64,u8)>)>) {
        self.chart=None;
        if !(1..=i64::from(i32::MAX)).contains(&side) || !(1..=256).contains(&samples)
            || origin.iter().any(|&v|i32::try_from(v).is_err()) {return}
        let mut bounds=self.bounds.unwrap_or([[0;3];2]);
        let mut data=std::collections::BTreeMap::new();
        for (offset,heights) in tiles {
            if offset.iter().any(|v| !(-1..=1).contains(v)) || heights.len()!=(samples*samples) as usize
                || heights.iter().any(|&(h,_)|i32::try_from(h).is_err()) { continue }
            for (i,k) in [(0,0),(1,2)] {
                let lo=offset[i]*side-origin[k];
                bounds[0][k]=bounds[0][k].min(lo);
                bounds[1][k]=bounds[1][k].max(lo+side-1);
            }
            for &(y,m) in &heights {
                if m==0 {continue}
                bounds[0][1]=bounds[0][1].min(y-origin[1]);
                bounds[1][1]=bounds[1][1].max(y-origin[1]);
            }
            data.insert(offset,heights);
        }
        if !data.is_empty(){self.chart=Some(Chart{origin,window,side,samples,bounds,tiles:data});}
    }

    pub fn new(ground: Arc<Ground>) -> Self {
        let (bounds, side) = compute_bounds(&ground);
        let revision = ground.revision();
        Self {
            chart:None,
            ground,
            bounds,
            revision,
            side,
        }
    }

    pub fn replace(&mut self, ground: Arc<Ground>) {
        if self.revision != ground.revision() || !Arc::ptr_eq(&self.ground, &ground) {
            let (bounds, side) = compute_bounds(&ground);
            self.revision = ground.revision();
            self.bounds = bounds;
            self.side = side;
            self.ground = ground;
        }
    }

    pub fn ground(&self) -> &Ground {
        &self.ground
    }
}

fn compute_bounds(ground: &Ground) -> (Option<[[i64; 3]; 2]>, i64) {
    let mut keys = ground.keys();
    let Some(first) = keys.next() else {
        return (None, 8);
    };
    let (mut lo, mut hi) = (first.map(i64::from), first.map(i64::from));
    for k in keys {
        for axis in 0..3 {
            lo[axis] = lo[axis].min(i64::from(k[axis]));
            hi[axis] = hi[axis].max(i64::from(k[axis]));
        }
    }
    let b_lo = lo.map(|v| v * i64::from(BRICK));
    let b_hi = hi.map(|v| (v + 1) * i64::from(BRICK) - 1);
    let side = (b_hi[0] - b_lo[0] + 1).max(b_hi[2] - b_lo[2] + 1).max(8);
    (Some([b_lo, b_hi]), side)
}

impl HorizonBacking for GroundBacking {
    fn bounds_world(&self) -> Option<[[i64; 3]; 2]> {
        self.chart.as_ref().map(|c|c.bounds).or(self.bounds)
    }

    fn has_preview(&self)->bool{self.chart.is_some()}
    fn preview_only(&self,x:i64,z:i64)->bool {
        self.chart.as_ref().is_some_and(|c| c.outside(x,z))
    }

    fn datum(&self) -> i64 {
        0
    }

    fn side(&self) -> i64 {
        self.chart.as_ref().map_or(self.side, |c| c.side.max(self.side))
    }

    fn site_at(&self, x: i64, z: i64) -> Option<u64> {
        let [lo, hi] = self.bounds?;
        (x >= lo[0] && x <= hi[0] && z >= lo[2] && z <= hi[2]).then_some(0)
    }

    fn prepare(&mut self, _camera: SlabCamera, _grain: i64, _max_bricks: usize) -> Result<(), String> {
        Ok(())
    }

    fn column_layers(&self, cell: i64, column: [i64; 2]) -> Range<i64> {
        if cell == 1 {
            let (Ok(kx), Ok(kz)) = (i16::try_from(column[0]), i16::try_from(column[1])) else {
                return 0..0;
            };
            let Some([lo, hi]) = self.bounds else {
                return 0..0;
            };
            let y0 = lo[1].div_euclid(8);
            let y1 = hi[1].div_euclid(8);
            let mut min_y = i64::MAX;
            let mut max_y = i64::MIN;
            for ky in y0..=y1 {
                if let Ok(ky16) = i16::try_from(ky)
                    && self.ground.brick_materials([kx, ky16, kz]).is_some()
                {
                    min_y = min_y.min(ky);
                    max_y = max_y.max(ky);
                }
            }
            return if min_y <= max_y { min_y..max_y + 1 } else { 0..0 };
        }
        let Some([lo, hi]) = self.bounds_world() else {
            return 0..0;
        };
        let x0 = column[0] * 8 * cell;
        let z0 = column[1] * 8 * cell;
        let x1 = x0 + 8 * cell - 1;
        let z1 = z0 + 8 * cell - 1;
        if x1 < lo[0] || x0 > hi[0] || z1 < lo[2] || z0 > hi[2] {
            return 0..0;
        }
        lo[1].div_euclid(8 * cell)..hi[1].div_euclid(8 * cell) + 1
    }

    fn fill_brick(&self, cell: i64, key: HorizonKey, out: &mut [u8]) {
        if cell == 1 {
            let Ok(k) = <[i16; 3]>::try_from(key.map(|v| i16::try_from(v).ok()).into_iter().collect::<Option<Vec<_>>>().unwrap_or_default()) else {
                return;
            };
            if let Some((brick, _)) = self.ground.brick_materials(k) {
                out.copy_from_slice(brick.raw());
            }
            return;
        }
        let [bx, by, bz] = key.map(|v| v * 8 * cell);
        let half = (cell / 2).max(0);
        for y in 0..8i64 {
            for z in 0..8i64 {
                for x in 0..8i64 {
                    // Sample the highest solid voxel inside each coarse cell column so ridges persist.
                    let wx = bx + x * cell + half;
                    let wz = bz + z * cell + half;
                    let wy0 = by + y * cell;
                    if let Some(chart)=&self.chart && chart.outside(wx,wz) {
                        if let Some((top,material))=chart.sample(wx,wz)
                            && wy0<=top && wy0+cell>top-chart.side/chart.samples {
                            out[(y*64+z*8+x) as usize]=material;
                        }
                        continue
                    }
                    let mut picked = 0u8;
                    for dy in (0..cell).rev() {
                        let (Ok(px), Ok(py), Ok(pz)) = (
                            i32::try_from(wx),
                            i32::try_from(wy0 + dy),
                            i32::try_from(wz),
                        ) else {
                            continue;
                        };
                        if let Some(m) = self.ground.material([px, py, pz])
                            && m != 0
                        {
                            picked = m;
                            break;
                        }
                    }
                    out[(y * 64 + z * 8 + x) as usize] = picked;
                }
            }
        }
    }
}

#[cfg(test)]
mod chart_tests {
    use super::*;
    #[test]
    fn chart_is_visible_only_at_horizon_resolution() {
        let mut backing=GroundBacking::new(Arc::new(Ground::default()));
        backing.set_chart([0;3],[[0,0],[16,16]],16,1,[([1,0],vec![(4,7)])].into_iter());
        let mut exact=[0;512];
        backing.fill_brick(1,[2,0,0],&mut exact);
        assert!(exact.iter().all(|&m|m==0));
        let mut far=[0;512];
        backing.fill_brick(2,[1,0,0],&mut far);
        assert!(far.contains(&7));
        assert_eq!(backing.site_at(17,0),None);
        assert!(backing.column_layers(1,[2,0]).is_empty());
    }
}
