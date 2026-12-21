use crate::edit::{Edit, SiteRule, reaching, touched, written};
use crate::lift::Materials;
use crate::store::{Baseline, SiteStore, deviating};
use crate::{Atlas, Result, SiteId};
use isometer_core::ground::{BRICK, Ground, Terrain};
use std::sync::Arc;
pub mod chart;
mod paged;
use paged::Paged;

#[derive(Clone, Debug)]
pub struct Volume {
    pub site: SiteId,
    pub min: [i64; 2],
    pub max: [i64; 2],
    pub datum: i64,
    pub materials: Materials,
    extent: i32,
    ground: Ground,
    columns: Option<Arc<Paged>>,
    pub chart: Option<Arc<chart::Chart>>,
}

struct Columns<'a> {
    rule: &'a SiteRule,
    tops: Vec<i64>,
    min: [i64; 2],
    wide: i64,
    extent: i64,
    datum: i64,
}

impl Columns<'_> {
    fn top(&self, gx: i32, gz: i32) -> Option<i64> {
        let x = i64::from(gx) + self.extent;
        let z = i64::from(gz) + self.extent;
        let deep = self.tops.len() as i64 / self.wide;
        (0..self.wide).contains(&x).then_some(())?;
        (0..deep).contains(&z).then(|| self.tops[(z * self.wide + x) as usize])
    }
}

impl Terrain for Columns<'_> {
    fn sea_level(&self, _extent: i32) -> i32 {
        (self.rule.water - self.datum) as i32
    }

    fn surface(&self, _extent: i32, x: i32, z: i32) -> i32 {
        self.top(x, z)
            .map_or(-1, |top| (top.max(self.rule.water) - self.datum) as i32)
    }
}

fn brick_ceiling(datum: i64, top_brick: i64) -> i64 {
    datum + (top_brick + 1) * i64::from(BRICK)
}

impl Volume {
    pub fn lift<A: Atlas + ?Sized>(
        a: &A,
        site: SiteId,
        min: [i64; 2],
        max: [i64; 2],
        depth: i64,
        edits: &[(SiteId, Edit)],
    ) -> Result<Self> {
        let mut volume = Self::grown(a, site, min, max, depth)?;
        let m = volume.materials;
        let cells = touched(a, &reaching(a, site, edits)?, m, min, max, 1)?;
        volume.write(cells.into_iter().map(|(([x, z], y), m)| ([x, y, z], m)))?;
        volume.ground.drain_dirty();
        Ok(volume)
    }

    pub fn stored<A: Atlas + ?Sized>(
        a: &A,
        site: SiteId,
        min: [i64; 2],
        max: [i64; 2],
        depth: i64,
        store: &SiteStore<u8>,
    ) -> Result<Self> {
        let mut volume = Self::grown(a, site, min, max, depth)?;
        let baseline = Baseline::of(a, site)?;
        let mut cells = Vec::new();
        for ([x, z], runs) in deviating(store, &baseline, min, max) {
            for ([y0, y1], m) in runs {
                cells.extend((y0..y1).map(|y| ([x, y, z], m)));
            }
        }
        volume.write(cells)?;
        volume.ground.drain_dirty();
        Ok(volume)
    }

    fn grown<A: Atlas + ?Sized>(
        a: &A,
        site: SiteId,
        min: [i64; 2],
        max: [i64; 2],
        depth: i64,
    ) -> Result<Self> {
        let side = a.footprint().side as i64;
        if (0..2).any(|k| min[k] < 0 || max[k] > side || min[k] >= max[k]) {
            return Err("a window outside its site".into());
        }
        let rule = SiteRule::of(a, site)?;
        let m = rule.m;
        if [m.air, m.water, m.soil, m.rock].iter().any(|&id| id > isometer_core::ground::MAX_MATERIAL) {
            return Err("a material id past what Ground holds".into());
        }
        if m.air != isometer_core::ground::AIR {
            return Err("air that Ground would not read as empty".into());
        }
        let wide = max[0] - min[0];
        let mut tops = Vec::new();
        for z in min[1]..max[1] {
            for x in min[0]..max[0] {
                tops.push(rule.top(x, z));
            }
        }
        let lowest = tops.iter().min().copied().unwrap_or(0);
        let extent = (wide.max(max[1] - min[1]) / 2) as i32;
        let columns = Columns {
            rule: &rule,
            tops,
            min,
            wide,
            extent: i64::from(extent),
            datum: lowest - rule.soil - depth.max(0),
        };
        let ground = Ground::grow_with(&columns, extent, |gx, gz, depth| {
            let top = columns.top(gx, gz).unwrap_or(0);
            rule.rule(top, top.max(rule.water) - i64::from(depth))
        });
        Ok(Self {
            site,
            min: columns.min,
            max,
            datum: columns.datum,
            materials: m,
            extent,
            ground,
            columns: None,
            chart: None,
        })
    }

    pub fn apply<A: Atlas + ?Sized>(&mut self, a: &A, made_in: SiteId, edit: &Edit) -> Result<u32> {
        let mut cells = Vec::new();
        for copy in reaching(a, self.site, &[(made_in, edit.clone())])? {
            let [lo, hi] = copy.shape.extent(a)?;
            let held = copy.shape.held(a)?;
            for x in lo[0].max(self.min[0])..hi[0].min(self.max[0]) {
                for z in lo[2].max(self.min[1])..hi[2].min(self.max[1]) {
                    for ([y0, y1], material) in written(&copy, held, self.materials, x, z) {
                        cells.extend((y0..y1).map(|y| ([x, y, z], material)));
                    }
                }
            }
        }
        self.write(cells)
    }

    pub(crate) fn lay(&mut self, cells: Vec<([i64; 3], u8)>) -> Result<()> {
        let cells: Vec<_> = cells.into_iter().filter(|(at, _)| self.holds(at[0], at[2])).collect();
        match &mut self.columns {
            Some(paged) => {
                Arc::make_mut(paged).lay(&cells, self.datum)?;
                Ok(())
            },
            None => self.write(cells).map(|_| ()),
        }
    }

    fn write(&mut self, cells: impl IntoIterator<Item = ([i64; 3], u8)>) -> Result<u32> {
        if self.columns.is_some() { return Err("a paged volume is read-only; replay edits from its source".into()); }
        let voxels = cells.into_iter().map(|(at, m)| {
            if !self.dense_height(at[1]) {
                return Err("edit outside the dense volume's brick range".to_owned());
            }
            Ok((self.to_ground(at), m))
        }).collect::<Result<Vec<_>>>()?;
        self.ground
            .write(voxels)
            .map_err(|_| "an edit reaching below the window's datum".to_string())
    }

    fn dense_height(&self, y: i64) -> bool {
        let height = i128::from(y) - i128::from(self.datum);
        height >= 0 && i16::try_from(height / i128::from(BRICK)).is_ok()
    }

    pub fn to_ground(&self, [x, y, z]: [i64; 3]) -> [i32; 3] {
        let e = i64::from(self.extent);
        [
            (x - self.min[0] - e) as i32,
            (y - self.datum) as i32,
            (z - self.min[1] - e) as i32,
        ]
    }

    pub fn holds(&self, x: i64, z: i64) -> bool {
        (self.min[0]..self.max[0]).contains(&x) && (self.min[1]..self.max[1]).contains(&z)
    }

    pub fn material(&self, at: [i64; 3]) -> Option<u8> {
        if !self.holds(at[0], at[2]) {
            return None;
        }
        if let Some(p) = &self.columns { return Some(p.material(at)); }
        if !self.dense_height(at[1]) {
            return Some(if at[1] < self.datum { self.materials.rock } else { self.materials.air });
        }
        Some(self.ground.material(self.to_ground(at)).unwrap_or(self.materials.rock))
    }

    pub(crate) fn column(&self, x: i64, z: i64, [lo, hi]: [i64; 2]) -> Vec<([i64; 2], u8)> {
        if let Some(p) = &self.columns { return p.column(x, z, [lo, hi]); }
        let mut out: Vec<([i64; 2], u8)> = Vec::new();
        for y in lo..hi {
            let m = self.material([x, y, z]).unwrap_or(self.materials.rock);
            match out.last_mut() {
                Some((run, last)) if *last == m => run[1] = y + 1,
                _ => out.push(([y, y + 1], m)),
            }
        }
        out
    }

    pub fn water_spans(&self, x: i64, z: i64) -> Vec<[i64; 2]> {
        if !self.holds(x, z) { return Vec::new(); }
        self.column(x, z, [self.datum, self.ceiling()]).into_iter()
            .filter_map(|(span, m)| (m == self.materials.water).then_some(span))
            .collect()
    }

    pub fn ceiling(&self) -> i64 {
        if let Some(p) = &self.columns { return p.ceiling; }
        let top = self.ground.keys().map(|k| i64::from(k[1])).max().unwrap_or(0);
        brick_ceiling(self.datum, top)
    }

    pub fn ground(&self) -> &Ground {
        &self.ground
    }

    pub fn revision(&self) -> u64 {
        self.ground.revision()
    }

    pub fn drain_dirty(&mut self) -> Vec<[[i64; 3]; 2]> {
        let e = i64::from(self.extent);
        let b = i64::from(BRICK);
        self.ground
            .drain_dirty()
            .into_iter()
            .map(|k| {
                let lo = [
                    i64::from(k[0]) * b + self.min[0] + e,
                    i64::from(k[1]) * b + self.datum,
                    i64::from(k[2]) * b + self.min[1] + e,
                ];
                [lo, lo.map(|v| v + b)]
            })
            .collect()
    }

    pub fn same_cells(&self, other: &Volume) -> bool {
        let frame = |v: &Volume| (v.site, v.min, v.max, v.datum, v.extent);
        if frame(self) != frame(other) {
            return false;
        }
        if self.columns.is_some() || other.columns.is_some() {
            return self.columns == other.columns && self.chart == other.chart;
        }
        let air = [isometer_core::ground::AIR; (BRICK * BRICK * BRICK) as usize];
        fn raw<'a>(v: &'a Volume, k: [i16; 3], air: &'a [u8]) -> &'a [u8] {
            v.ground.brick_materials(k).map_or(air, |(b, _)| b.raw())
        }
        let keys: std::collections::BTreeSet<_> =
            self.ground.keys().chain(other.ground.keys()).collect();
        keys.into_iter().all(|k| raw(self, k, &air) == raw(other, k, &air))
    }
}
