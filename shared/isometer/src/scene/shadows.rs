use std::collections::{BTreeMap, BTreeSet};

use isometer_lens::BrickMap;
use isometer_mesh::{PartMesh, Quad};
use isometer_render::light::LightBlock;
use isometer_render::live_body::{LiveBody, part_transform};
use isometer_render::shadow::{ShadowBrick, ShadowMap};

use crate::occlusion::{Bits, Mover, Occlusion, WORDS};

// The pointer table already selected the brick. Read its 64 rows directly
// instead of doing a world-to-brick lookup for each of the 512 cells.
fn occupancy(terrain: &BrickMap, slot: u32) -> Option<Bits> {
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
                mask |= u32::from(material != 0) << dx;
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
    resident: Option<Resident>,
}

struct Resident {
    volume: Occlusion,
    map: ShadowMap,
    laid: BTreeMap<[i64; 3], u32>,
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
            let Some([low, high]) = body.mesh.mesh_for(placement.volume).and_then(filled) else { continue };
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
            for k in 0..3 {
                let axis = [0, 1, 2].map(|r| box_to_cells[k][r]);
                let length = axis.iter().map(|v| v * v).sum::<f32>().sqrt();
                if length > 0.0 && size[k] * length < 1.0 {
                    sides[k] = 1.0 / length;
                    for r in 0..3 {
                        box_to_cells[3][r] -= axis[r] * (sides[k] - size[k]) / 2.0;
                    }
                }
            }
            out.extend(Mover::part(box_to_cells, sides));
        }
    }
    out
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
                movers: Vec::new(),
            });
            whole = true;
        }
        let resident = self.resident.as_mut()?;
        if resident.volume.ring() != (low, high) {
            resident.volume.set_ring(low, high).ok()?;
            whole = true;
        }
        let changed: Option<BTreeSet<u32>> = changed.map(|slots| slots.iter().copied().collect());
        let mut now = BTreeMap::new();
        for (index, slot) in shared.pointers().iter().enumerate().filter(|(_, slot)| **slot != 0) {
            let index = index as u32;
            let at = [index % extent[0], index / extent[0] % extent[1], index / (extent[0] * extent[1])];
            now.insert([0, 1, 2].map(|k| low[k] + i64::from(at[k])), *slot);
        }
        for (brick, slot) in &now {
            let same = resident.laid.get(brick) == Some(slot)
                && changed.as_ref().is_some_and(|changed| !changed.contains(slot));
            if !same {
                resident.volume.lay_brick(*brick, occupancy(terrain, *slot)?);
            }
        }
        for brick in resident.laid.keys().filter(|brick| !now.contains_key(*brick)) {
            resident.volume.lay_brick(*brick, [0; WORDS]);
        }
        resident.laid = now;
        let movers = movers(bodies, cell);
        let moved = movers != resident.movers;
        if whole || moved || resident.volume.unsettled() {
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
        let Self { device, queue, tracer, map, bodies: layer, light, shadows, .. } = self;
        let lights: Vec<&LightBlock> = std::iter::once(&*light).chain(bodies).collect();
        let resident = match (map, cell) {
            (Some(map), Some(cell)) if shadows.wanted(&lights) => shadows
                .prepare(
                    device, queue, map, changed,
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
        layer.set_shadows(resident.as_ref().map(|(_, world)| world));
    }
}

#[cfg(test)]
mod tests;
