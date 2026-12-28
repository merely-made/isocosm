use std::collections::{BTreeMap, BTreeSet};

use isometer_lens::BrickMap;
use isometer_mesh::{PartMesh, Quad};
use isometer_render::light::LightBlock;
use isometer_render::live_body::{LiveBody, part_transform};
use isometer_render::shadow::{ShadowBrick, ShadowMap};

use crate::occlusion::{Bits, Mover, Occlusion, SPAN, WORDS};

// The pointer table already selected the brick. Read its 64 rows directly
// instead of doing a world-to-brick lookup for each of the 512 cells.
// Water materials (in `water_mask`) remain transparent so sunlight reaches riverbeds.
#[cfg(test)]
fn occupancy(terrain: &BrickMap, slot: u32) -> Option<Bits> {
    occupancy_masked(terrain, slot, 0)
}

fn occupancy_masked(terrain: &BrickMap, slot: u32, water_mask: u64) -> Option<Bits> {
    let map = terrain.shared();
    let [x, y, z] = map.atlas_slot_origin(slot)?.map(|v| v as usize);
    let [width, height, _] = map.atlas_extent().map(|v| v as usize);
    let mut bits = [0; WORDS];
    for dz in 0..8 {
        for dy in 0..8 {
            let start = ((z + dz) * height + y + dy) * width + x;
            let row = &map.atlas()[start..start + 8];
            let mut mask = 0u32;
            for (dx, &material) in row.iter().enumerate() {
                let is_water = material < 64 && ((water_mask >> material) & 1) != 0;
                mask |= u32::from(material != 0 && !is_water) << dx;
            }
            bits[dz * 2 + dy / 4] |= mask << ((dy % 4) * 8);
        }
    }
    Some(bits)
}

const WHOLE_UPLOAD: usize = 256;

#[derive(Default)]
pub(super) struct Shadows {
    pub(super) ambient: f32,
    #[cfg(feature = "cubecl")]
    pub(super) kernel: Option<crate::occlusion::kernel::Cache>,
    resident: Option<Resident>,
}

struct Resident {
    volume: Occlusion,
    map: ShadowMap,
    laid: BTreeMap<[i64; 3], u32>,
    water_mask: u64,
    movers: Vec<Mover>,
}

fn cast(lights: &[&LightBlock]) -> bool {
    lights.iter().any(|light| {
        light.sun.is_some_and(|sun| sun.casts_shadows) || light.points.iter().any(|p| p.casts_shadows)
    })
}

fn filled(mesh: &PartMesh) -> Option<[[f32; 3]; 2]> {
    let mut quads = mesh.quads.iter();
    let ends = |quad: &Quad| {
        let mut high = quad.origin;
        let (u, v) = [(1, 2), (0, 2), (0, 1)][usize::from(quad.axis)];
        high[u] += quad.size[0] as i32;
        high[v] += quad.size[1] as i32;
        [quad.origin, high]
    };
    let mut out = ends(quads.next()?);
    for quad in quads {
        let [low, high] = ends(quad);
        for k in 0..3 {
            out[0][k] = out[0][k].min(low[k]);
            out[1][k] = out[1][k].max(high[k]);
        }
    }
    Some(out.map(|end| end.map(|v| v as f32)))
}

fn movers<'a>(bodies: impl Iterator<Item = LiveBody<'a>>, cell: f32) -> Vec<Mover> {
    let mut out = Vec::new();
    for body in bodies {
        for placement in &body.mesh.placements {
            let Some(part_mesh) = body.mesh.mesh_for(placement.volume) else { continue };
            let Some([low, high]) = filled(part_mesh) else { continue };
            let Ok(mut box_to_cells) = part_transform(body, placement.part) else { continue };
            for column in &mut box_to_cells {
                for value in &mut column[..3] {
                    *value /= cell;
                }
            }
            for r in 0..3 {
                box_to_cells[3][r] += (0..3).map(|k| box_to_cells[k][r] * low[k]).sum::<f32>();
            }
            let size = [0, 1, 2].map(|k| high[k] - low[k]);
            let mut sides = size;
            let mut lengths = [0.0f32; 3];
            for k in 0..3 {
                let axis = [0, 1, 2].map(|r| box_to_cells[k][r]);
                let length = axis.iter().map(|v| v * v).sum::<f32>().sqrt();
                lengths[k] = length;
                if length > 0.0 && size[k] * length < 1.0 {
                    sides[k] = 1.0 / length;
                    for r in 0..3 {
                        box_to_cells[3][r] -= axis[r] * (sides[k] - size[k]) / 2.0;
                    }
                }
            }
            if let Some(mover) = part_voxel_mover(part_mesh, box_to_cells, low, high, size, sides, lengths) {
                out.push(mover);
            } else {
                out.extend(Mover::part(box_to_cells, sides));
            }
        }
    }
    out
}

fn part_voxel_mover(
    part_mesh: &PartMesh,
    box_to_cells: [[f32; 4]; 4],
    low: [f32; 3],
    high: [f32; 3],
    size: [f32; 3],
    sides: [f32; 3],
    lengths: [f32; 3],
) -> Option<Mover> {
    let voxels = part_mesh.voxels.as_deref()?;
    if lengths.iter().any(|&l| !l.is_finite() || l <= 0.0) {
        return None;
    }
    let world_sides = [0, 1, 2].map(|k| sides[k] * lengths[k]);
    if world_sides.iter().any(|&w| !w.is_finite() || w <= 0.0 || w > SPAN as f32) {
        return None;
    }
    let grid = world_sides.map(|w| w.ceil().clamp(1.0, SPAN as f32) as u32);
    let total_bits = (grid[0] as usize) * (grid[1] as usize) * (grid[2] as usize);
    let mut cells = vec![0u32; total_bits.div_ceil(32)];
    let pad = [0, 1, 2].map(|k| (sides[k] - size[k]) * 0.5);
    let scale = [0, 1, 2].map(|k| grid[k] as f32 / sides[k].max(1e-5));
    let lo_v = [0, 1, 2].map(|k| (low[k].floor() as i32).clamp(0, voxels.size[k] as i32));
    let hi_v = [0, 1, 2].map(|k| (high[k].ceil() as i32).clamp(0, voxels.size[k] as i32));
    let mut any_solid = false;
    for vz in lo_v[2]..hi_v[2] {
        let z0 = (((vz as f32 - low[2] + pad[2]) * scale[2]).floor() as i32).clamp(0, grid[2] as i32 - 1) as u32;
        let z1 = ((((vz + 1) as f32 - low[2] + pad[2]) * scale[2]).ceil() as i32).clamp(z0 as i32 + 1, grid[2] as i32) as u32;
        for vy in lo_v[1]..hi_v[1] {
            let y0 = (((vy as f32 - low[1] + pad[1]) * scale[1]).floor() as i32).clamp(0, grid[1] as i32 - 1) as u32;
            let y1 = ((((vy + 1) as f32 - low[1] + pad[1]) * scale[1]).ceil() as i32).clamp(y0 as i32 + 1, grid[1] as i32) as u32;
            for vx in lo_v[0]..hi_v[0] {
                if voxels.get(vx as u32, vy as u32, vz as u32) == 0 {
                    continue;
                }
                any_solid = true;
                let x0 = (((vx as f32 - low[0] + pad[0]) * scale[0]).floor() as i32).clamp(0, grid[0] as i32 - 1) as u32;
                let x1 = ((((vx + 1) as f32 - low[0] + pad[0]) * scale[0]).ceil() as i32).clamp(x0 as i32 + 1, grid[0] as i32) as u32;
                for bz in z0..z1 {
                    for by in y0..y1 {
                        for bx in x0..x1 {
                            let idx = (bx + grid[0] * (by + grid[1] * bz)) as usize;
                            cells[idx >> 5] |= 1u32 << (idx & 31);
                        }
                    }
                }
            }
        }
    }
    if !any_solid {
        return None;
    }
    Mover::part_voxels(box_to_cells, sides, grid, cells)
}

impl Shadows {
    pub(super) fn wanted(&self, lights: &[&LightBlock]) -> bool {
        self.ambient > 0.0 || cast(lights)
    }

    pub(super) fn clear(&mut self) {
        self.resident = None;
    }

    pub(super) fn prepare<'a>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        terrain: &BrickMap,
        water_mask: u64,
        changed: Option<&[u32]>,
        bodies: impl Iterator<Item = LiveBody<'a>>,
        cell: f32,
    ) -> Option<&ShadowMap> {
        let shared = terrain.shared();
        let extent = shared.pointer_extent();
        let low = shared.origin().map(i64::from);
        let high = [0, 1, 2].map(|k| low[k] + i64::from(extent[k]));
        let mut whole = false;
        if self.resident.as_ref().is_none_or(|r| r.map.bricks() != extent) {
            self.resident = Some(Resident {
                volume: Occlusion::new(low, high).ok()?,
                map: ShadowMap::new(device, extent)?,
                laid: BTreeMap::new(),
                water_mask,
                movers: Vec::new(),
            });
            whole = true;
        }
        let resident = self.resident.as_mut()?;
        if resident.volume.ring() != (low, high) {
            resident.volume.set_ring(low, high).ok()?;
            whole = true;
        }
        let mask_changed = resident.water_mask != water_mask;
        resident.water_mask = water_mask;
        let changed: Option<BTreeSet<u32>> = changed.map(|slots| slots.iter().copied().collect());
        let mut now = BTreeMap::new();
        for (index, slot) in shared.pointers().iter().enumerate().filter(|(_, slot)| **slot != 0) {
            let index = index as u32;
            let at = [index % extent[0], index / extent[0] % extent[1], index / (extent[0] * extent[1])];
            now.insert([0, 1, 2].map(|k| low[k] + i64::from(at[k])), *slot);
        }
        for (brick, slot) in &now {
            let same = !mask_changed
                && resident.laid.get(brick) == Some(slot)
                && changed.as_ref().is_some_and(|changed| !changed.contains(slot));
            if !same {
                resident.volume.lay_brick(*brick, occupancy_masked(terrain, *slot, water_mask)?);
            }
        }
        for brick in resident.laid.keys().filter(|brick| !now.contains_key(*brick)) {
            resident.volume.lay_brick(*brick, [0; WORDS]);
        }
        resident.laid = now;
        let movers = movers(bodies, cell);
        let moved = movers != resident.movers;
        if whole || moved || resident.volume.unsettled() {
            #[cfg(feature = "cubecl")]
            let (dirty, _) = resident
                .volume
                .compose_with_kernel(&movers, self.kernel.as_ref())
                .ok()?;
            #[cfg(not(feature = "cubecl"))]
            let (dirty, _) = resident.volume.compose(&movers).ok()?;
            resident.movers = movers;
            whole |= dirty.len() > WHOLE_UPLOAD;
            let bricks: Vec<[i64; 3]> = if whole { resident.volume.held() } else { dirty };
            let bricks: Vec<ShadowBrick> = bricks
                .into_iter()
                .map(|brick| ShadowBrick {
                    at: [0, 1, 2].map(|k| (brick[k] - low[k]) as u32),
                    ground: resident.volume.ground(brick),
                    movers: {
                        let (ground, all) = (resident.volume.ground(brick), resident.volume.brick(brick));
                        std::array::from_fn(|w| all[w] & !ground[w])
                    },
                })
                .collect();
            resident.map.write(queue, &bricks, whole);
        }
        resident.map.place(queue, low.map(|k| k as i32), cell, self.ambient);
        Some(&resident.map)
    }
}

impl super::Scene {
    pub(super) fn prepare_shadows(
        &mut self,
        host: &dyn super::SceneHost,
        bodies: Option<&LightBlock>,
        changed: Option<&[u32]>,
        cell: Option<f32>,
    ) {
        let Self { device, queue, tracer, page_tracer, map, terrain_palette, bodies: layer, light, shadows, .. } = self;
        let water_mask = terrain_palette.as_ref().map_or(0, isometer_lens::TerrainPalette::water_mask);
        let lights: Vec<&LightBlock> = std::iter::once(&*light).chain(bodies).collect();
        let resident = match (map, cell) {
            (Some(map), Some(cell)) if shadows.wanted(&lights) => shadows
                .prepare(
                    device, queue, map, water_mask, changed,
                    layer.render_bodies()
                        .filter(|(subject, _)| host.body_casts_shadow(*subject))
                        .map(|(_, live)| live),
                    cell,
                )
                .map(|map| (map.in_cells().clone(), map.in_world().clone())),
            _ => None,
        };
        if resident.is_none() {
            shadows.clear();
        }
        tracer.set_shadows(resident.as_ref().map(|(cells, _)| cells));
        page_tracer.set_shadows(resident.as_ref().map(|(cells, _)| cells));
        layer.set_shadows(resident.as_ref().map(|(_, world)| world));
    }
}

#[cfg(test)]
mod tests;
