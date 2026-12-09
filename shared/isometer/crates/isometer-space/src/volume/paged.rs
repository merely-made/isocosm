// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The same column and edit rules without materializing the whole window.
use super::*;
use isometer_core::hunk::HunkContent;
use std::collections::BTreeMap;

/// An edit reaching the window, with the content a content shape names and
/// the cells it can touch, resolved once when the volume is paged.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Held { edit: Edit, content: Option<HunkContent>, extent: [[i64; 3]; 2] }

impl Held {
    fn written(&self, m: Materials, x: i64, z: i64) -> Vec<([i64; 2], u8)> {
        written(&self.edit, self.content.as_ref(), m, x, z)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Paged {
    rule:SiteRule, edits:Vec<Held>, pub ceiling:i64,
    columns:Option<([i64;2],usize,Vec<i64>)>,
    /// A store's cells that differ from the baseline, as runs per column
    /// (case 1312); empty for a volume paged over edits.
    stored:BTreeMap<[i64;2],Vec<([i64;2],u8)>>,
}
impl Paged {
    fn top(&self,x:i64,z:i64) -> i64 {
        self.columns.as_ref().map_or_else(|| self.rule.top(x,z),|(min,width,tops)|
            tops[(z-min[1]) as usize*width+(x-min[0]) as usize])
    }
    pub(super) fn material(&self, [x,y,z]:[i64;3]) -> u8 {
        if let Some((_, m)) = self.stored.get(&[x,z]).and_then(|runs| runs.iter().find(|(r, _)| (r[0]..r[1]).contains(&y))) {
            return *m;
        }
        for edit in self.edits.iter().rev() {
            if let Some((_, m)) = edit.written(self.rule.m,x,z).into_iter().find(|(r, _)| (r[0]..r[1]).contains(&y)) {
                return m;
            }
        }
        self.rule.rule(self.top(x,z),y)
    }
    /// The column's runs over `[lo, hi)`: the rule's rock, soil, water and
    /// air, each edit laid over them in order.
    pub(super) fn column(&self, x:i64, z:i64, [lo,hi]:[i64;2]) -> Vec<([i64;2],u8)> {
        let (top,r) = (self.top(x,z),&self.rule);
        let mut out = vec![([i64::MIN,top-r.soil+1],r.m.rock), ([top-r.soil+1,top+1],r.m.soil),
            ([top+1,r.water+1],r.m.water), ([top.max(r.water)+1,i64::MAX],r.m.air)];
        out.retain(|(s,_)| s[0]<s[1]);
        for edit in &self.edits {
            for (span, m) in edit.written(r.m,x,z) { lay(&mut out,span,m); }
        }
        for &(span, m) in self.stored.get(&[x,z]).into_iter().flatten() { lay(&mut out,span,m); }
        let mut clipped: Vec<([i64;2],u8)> = Vec::new();
        for (s,m) in out {
            let s = [s[0].max(lo),s[1].min(hi)];
            if s[0]>=s[1] { continue; }
            match clipped.last_mut() {
                Some((run,last)) if *last==m && run[1]==s[0] => run[1]=s[1],
                _ => clipped.push((s,m)),
            }
        }
        clipped
    }
    fn surface(&self, x: i64, z: i64, datum: i64) -> Option<i64> {
        if self.edits.is_empty() && !self.stored.contains_key(&[x, z]) {
            return Some(self.top(x, z).max(self.rule.water));
        }
        self.column(x, z, [datum, self.ceiling]).into_iter().rev()
            .find(|(_, m)| *m != self.rule.m.air).map(|(span, _)| span[1] - 1)
    }

    /// Dense replay starts from the raised terrain and applies the final
    /// material of every touched cell in one write. Above that terrain only
    /// surviving non-air edits allocate bricks. A write below the datum fails.
    fn replay_ceiling(&self, min: [i64; 2], max: [i64; 2], datum: i64, mut high: i64) -> Result<i64> {
        for runs in self.stored.values() {
            for ([bottom, end], m) in runs {
                if *bottom < datum { return Err("a stored cell below the window's datum".into()); }
                if *m != self.rule.m.air { high = high.max(end - 1); }
            }
        }
        for edit in &self.edits {
            let [lo, hi] = edit.extent;
            let raises = edit.edit.op.material(self.rule.m) != Some(self.rule.m.air);
            if lo[1] >= datum && (!raises || hi[1] <= high + 1) { continue; }
            for z in lo[2].max(min[1])..hi[2].min(max[1]) {
                for x in lo[0].max(min[0])..hi[0].min(max[0]) {
                    for ([bottom, end], _) in edit.written(self.rule.m, x, z) {
                        if bottom < datum { return Err("an edit reaching below the window's datum".into()); }
                        if raises && end > high + 1
                            && let Some((span, _)) = self.column(x, z, [bottom.max(high + 1), end])
                                .into_iter().rev().find(|(_, m)| *m != self.rule.m.air) {
                            high = span[1] - 1;
                        }
                    }
                }
            }
        }
        let brick = i64::from(BRICK);
        Ok(brick_ceiling(datum, (high - datum).div_euclid(brick)))
    }
}

impl Paged {
    /// Lays cells over the stored runs, raising the ceiling to the highest
    /// solid one.
    pub(super) fn lay(&mut self, cells: &[([i64; 3], u8)], datum: i64) -> Result<()> {
        let mut high = None::<i64>;
        for &([x, y, z], m) in cells {
            if y < datum { return Err("a laid cell below the window's datum".into()); }
            lay(self.stored.entry([x, z]).or_default(), [y, y + 1], m);
            if m != self.rule.m.air { high = Some(high.map_or(y, |h| h.max(y))); }
        }
        if let Some(high) = high.filter(|h| *h + 1 > self.ceiling) {
            self.ceiling = brick_ceiling(datum, (high - datum).div_euclid(i64::from(BRICK)));
        }
        Ok(())
    }
}

/// Lays `m` over `[a, b)` in sorted, disjoint runs.
fn lay(out:&mut Vec<([i64;2],u8)>, [a,b]:[i64;2], m:u8) {
    if a>=b { return; }
    let mut next = Vec::with_capacity(out.len()+2);
    for &(s,was) in out.iter() {
        if s[0]<a.min(s[1]) { next.push(([s[0],a.min(s[1])],was)); }
        if b.max(s[0])<s[1] { next.push(([b.max(s[0]),s[1]],was)); }
    }
    next.push(([a,b],m));
    next.sort_unstable_by_key(|(s,_)| s[0]);
    *out = next;
}

impl Volume {
    pub fn is_paged(&self) -> bool { self.columns.is_some() }
    /// An exact read-only volume backed by the existing column rules and edits.
    /// `ground()` is an empty projection; consumers page its materials on demand.
    pub fn paged<A: Atlas + ?Sized>(a:&A, site:SiteId, min:[i64;2],max:[i64;2],depth:i64,
        edits:&[(SiteId,Edit)]) -> Result<Self> {
        Self::paged_with(a, site, min, max, depth, edits, true)
    }
    pub(super) fn paged_with<A: Atlas + ?Sized>(
        a: &A,
        site: SiteId,
        min: [i64; 2],
        max: [i64; 2],
        depth: i64,
        edits: &[(SiteId, Edit)],
        cache_heights: bool,
    ) -> Result<Self> {
        Self::paged_over(a, site, min, max, depth, edits, None, cache_heights)
    }

    /// An exact read-only volume over the column rule and `store`'s
    /// deviations (case 1312); nothing is replayed.
    pub fn paged_stored<A: Atlas + ?Sized>(a:&A, site:SiteId, min:[i64;2],max:[i64;2],depth:i64,
        store:&SiteStore<u8>) -> Result<Self> {
        Self::paged_over(a, site, min, max, depth, &[], Some(store), true)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn paged_over<A: Atlas + ?Sized>(
        a: &A,
        site: SiteId,
        min: [i64; 2],
        max: [i64; 2],
        depth: i64,
        edits: &[(SiteId, Edit)],
        store: Option<&SiteStore<u8>>,
        cache_heights: bool,
    ) -> Result<Self> {
        let side = a.footprint().side as i64;
        if (0..2).any(|k| min[k]<0 || min[k]>=max[k] || max[k]>side) {
            return Err("a window outside its site".into());
        }
        let rule = SiteRule::of(a,site)?;
        let materials = rule.m;
        if materials.air != isometer_core::ground::AIR || [materials.air,materials.water,materials.soil,materials.rock]
            .iter().any(|m|*m>isometer_core::ground::MAX_MATERIAL) {
            return Err("paged materials exceed Ground's material contract".into());
        }
        let width=(max[0]-min[0]) as usize;
        let count = width.checked_mul((max[1] - min[1]) as usize);
        // Fine physical windows keep one height per column, never all the
        // water/rock voxels beneath it. Wider display windows remain procedural.
        let (columns, [low, high]) =
            if let Some(count) = count.filter(|n| cache_heights && *n <= 256 * 256) {
                let mut tops = Vec::with_capacity(count);
                for z in min[1]..max[1] {
                    for x in min[0]..max[0] {
                        tops.push(rule.top(x, z));
                    }
                }
                let bounds = [*tops.iter().min().unwrap(), *tops.iter().max().unwrap()];
                (Some((min, width, tops)), bounds)
            } else {
                (None, rule.heights(min, max))
            };
        let mut held = Vec::new();
        for edit in reaching(a, site, edits) {
            let [lo, hi] = edit.shape.extent(a)?;
            if lo[0] < max[0] && hi[0] > min[0] && lo[2] < max[1] && hi[2] > min[1] {
                let content = edit.shape.held(a)?.cloned();
                held.push(Held { edit, content, extent: [lo, hi] });
            }
        }
        let edits = held;
        let datum = low - rule.soil - depth.max(0);
        let extent = ((max[0] - min[0]).max(max[1] - min[1]) / 2) as i32;
        let ground = Ground::empty(extent, (rule.water - datum) as i32);
        let high = high.max(rule.water);
        let stored = match store {
            Some(store) => deviating(store, &Baseline::of(a, site)?, min, max),
            None => BTreeMap::new(),
        };
        let mut paged = Paged { rule, edits, ceiling: 0, columns, stored };
        paged.ceiling = paged.replay_ceiling(min, max, datum, high)?;
        Ok(Self {
            site,
            min,
            max,
            datum,
            materials,
            extent,
            ground,
            chart: None,
            columns: Some(Arc::new(paged)),
        })
    }

    /// One displayed brick column, sampling the highest occupied material in
    /// each interval. An unedited column evaluates its lattice just once.
    pub fn brick_column(&self, x: i64, z: i64, bottom: i64, cell: i64) -> [u8; 8] {
        debug_assert!(cell > 0 && self.holds(x, z));
        if let Some(p) = &self.columns
            && p.edits.is_empty()
            && !p.stored.contains_key(&[x, z])
        {
            let solid = p.top(x, z);
            let surface = solid.max(p.rule.water);
            return std::array::from_fn(|i| {
                let lo = bottom + i as i64 * cell;
                let y = (lo + cell - 1).min(surface);
                if y >= lo.max(self.datum) {
                    p.rule.rule(solid, y)
                } else {
                    self.materials.air
                }
            });
        }
        let mut result = [self.materials.air; 8];
        for ([lo, hi], material) in self.column(x, z, [bottom.max(self.datum), bottom + 8 * cell]) {
            if material != self.materials.air {
                result[((lo - bottom) / cell) as usize..=((hi - 1 - bottom) / cell) as usize]
                    .fill(material);
            }
        }
        result
    }

    /// Highest occupied cell, including water and edits, in site coordinates.
    pub fn surface(&self,x:i64,z:i64) -> Option<i64> {
        if !self.holds(x,z) { return None; }
        if let Some(p) = &self.columns { return p.surface(x,z,self.datum); }
        let [gx,_,gz] = self.to_ground([x,self.datum,z]);
        self.ground.surface(gx,gz).map(|y| self.datum+i64::from(y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fixture::Grid,edit::{Op,Shape}};
    #[test]
    fn paged_columns_match_realized_voxels_with_water_and_border_edits() {
        let a=Grid::drawn(17,2,2,64,false);
        let edits=vec![(0,Edit {op:Op::Carve,shape:Shape::Box {min:[24,10,24],max:[31,35,31]}}),
            (0,Edit {op:Op::Fill(3),shape:Shape::Sphere {centre:[30,28,30],radius:3}}),
            (1,Edit {op:Op::Fill(2),shape:Shape::Box {min:[-2,30,24],max:[2,34,29]}})];
        for site in [0,1] {
            let v=Volume::lift(&a,site,[24,24],[36,36],8,&edits).unwrap();
            let p=Volume::paged(&a,site,[24,24],[36,36],8,&edits).unwrap();
            assert_eq!(p.ground().brick_count(),0);
            for x in 24..36 { for z in 24..36 {
                assert_eq!(p.surface(x,z),v.surface(x,z));
                for y in v.datum..v.ceiling()+3 {
                    assert_eq!(p.material([x,y,z]),v.material([x,y,z]),"{site} {x} {y} {z}");
                }
            } }
        }
    }
}

#[cfg(test)]
#[path = "paged_tests.rs"]
mod admission_tests;
