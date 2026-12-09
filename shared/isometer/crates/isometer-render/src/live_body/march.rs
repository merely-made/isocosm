// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The march (destructible volumes brief §10, the hunks plan's H9): each
//! content's voxels as 8³ bricks in a content atlas with a pointer grid per
//! content, counted by the instances drawing it, so identical content draws
//! from one upload; an instanced box per placement whose fragment stage walks
//! the grid with modulus's walk and writes `frag_depth`. A content that does
//! not fit draws from its coarser mip; one with no level resident is listed
//! for the host's sprite and draws its greedy mesh meanwhile.

use std::sync::Arc;

use glam::{Mat4, Vec3, Vec4};

use isometer_mesh::Volume;
use modulus::{AtlasLimits, BRICK_EDGE, BrickProjectionRevision, BrickTraceSpace, ContentMap};

use super::*;

mod gpu;
mod mip;

pub(super) use gpu::MarchGpu;

/// How the live pass draws a volume.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BodyGeometry {
    /// An instanced box walked by the march.
    #[default]
    March,
    /// The greedy mesh the march replaced.
    Mesh,
}

/// The march's budgets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarchSettings {
    /// Bytes the content atlas may take, held to what the device's 3D
    /// texture edge allows (Presentation 5's 8 MiB by default).
    pub atlas_bytes: u64,
    /// Pointer cells a side of the largest page: the hunk size cap over 8.
    pub page_edge: u32,
    /// Pointer cells a side of the pool, a power-of-two multiple of
    /// `page_edge`.
    pub pool_edge: u32,
    /// Mip levels kept below each content as its fallback.
    pub mips: u8,
}

impl Default for MarchSettings {
    fn default() -> Self {
        Self {
            atlas_bytes: 8 << 20,
            page_edge: 8,
            pool_edge: 64,
            mips: 2,
        }
    }
}

/// One placement as the march draws it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, PartialEq)]
pub(super) struct MarchInstance {
    pub model: [[f32; 4]; 4],
    pub tint: [f32; 4],
    pub expression: [f32; 4],
    pub expression_tail: [f32; 4],
    /// The camera's eye in the content's level-0 voxels, homogeneous: a
    /// point for a perspective camera, the view ray (w = 0) for an
    /// orthographic one.
    pub view: [f32; 4],
    /// The pointer page's texel origin; the damage seed.
    pub base: [u32; 4],
    /// The pointer grid in bricks; the level walked.
    pub grid: [u32; 4],
    /// The content's size in level-0 voxels; the hidden share's bits.
    pub size: [u32; 4],
}

/// A content's derived address at mip `level` (0 is its own).
pub(super) fn level_address(address: [u8; 32], level: u8) -> [u8; 32] {
    if level == 0 {
        return address;
    }
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"isometer-render march mip");
    h.update(address);
    h.update([level]);
    h.finalize().into()
}

/// Bricks a side of `size` voxels.
pub(super) fn grid_of(size: [u32; 3]) -> [u32; 3] {
    size.map(|n| n.div_ceil(BRICK_EDGE).max(1))
}

/// Each grid brick of `volume`, in modulus's Y-Z-X order with X contiguous;
/// an all-air brick is all zero, which takes no slot.
pub(super) fn bricks(volume: &Volume) -> BTreeMap<[u32; 3], Vec<u8>> {
    let edge = BRICK_EDGE;
    let grid = grid_of(volume.size);
    let mut out = BTreeMap::new();
    for bz in 0..grid[2] {
        for by in 0..grid[1] {
            for bx in 0..grid[0] {
                let mut brick = vec![0u8; (edge * edge * edge) as usize];
                for y in 0..edge {
                    for z in 0..edge {
                        for x in 0..edge {
                            let at = [bx * edge + x, by * edge + y, bz * edge + z];
                            if (0..3).any(|k| at[k] >= volume.size[k]) {
                                continue;
                            }
                            brick[((y * edge + z) * edge + x) as usize] =
                                volume.get(at[0], at[1], at[2]);
                        }
                    }
                }
                out.insert([bx, by, bz], brick);
            }
        }
    }
    out
}

/// The eye of `clip_from_world`, homogeneous: the point every view ray
/// leaves under a perspective camera, or (w = 0) the direction clip depth
/// grows along under an orthographic one.
pub(super) fn view_eye(clip_from_world: [[f32; 4]; 4]) -> Vec4 {
    let eye = Mat4::from_cols_array_2d(&clip_from_world).inverse() * Vec4::Z;
    if eye.w.abs() <= 1e-7 * eye.truncate().length() {
        eye.truncate().extend(0.0)
    } else {
        eye
    }
}

/// What one content resolved to this frame: the level drawn and its space.
#[derive(Clone, Copy, Debug)]
pub(super) struct Resolved {
    pub level: u8,
    pub space: BrickTraceSpace,
}

/// The march's CPU side: the content map, the mips and the bricks waiting
/// to load.
pub(super) struct MarchContents {
    pub map: ContentMap,
    revision: u64,
    settings: MarchSettings,
    mips: BTreeMap<([u8; 32], u8), Arc<Volume>>,
    /// Weights by material for a mip's most massive voxel; `None` counts.
    pub weights: Option<Box<[u64; 256]>>,
    /// Contents resident after the last retarget, in priority order. Those a
    /// frame does not want stay behind its own at the lowest priority, so
    /// one that leaves and returns, or the next bake's, needs no upload
    /// while the atlas has room.
    kept: Vec<([u8; 32], Arc<Volume>)>,
}

impl MarchContents {
    pub(super) fn new(
        settings: MarchSettings,
        max_texture_dimension_3d: u32,
    ) -> Result<Self, modulus::BrickMapError> {
        let limits = AtlasLimits {
            max_texture_dimension_3d,
            max_atlas_bytes: settings.atlas_bytes,
        };
        let bricks = limits.max_bricks();
        let map = ContentMap::with_limits(
            BrickProjectionRevision(0),
            0,
            bricks,
            settings.page_edge,
            settings.pool_edge.min(max_texture_dimension_3d),
            limits,
        )?;
        Ok(Self {
            map,
            revision: 0,
            settings,
            mips: BTreeMap::new(),
            weights: None,
            kept: Vec::new(),
        })
    }

    /// The volume of `address` at `level`, reduced from `volume`.
    fn level(&mut self, address: [u8; 32], volume: &Arc<Volume>, level: u8) -> Arc<Volume> {
        if level == 0 {
            return Arc::clone(volume);
        }
        if let Some(v) = self.mips.get(&(address, level)) {
            return Arc::clone(v);
        }
        let finer = self.level(address, volume, level - 1);
        let reduced = Arc::new(mip::reduce(&finer, self.weights.as_deref()));
        self.mips.insert((address, level), Arc::clone(&reduced));
        reduced
    }

    /// The levels of `address` worth a page: its own, and each coarser one
    /// while it spans fewer bricks than the last (a content of one brick has
    /// no mip).
    fn chain(&mut self, address: [u8; 32], volume: &Arc<Volume>) -> Vec<(u8, Arc<Volume>)> {
        let bricks = |v: &Volume| grid_of(v.size).iter().product::<u32>();
        let mut chain = vec![(0, Arc::clone(volume))];
        for level in 1..=self.settings.mips {
            let v = self.level(address, volume, level);
            if bricks(&v) >= bricks(&chain[chain.len() - 1].1) {
                break;
            }
            chain.push((level, v));
        }
        chain
    }

    /// Makes `wanted` resident, nearest first, coarsest level first, each
    /// drawn at its finest level resident; contents kept from earlier frames
    /// follow, finest first, and are the first evicted. Returns each wanted
    /// content's resolved level and the addresses newly loaded, whose pointer
    /// pages and slots need uploading.
    pub(super) fn retarget(
        &mut self,
        wanted: &[([u8; 32], Arc<Volume>)],
    ) -> Result<(BTreeMap<[u8; 32], Resolved>, Vec<[u8; 32]>), modulus::BrickMapError> {
        let page = self.settings.page_edge;
        let mut levels: Vec<([u8; 32], u8, [u8; 32], Arc<Volume>)> = Vec::new();
        // Coarsest first: every content keeps its coarsest mip, and each finer
        // level fills what room is left, nearest first, so the farthest
        // content's own level is the first to go.
        let kept: Vec<_> = std::mem::take(&mut self.kept)
            .into_iter()
            .filter(|(a, _)| !wanted.iter().any(|(w, _)| w == a))
            .collect();
        let chains: Vec<Vec<(u8, Arc<Volume>)>> =
            wanted.iter().map(|(a, v)| self.chain(*a, v)).collect();
        for level in (0..=self.settings.mips).rev() {
            for ((address, _), chain) in wanted.iter().zip(&chains) {
                if let Some((_, v)) = chain
                    .iter()
                    .find(|(l, v)| *l == level && grid_of(v.size).iter().all(|g| *g <= page))
                {
                    levels.push((
                        *address,
                        level,
                        level_address(*address, level),
                        Arc::clone(v),
                    ));
                }
            }
        }
        // A kept content holds only the levels already resident: nothing
        // loads for a content no frame wants.
        for level in 0..=self.settings.mips {
            for (address, volume) in &kept {
                let key = level_address(*address, level);
                if self.map.space(key).is_some() {
                    levels.push((*address, level, key, self.level(*address, volume, level)));
                }
            }
        }
        let mut pending: BTreeMap<[u8; 32], BTreeMap<[u32; 3], Vec<u8>>> = BTreeMap::new();
        for (_, _, key, v) in &levels {
            if self.map.space(*key).is_none() {
                pending.entry(*key).or_insert_with(|| bricks(v));
            }
        }
        let loaded = self.map.retarget(
            BrickProjectionRevision(self.revision + 1),
            levels.iter().map(|(_, _, key, v)| (*key, grid_of(v.size))),
            |key, at| {
                pending
                    .get(&key)
                    .and_then(|b| b.get(&at))
                    .map(Vec::as_slice)
            },
        )?;
        self.revision = self.revision.max(self.map.projection_revision().0);
        let mut resolved: BTreeMap<[u8; 32], Resolved> = BTreeMap::new();
        for (address, level, key, _) in &levels {
            if let Some(space) = self.map.space(*key)
                && resolved.get(address).is_none_or(|r| r.level > *level)
            {
                resolved.insert(
                    *address,
                    Resolved {
                        level: *level,
                        space,
                    },
                );
            }
        }
        self.kept = wanted
            .iter()
            .chain(&kept)
            .filter(|(a, _)| resolved.contains_key(a))
            .cloned()
            .collect();
        self.mips.retain(|(a, _), _| resolved.contains_key(a));
        resolved.retain(|a, _| wanted.iter().any(|(w, _)| w == a));
        Ok((resolved, loaded))
    }
}

/// A part's damage as the march hides it (brief §8): a seed the host keys
/// by (body, part, wound count), and the share of its voxels hidden.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartDamage {
    pub part: PartId,
    pub seed: u32,
    pub hidden: f32,
}

/// What the march took of a frame: the volumes it draws and its runs, each
/// a palette offset and an instance range.
#[derive(Default)]
pub(super) struct Marched {
    pub volumes: BTreeSet<[u8; 32]>,
    pub runs: Vec<(u32, std::ops::Range<u32>)>,
}

impl LiveBodyRenderer {
    /// Draws through the march every placement whose content has voxels and
    /// a resident level: loads what is new, writes the frame's instances
    /// front to back, and lists each content with no level resident.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn march_frame(
        &mut self,
        device: &wgpu::Device,
        queue: Option<&wgpu::Queue>,
        encoder: &mut wgpu::CommandEncoder,
        clip_from_world: [[f32; 4]; 4],
        bodies: &[LiveBody<'_>],
        slots: &[u32],
        lanes: &[[f32; 2]],
        stats: &mut BodyDrawStats,
    ) -> Marched {
        self.unresident.clear();
        let Some((contents, gpu)) = self
            .march
            .as_mut()
            .filter(|_| self.geometry == BodyGeometry::March)
        else {
            return Marched::default();
        };
        let clip = Mat4::from_cols_array_2d(&clip_from_world);
        let eye = view_eye(clip_from_world);
        let mut placed = Vec::new();
        let mut nearest: BTreeMap<[u8; 32], (f32, Arc<Volume>)> = BTreeMap::new();
        for (index, body) in bodies.iter().enumerate() {
            for placement in body.mesh.placements.iter().filter(|_| body.skin.is_none()) {
                let Some(voxels) = body
                    .mesh
                    .mesh_for(placement.volume)
                    .and_then(|m| m.voxels.clone())
                else {
                    continue;
                };
                let model = model_matrix(*body, placement.yaw, placement.pivot, placement.pivot_at);
                let centre = Vec3::from_array(voxels.size.map(|n| n as f32 * 0.5));
                let depth = clip.project_point3(model.transform_point3(centre)).z;
                let near = nearest
                    .entry(placement.volume.0)
                    .or_insert((depth, Arc::clone(&voxels)));
                near.0 = near.0.min(depth);
                placed.push((index, placement, model, depth, voxels.size));
            }
        }
        let mut wanted: Vec<_> = nearest
            .iter()
            .map(|(a, (d, v))| (*d, *a, Arc::clone(v)))
            .collect();
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let wanted: Vec<([u8; 32], Arc<Volume>)> =
            wanted.into_iter().map(|(_, a, v)| (a, v)).collect();
        let Ok((resolved, loaded)) = contents.retarget(&wanted) else {
            self.unresident
                .extend(wanted.iter().map(|(a, _)| VolumeRef(*a)));
            return Marched::default();
        };
        stats.march_upload_bytes = gpu.upload(device, queue, encoder, contents, &loaded);
        stats.march_loads = loaded.len();
        self.unresident.extend(
            wanted
                .iter()
                .filter(|(a, _)| !resolved.contains_key(a))
                .map(|(a, _)| VolumeRef(*a)),
        );
        let mut drawn: Vec<(u32, f32, MarchInstance)> = Vec::new();
        for (index, placement, model, depth, size) in placed {
            let Some(r) = resolved.get(&placement.volume.0) else {
                continue;
            };
            let body = bodies[index];
            let appearance = materials::part_appearance(body, placement.part);
            let mut tail = appearance.expression_tail;
            tail[1] = lanes[index][0];
            tail[2] = lanes[index][1];
            let local = model.inverse() * eye;
            let damage = body.damage.iter().find(|d| d.part == placement.part);
            drawn.push((
                slots[index],
                depth,
                MarchInstance {
                    model: model.to_cols_array_2d(),
                    tint: appearance.tint,
                    expression: appearance.expression,
                    expression_tail: tail,
                    view: local.to_array(),
                    base: [
                        r.space.pointer_base[0],
                        r.space.pointer_base[1],
                        r.space.pointer_base[2],
                        damage.map_or(0, |d| d.seed),
                    ],
                    grid: [
                        r.space.pointer_extent[0],
                        r.space.pointer_extent[1],
                        r.space.pointer_extent[2],
                        u32::from(r.level),
                    ],
                    size: [
                        size[0],
                        size[1],
                        size[2],
                        damage.map_or(0.0, |d| d.hidden.clamp(0.0, 1.0)).to_bits(),
                    ],
                },
            ));
        }
        // Writing depth turns early rejection off, so draw front to back.
        drawn.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut marched = Marched::default();
        marched.volumes = resolved.keys().copied().collect();
        for (i, (slot, _, _)) in drawn.iter().enumerate() {
            let at = i as u32;
            match marched.runs.last_mut() {
                Some((offset, range)) if *offset == PaletteTable::offset(*slot) => {
                    range.end = at + 1
                },
                _ => marched.runs.push((PaletteTable::offset(*slot), at..at + 1)),
            }
        }
        let instances: Vec<MarchInstance> = drawn.into_iter().map(|(_, _, i)| i).collect();
        stats.instance_upload_bytes += gpu.write_instances(device, queue, encoder, &instances);
        stats.marched = instances.len();
        stats.instances += instances.len();
        stats.draw_parts += instances.len();
        stats.unresident = self.unresident.len();
        marched
    }
}

/// What a pick through the march found: the body, its part, the voxel in
/// the part's own voxels (at the level drawn, scaled back), its material,
/// and the world distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarchHit {
    pub body: usize,
    pub part: PartId,
    pub voxel: [i32; 3],
    pub material: u8,
    pub distance: f32,
}

impl LiveBodyRenderer {
    /// The nearest voxel along a world ray among the drawn contents resident
    /// in the march, walked by modulus's CPU walk in each thing's own frame
    /// (brief §10, Stack 7): the voxel the pixel shows. Content not resident
    /// is the quad pick's (`pick_bodies`).
    pub fn pick_marched(
        &self,
        bodies: &[LiveBody<'_>],
        origin: [f32; 3],
        direction: [f32; 3],
        far: f32,
    ) -> Option<MarchHit> {
        let (contents, _) = self.march.as_ref()?;
        let origin = Vec3::from_array(origin);
        let mut best: Option<MarchHit> = None;
        for (index, body) in bodies.iter().enumerate() {
            for placement in &body.mesh.placements {
                let address = placement.volume.0;
                let Some(level) = (0..=contents.settings.mips)
                    .find(|l| contents.map.space(level_address(address, *l)).is_some())
                else {
                    continue;
                };
                let model = model_matrix(*body, placement.yaw, placement.pivot, placement.pivot_at);
                let inverse = model.inverse();
                let unit = (1u32 << level) as f32;
                let eye = inverse.transform_point3(origin) / unit;
                let d = inverse.transform_vector3(Vec3::from_array(direction));
                let trace = contents.map.trace(
                    level_address(address, level),
                    eye.to_array(),
                    d.to_array(),
                    far / unit,
                );
                let Some(modulus::BrickTrace::Hit(hit)) = trace else {
                    continue;
                };
                let local = (eye + d * hit.t) * unit;
                let distance = (model.transform_point3(local) - origin).length();
                if best.is_none_or(|b| distance < b.distance) {
                    best = Some(MarchHit {
                        body: index,
                        part: placement.part,
                        voxel: hit.voxel.map(|v| v << level),
                        material: hit.material,
                        distance,
                    });
                }
            }
        }
        best
    }
}

#[cfg(test)]
#[path = "march_tests.rs"]
pub(super) mod tests;

#[cfg(test)]
#[path = "march_rubble_tests.rs"]
mod rubble_tests;
