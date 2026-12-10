// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The form grammar (creature lineages brief §5 and §10; cases 1263, 1298,
//! 1299, 1303; hunks D8): what a part looks like inside its envelope, as
//! primitives read from its role, its shape name and the genes in its
//! scope. Integer throughout, so the voxels it fills hash alike on every
//! peer; it lives here, under the sim and the mesh both, because a severed
//! part's content is hashed into state.
//!
//! [`express`] holds the shape blocks. A block is written in the part's
//! own proportions: its three axes ranked long, mid and thin, a coordinate
//! at 1/[`GENE_UNIT`] of that axis's half-extent from the part's centre.
//! Radii are held to [`THIN`], so every block stays 6-connected. Each block
//! covers the joint ball about the part's centre, radius its thinnest
//! half-extent, except the tube and the shell, whose hollow is what their
//! name declares (ruling 494).
//!
//! A gene is `(key, value)`: a scalar at 1/[`GENE_UNIT`], a count as
//! itself, a flag as nonzero. Where a key repeats the last wins, so a
//! caller lists the widest scope first. A value outside what its block
//! reads is clamped; a key a block does not read is ignored.
//!
//! [`solid`] fills the primitives by case 1299's additive rule
//! ([`crate::hunk::fill`]) as one blend set, and keeps the largest
//! 6-connected component. A voxel carries the material slot and pattern
//! domain of a primitive it lies inside, trim over feature over bulk, so
//! the result does not depend on primitive order.

mod blocks;
mod named;
#[cfg(test)]
mod tests;

use crate::guarded::div_round;
use crate::hunk::{self, HunkContent, MOTION_SCALE, Prim, THIN};
use crate::plan::Role;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The grammar's version, part of every form address: a change to any
/// block's reading takes a new one.
pub const FORM_GRAMMAR_V2: u16 = 2;

/// One whole in a gene's fixed point, and one half-extent in a block's
/// coordinates.
pub const GENE_UNIT: i64 = 4096;

/// Neutral structural surface: bulk and stem tissue.
pub const MATERIAL_BODY: u8 = 240;
/// Neutral structural surface: limbs and tendrils.
pub const MATERIAL_LIMB: u8 = 241;
/// Neutral structural surface: leaves, plates and shells.
pub const MATERIAL_PLATE: u8 = 242;
/// Neutral structural surface: sensory bead or lens.
pub const MATERIAL_SENSOR: u8 = 243;
/// A dark structural seam, used on a limb's central joint plane.
pub const MATERIAL_JOINT: u8 = 244;
/// A pale structural edge, used sparingly on plate and sensor surfaces.
pub const MATERIAL_EDGE: u8 = 245;

/// A pattern domain: the part's bulk.
pub const DOMAIN_CORE: u8 = 0;
/// A pattern domain: what a block adds to the bulk (lobes, knobs, beads).
pub const DOMAIN_FEATURE: u8 = 1;
/// A pattern domain: spars, ribs, rims and teeth.
pub const DOMAIN_TRIM: u8 = 2;

/// One part's form: its primitives in part-local voxels at
/// 1/`MOTION_SCALE`, each with a material slot and a pattern domain, and
/// the blend `k` they sum under.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FormPart {
    pub prims: Vec<(Prim, u8, u8)>,
    pub blend: i64,
}

/// A block's working frame: the part's half-extents, its axes by rank, the
/// genes in scope, and the primitives so far.
struct Frame<'a> {
    /// Half-extents at 1/`MOTION_SCALE`, by axis; the centre is the same.
    h: [i64; 3],
    /// Axes from longest to thinnest, ties to the lower axis.
    ax: [usize; 3],
    genes: &'a [(String, i32)],
    seed: u64,
    prims: Vec<(Prim, u8, u8)>,
}

/// `v · f / GENE_UNIT`, rounded half away from zero.
fn frac(v: i64, f: i64) -> i64 {
    div_round(i128::from(v) * i128::from(f), i128::from(GENE_UNIT)) as i64
}

impl Frame<'_> {
    /// The half-extent of the axis ranked `rank` (0 long, 1 mid, 2 thin).
    fn half(&self, rank: usize) -> i64 {
        self.h[self.ax[rank]]
    }

    /// The rank of part axis `axis`.
    fn rank_of(&self, axis: usize) -> usize {
        self.ax.iter().position(|a| *a == axis).unwrap_or(0)
    }

    /// The part-local point at block coordinate `u`, `(long, mid, thin)`.
    fn at(&self, u: [i64; 3]) -> [i64; 3] {
        let mut p = self.h;
        for (rank, axis) in self.ax.into_iter().enumerate() {
            p[axis] = self.h[axis] + frac(self.h[axis], u[rank]);
        }
        p
    }

    /// The gene `key`, or `default`, held to `lo..=hi`.
    fn gene(&self, key: &str, default: i64, lo: i64, hi: i64) -> i64 {
        self.genes
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map_or(default, |(_, v)| i64::from(*v))
            .clamp(lo, hi)
    }

    /// A draw below `n` from the form seed, by `tag` and index.
    fn draw(&self, tag: &str, i: u64, n: u64) -> u64 {
        let mut hash = Sha256::new();
        hash.update(b"isometer.form.draw.v2");
        hash.update(self.seed.to_le_bytes());
        hash.update((tag.len() as u64).to_le_bytes());
        hash.update(tag.as_bytes());
        hash.update(i.to_le_bytes());
        let word = u64::from_le_bytes(hash.finalize()[..8].try_into().unwrap_or([0; 8]));
        word % n.max(1)
    }

    /// How far, in block coordinates along `rank`, a radius `r` reaches:
    /// what a centre keeps clear of the face to stay inside the envelope.
    fn inset(&self, rank: usize, r: i64) -> i64 {
        let h = i128::from(self.half(rank).max(1));
        let n = (i128::from(r) * i128::from(GENE_UNIT) + h - 1) / h;
        (n as i64).clamp(0, GENE_UNIT)
    }

    /// The farthest block coordinate along `rank` a centre of radius `r`
    /// may sit at.
    fn reach(&self, rank: usize, r: i64) -> i64 {
        GENE_UNIT - self.inset(rank, r)
    }

    /// The radius of the block's slimmer cross-section scaled by `girth`.
    fn slim(&self) -> i64 {
        let girth = self.gene("form:girth", GENE_UNIT, 1024, GENE_UNIT);
        frac(self.half(1).min(self.half(2)), girth).max(THIN)
    }

    fn ellipsoid(&mut self, c: [i64; 3], by_rank: [i64; 3], slot: u8, domain: u8) {
        let mut r = [THIN; 3];
        for (rank, axis) in self.ax.into_iter().enumerate() {
            r[axis] = by_rank[rank].max(THIN);
        }
        let c = self.at(c);
        self.prims.push((Prim::Ellipsoid { c, r }, slot, domain));
    }

    fn ball(&mut self, c: [i64; 3], r: i64, slot: u8, domain: u8) {
        self.ellipsoid(c, [r; 3], slot, domain);
    }

    fn cone(&mut self, a: [i64; 3], b: [i64; 3], ra: i64, rb: i64, slot: u8, domain: u8) {
        let (a, b) = (self.at(a), self.at(b));
        let (ra, rb) = (ra.max(THIN), rb.max(THIN));
        self.prims.push((Prim::Cone { a, b, ra, rb }, slot, domain));
    }

    fn plate(&mut self, p: [[i64; 3]; 3], thick: i64, slot: u8, domain: u8) {
        let p = p.map(|u| self.at(u));
        let thick = thick.max(2 * THIN);
        self.prims.push((Prim::Plate { p, thick }, slot, domain));
    }

    /// The joint ball (brief §5.2): the part covers a ball about its
    /// centre, radius its thinnest half-extent, in the block's own slot.
    fn joint(&mut self, slot: u8) {
        let j = self.half(2);
        self.ball([0; 3], j, slot, DOMAIN_CORE);
    }
}

/// The point `num / den` of the way from `a` to `b`, in block coordinates.
fn mix(a: [i64; 3], b: [i64; 3], num: i64, den: i64) -> [i64; 3] {
    let den = i128::from(den.max(1));
    [0, 1, 2].map(|k| {
        a[k] + div_round((i128::from(b[k]) - i128::from(a[k])) * i128::from(num), den) as i64
    })
}

/// `a` toward `b` by `num / den`, for radii.
fn ease(a: i64, b: i64, num: i64, den: i64) -> i64 {
    a + div_round(
        (i128::from(b) - i128::from(a)) * i128::from(num),
        i128::from(den.max(1)),
    ) as i64
}

/// A shape name as a block reads it: the `part-shape:` prefix dropped.
fn bare(shape: &str) -> &str {
    shape.strip_prefix("part-shape:").unwrap_or(shape)
}

/// The primitives of a part of `role` named `shape`, with half-extents
/// `half` in voxels, from the `genes` in its scope and the form `seed`.
/// An empty or unknown name reads as the role's own block. Each
/// half-extent is held to at least one voxel.
pub fn express(
    role: Role,
    shape: &str,
    half: [i32; 3],
    genes: &[(String, i32)],
    seed: u64,
) -> FormPart {
    let h = half.map(|v| i64::from(v.max(1)) * MOTION_SCALE);
    let mut ax = [0usize, 1, 2];
    ax.sort_by(|a, b| h[*b].cmp(&h[*a]).then(a.cmp(b)));
    let mut f = Frame {
        h,
        ax,
        genes,
        seed,
        prims: Vec::new(),
    };
    match bare(shape) {
        "lump" => blocks::lump(&mut f),
        "rod" => blocks::rod(&mut f),
        "sheet" => blocks::sheet(&mut f),
        "point" => blocks::point(&mut f),
        "branch" => blocks::branch(&mut f),
        "joint" => blocks::joint(&mut f),
        "tube" => blocks::tube(&mut f),
        "shell" => blocks::shell(&mut f),
        "snout" => named::snout(&mut f),
        "jaw" => named::jaw(&mut f),
        "ear" => named::ear(&mut f),
        "horn" => named::horn(&mut f),
        "wing" => named::wing(&mut f),
        "fin" => named::fin(&mut f),
        "crest" => named::crest(&mut f),
        "pincer" => named::pincer(&mut f),
        _ => match role {
            Role::Mass => blocks::lump(&mut f),
            Role::Limb => blocks::rod(&mut f),
            Role::Plate => blocks::sheet(&mut f),
            Role::Sensor => blocks::point(&mut f),
        },
    }
    // The blend is in voxels at 1/GENE_UNIT: half a voxel unless a gene
    // says otherwise.
    let blend = f.gene("form:blend", GENE_UNIT / 2, 256, 2 * GENE_UNIT);
    FormPart {
        prims: f.prims,
        blend: frac(MOTION_SCALE, blend),
    }
}

/// The part's solid voxels in house order (by `y`, then `z`, then `x`),
/// each with a material slot and a pattern domain: the fill of `part` in a
/// box of `2 · half`, its largest 6-connected component kept (ties to the
/// one holding the earliest voxel).
///
/// A voxel takes its slot and domain from the primitives its centre lies
/// inside: the highest domain among them, then the highest slot, so a
/// trim stamps over a feature and a feature over the bulk. A voxel only
/// the blend made solid takes the nearest primitive's, ties broken the
/// same way. Neither depends on primitive order.
pub fn solid(part: &FormPart, half: [i32; 3]) -> Vec<([u32; 3], u8, u8)> {
    let size = half.map(|h| 2 * h.max(1) as u32);
    let set: Vec<(Prim, u8)> = part.prims.iter().map(|(p, _, _)| (*p, 1)).collect();
    let filled = hunk::fill(size, &[set], part.blend);
    let blend = part.blend.max(1);
    let reach: Vec<[[i64; 3]; 2]> = part.prims.iter().map(|(p, _, _)| p.reach(blend)).collect();
    let cells: Vec<[u32; 3]> = filled.solid().map(|(v, _)| v).collect();
    let at = |v: [u32; 3]| ((v[1] * size[2] + v[2]) * size[0] + v[0]) as usize;
    // Label components by flood from each unlabelled voxel in house order.
    let mut label = vec![0u32; (size[0] * size[1] * size[2]) as usize];
    for v in &cells {
        label[at(*v)] = u32::MAX;
    }
    let mut best = (0usize, 0u32);
    let mut next = 0u32;
    let mut stack = Vec::new();
    for start in &cells {
        if label[at(*start)] != u32::MAX {
            continue;
        }
        next += 1;
        let mut count = 0usize;
        label[at(*start)] = next;
        stack.push(*start);
        while let Some(v) = stack.pop() {
            count += 1;
            for k in 0..3 {
                for step in [-1i64, 1] {
                    let c = i64::from(v[k]) + step;
                    if c < 0 || c >= i64::from(size[k]) {
                        continue;
                    }
                    let mut n = v;
                    n[k] = c as u32;
                    if label[at(n)] == u32::MAX {
                        label[at(n)] = next;
                        stack.push(n);
                    }
                }
            }
        }
        if count > best.0 {
            best = (count, next);
        }
    }
    cells
        .into_iter()
        .filter(|v| label[at(*v)] == best.1)
        .map(|v| {
            let (slot, domain) = leading(part, &reach, v);
            (v, slot, domain)
        })
        .collect()
}

/// The slot and domain voxel `v` takes (see [`solid`]). A solid voxel is
/// within the blend of some primitive, so one outside its `reach` is
/// neither held nor nearest.
fn leading(part: &FormPart, reach: &[[[i64; 3]; 2]], v: [u32; 3]) -> (u8, u8) {
    let p = v.map(|c| i64::from(c) * MOTION_SCALE + MOTION_SCALE / 2);
    let mut inside: Option<(u8, u8)> = None;
    let mut near: Option<(i64, (u8, u8))> = None;
    for ((prim, slot, domain), bounds) in part.prims.iter().zip(reach) {
        if !Prim::reaches(bounds, p) {
            continue;
        }
        let (d, kind) = (prim.distance(p), (*domain, *slot));
        if d <= 0 {
            inside = inside.max(Some(kind));
        } else if near.is_none_or(|(least, k)| d < least || (d == least && kind > k)) {
            near = Some((d, kind));
        }
    }
    let (domain, slot) = inside
        .or(near.map(|(_, kind)| kind))
        .unwrap_or((DOMAIN_CORE, MATERIAL_BODY));
    (slot, domain)
}

/// The part's voxels as hunk content, each voxel the `material` of its
/// slot and domain. A material of air, or one past the palette, is the
/// caller's to avoid: air leaves a hole and the palette's bound clamps.
pub fn content(part: &FormPart, half: [i32; 3], material: &dyn Fn(u8, u8) -> u8) -> HunkContent {
    let size = half.map(|h| 2 * h.max(1) as u32);
    let cells = solid(part, half);
    let at = |v: [u32; 3]| ((v[1] * size[2] + v[2]) * size[0] + v[0]) as usize;
    let mut grid = vec![crate::ground::AIR; (size[0] * size[1] * size[2]) as usize];
    for (v, slot, domain) in cells {
        grid[at(v)] = material(slot, domain);
    }
    HunkContent::from_fn(size, |v| grid[at(v)])
}

/// The address of a part's form (brief §5.1): a digest of the grammar
/// version, the role, the shape name, the half-extents, the genes in scope
/// (the last of each key, in key order) and the form seed. Parts whose
/// scoped genes agree share it, and so share one volume.
pub fn address(
    role: Role,
    shape: &str,
    half: [i32; 3],
    genes: &[(String, i32)],
    seed: u64,
) -> [u8; 32] {
    let scoped: std::collections::BTreeMap<&str, i32> =
        genes.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    let mut hash = Sha256::new();
    hash.update(b"isometer.form.address");
    hash.update(FORM_GRAMMAR_V2.to_le_bytes());
    hash.update([match role {
        Role::Mass => 0u8,
        Role::Limb => 1,
        Role::Plate => 2,
        Role::Sensor => 3,
    }]);
    let name = bare(shape);
    hash.update((name.len() as u64).to_le_bytes());
    hash.update(name.as_bytes());
    for h in half {
        hash.update(h.max(1).to_le_bytes());
    }
    hash.update((scoped.len() as u64).to_le_bytes());
    for (key, value) in scoped {
        hash.update((key.len() as u64).to_le_bytes());
        hash.update(key.as_bytes());
        hash.update(value.to_le_bytes());
    }
    hash.update(seed.to_le_bytes());
    hash.finalize().into()
}
