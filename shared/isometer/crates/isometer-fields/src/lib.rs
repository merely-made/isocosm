// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The cell grain on the device (destructible volumes brief §11.5; field
//! substrate brief §7 and §11): the fall, level and spread passes of
//! `isometer_space::cells` as CubeCL kernels, a thread a cell, over planes
//! kept resident between ticks.
//!
//! **Definition.** The CPU reference is the definition and the sim's state
//! is the record; these planes are a cache of that state. Every pass is
//! the reference's own integer steps as a gather, so its planes equal the
//! reference's bit for bit, and a plane dropped is rebuilt from state by
//! [`Kernels::upload`] with nothing lost. A host registers its wgpu device
//! with CubeCL once and hands the registered device here, as the
//! occlusion cache does.

use cubecl::client::Client;
use cubecl::prelude::*;
use cubecl::server::Handle;
use cubecl::wgpu::WgpuDevice;
use isometer_space::cells::{BRICK, CellRules, Moved, Window};

mod passes;
mod sha;
#[cfg(test)]
mod tests;

/// Threads a cube.
const CUBE: u32 = 64;

/// A window's planes on the device, a `u32` a cell each.
pub struct Planes {
    bricks: Vec<[i64; 3]>,
    neighbours: Vec<[i32; 6]>,
    cells: usize,
    brick_coords: Handle,
    neighbour_plane: Handle,
    ground: Handle,
    material: Handle,
    fluid: Handle,
    amount: Handle,
    heat: Handle,
    burning: Handle,
    emit: Handle,
}

/// The rules' tables on the device.
pub struct RulePlanes {
    full: Handle,
    gas: Handle,
    ignition: Handle,
    burn_heat: Handle,
    held: u32,
    cooling: u32,
}

/// The kernels and their client.
#[derive(Clone)]
pub struct Kernels {
    client: Client,
    k: Handle,
}

fn widen(v: &[u8]) -> Vec<u32> {
    v.iter().map(|b| u32::from(*b)).collect()
}

fn narrow(v: &[u32]) -> Vec<u8> {
    v.iter()
        .map(|b| u8::try_from(*b).unwrap_or(u8::MAX))
        .collect()
}

/// Cubes for `n` threads.
fn cubes(n: usize) -> CubeCount {
    CubeCount::Static(u32::try_from(n).unwrap_or(u32::MAX).div_ceil(CUBE), 1, 1)
}

/// Cells as a kernel scalar.
fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

impl Kernels {
    /// Kernels on a device the host registered with CubeCL.
    pub fn new(device: WgpuDevice) -> Self {
        let client = cubecl::Device::from(device).client();
        let k = client.create_from_slice(bytemuck::cast_slice(&sha::K));
        Self { client, k }
    }

    fn put_u32(&self, v: &[u32]) -> Handle {
        self.client.create_from_slice(bytemuck::cast_slice(v))
    }

    fn put_i32(&self, v: &[i32]) -> Handle {
        self.client.create_from_slice(bytemuck::cast_slice(v))
    }

    fn get(&self, h: &Handle) -> Vec<u32> {
        let bytes = self
            .client
            .read_one(h.clone())
            .expect("cell plane readback");
        bytemuck::cast_slice(&bytes).to_vec()
    }

    /// The rules' tables, uploaded once a rules change.
    pub fn rules(&self, r: &CellRules) -> RulePlanes {
        let pad = |v: Vec<u32>| {
            let mut v = v;
            v.resize(256, 0);
            v
        };
        RulePlanes {
            full: self.put_u32(&pad(r.full.clone())),
            gas: self.put_u32(&pad(r.gas.iter().map(|g| u32::from(*g)).collect())),
            ignition: self.put_u32(&{
                let mut v: Vec<u32> = r
                    .ignition
                    .iter()
                    .map(|i| i.map_or(256, u32::from))
                    .collect();
                v.resize(256, 256);
                v
            }),
            burn_heat: self.put_u32(&pad(widen(&r.burn_heat))),
            held: u32::from(r.held),
            cooling: u32::from(r.cooling),
        }
    }

    /// The window's planes, built from state.
    pub fn upload(&self, w: &Window) -> Planes {
        let coords: Vec<i32> = w
            .bricks
            .iter()
            .flat_map(|b| b.map(|c| i32::try_from(c).unwrap_or(0)))
            .collect();
        let neighbours: Vec<i32> = w.neighbours.iter().flatten().copied().collect();
        Planes {
            bricks: w.bricks.clone(),
            neighbours: w.neighbours.clone(),
            cells: w.amount.len(),
            brick_coords: self.put_i32(if coords.is_empty() { &[0] } else { &coords }),
            neighbour_plane: self.put_i32(if neighbours.is_empty() {
                &[0]
            } else {
                &neighbours
            }),
            ground: self.put_u32(&widen(&w.ground)),
            material: self.put_u32(&widen(&w.material)),
            fluid: self.put_u32(&widen(&w.fluid)),
            amount: self.put_u32(&w.amount),
            heat: self.put_u32(&widen(&w.heat)),
            burning: self.put_u32(&widen(&w.burning)),
            emit: self.put_u32(&w.emit.iter().map(|e| u32::from(*e)).collect::<Vec<_>>()),
        }
    }

    /// The planes read back as a window.
    pub fn download(&self, p: &Planes) -> Window {
        Window {
            bricks: p.bricks.clone(),
            neighbours: p.neighbours.clone(),
            ground: narrow(&self.get(&p.ground)),
            material: narrow(&self.get(&p.material)),
            fluid: narrow(&self.get(&p.fluid)),
            amount: self.get(&p.amount),
            heat: narrow(&self.get(&p.heat)),
            burning: narrow(&self.get(&p.burning)),
            emit: self
                .get(&p.emit)
                .iter()
                .map(|e| u16::try_from(*e).unwrap_or(u16::MAX))
                .collect(),
        }
    }

    /// Sets this tick's emitter heat, offset by `EMIT_ZERO`.
    pub fn set_emit(&self, p: &mut Planes, emit: &[u16]) {
        p.emit = self.put_u32(&emit.iter().map(|e| u32::from(*e)).collect::<Vec<_>>());
    }

    fn moved(&self, p: &Planes, held: u32, moved: &Handle, credit: &Handle) -> Moved {
        let mut out = Moved {
            bricks: vec![false; p.bricks.len()],
            ..Moved::default()
        };
        let (moved, credit) = (self.get(moved), self.get(credit));
        for c in 0..p.cells {
            out.bricks[c / BRICK] |= moved[c] != 0;
            if credit[c] > 0 {
                *out.credited
                    .entry(u8::try_from(held).unwrap_or(0))
                    .or_default() += u64::from(credit[c]);
            }
        }
        out
    }

    /// The reference's [`isometer_space::cells::fall`].
    pub fn fall(&self, p: &mut Planes, r: &RulePlanes, rises: bool) -> Moved {
        let n = p.cells;
        let (fluid, amount, moved, credit) = (
            self.client.empty(n * 4),
            self.client.empty(n * 4),
            self.client.empty(n * 4),
            self.client.empty(n * 4),
        );
        // SAFETY: every buffer is sized to its declared length (cells,
        // bricks × 6, 256 a table) and the kernel guards its thread index by
        // `cells`, so no access is out of bounds.
        unsafe {
            passes::fall_kernel::launch_unchecked(
                &self.client,
                cubes(n),
                CubeDim::new_1d(CUBE),
                BufferArg::from_raw_parts(p.ground.clone(), n),
                BufferArg::from_raw_parts(p.fluid.clone(), n),
                BufferArg::from_raw_parts(p.amount.clone(), n),
                BufferArg::from_raw_parts(p.neighbour_plane.clone(), p.bricks.len() * 6),
                BufferArg::from_raw_parts(r.full.clone(), 256),
                BufferArg::from_raw_parts(r.gas.clone(), 256),
                BufferArg::from_raw_parts(fluid.clone(), n),
                BufferArg::from_raw_parts(amount.clone(), n),
                BufferArg::from_raw_parts(moved.clone(), n),
                BufferArg::from_raw_parts(credit.clone(), n),
                r.held,
                u32::from(rises),
                count(n),
            );
        }
        p.fluid = fluid;
        p.amount = amount;
        self.moved(p, r.held, &moved, &credit)
    }

    /// The reference's [`isometer_space::cells::level`].
    pub fn level(&self, p: &mut Planes, r: &RulePlanes, tick: u64) -> Moved {
        let n = p.cells;
        let order = isometer_space::cells::order(tick);
        let packed = order.iter().enumerate().fold(0u32, |acc, (k, d)| {
            acc | (u32::try_from(*d).unwrap_or(0) << (8 * k))
        });
        let (fluid, amount, moved, credit) = (
            self.client.empty(n * 4),
            self.client.empty(n * 4),
            self.client.empty(n * 4),
            self.client.empty(n * 4),
        );
        // SAFETY: as `fall`: buffers sized to their lengths, threads guarded
        // by `cells`.
        unsafe {
            passes::level_kernel::launch_unchecked(
                &self.client,
                cubes(n),
                CubeDim::new_1d(CUBE),
                BufferArg::from_raw_parts(p.ground.clone(), n),
                BufferArg::from_raw_parts(p.fluid.clone(), n),
                BufferArg::from_raw_parts(p.amount.clone(), n),
                BufferArg::from_raw_parts(p.neighbour_plane.clone(), p.bricks.len() * 6),
                BufferArg::from_raw_parts(r.full.clone(), 256),
                BufferArg::from_raw_parts(fluid.clone(), n),
                BufferArg::from_raw_parts(amount.clone(), n),
                BufferArg::from_raw_parts(moved.clone(), n),
                BufferArg::from_raw_parts(credit.clone(), n),
                r.held,
                packed,
                count(n),
            );
        }
        p.fluid = fluid;
        p.amount = amount;
        self.moved(p, r.held, &moved, &credit)
    }

    /// The reference's [`isometer_space::cells::spread`]: the cells that
    /// caught.
    pub fn spread(&self, p: &mut Planes, r: &RulePlanes, seed: u64, tick: u64) -> Vec<usize> {
        let n = p.cells;
        let (heat, burning, caught) = (
            self.client.empty(n * 4),
            self.client.empty(n * 4),
            self.client.empty(n * 4),
        );
        let lo = |v: u64| (v & 0xffff_ffff) as u32;
        let hi = |v: u64| (v >> 32) as u32;
        // SAFETY: as `fall`; the round constants are 64 words.
        unsafe {
            passes::spread_kernel::launch_unchecked(
                &self.client,
                cubes(n),
                CubeDim::new_1d(CUBE),
                BufferArg::from_raw_parts(p.brick_coords.clone(), p.bricks.len().max(1) * 3),
                BufferArg::from_raw_parts(p.ground.clone(), n),
                BufferArg::from_raw_parts(p.material.clone(), n),
                BufferArg::from_raw_parts(p.heat.clone(), n),
                BufferArg::from_raw_parts(p.burning.clone(), n),
                BufferArg::from_raw_parts(p.emit.clone(), n),
                BufferArg::from_raw_parts(p.neighbour_plane.clone(), p.bricks.len() * 6),
                BufferArg::from_raw_parts(r.ignition.clone(), 256),
                BufferArg::from_raw_parts(r.burn_heat.clone(), 256),
                BufferArg::from_raw_parts(self.k.clone(), 64),
                BufferArg::from_raw_parts(heat.clone(), n),
                BufferArg::from_raw_parts(burning.clone(), n),
                BufferArg::from_raw_parts(caught.clone(), n),
                r.cooling,
                lo(seed),
                hi(seed),
                lo(tick),
                hi(tick),
                count(n),
            );
        }
        p.heat = heat;
        p.burning = burning;
        self.get(&caught)
            .iter()
            .enumerate()
            .filter_map(|(c, v)| (*v != 0).then_some(c))
            .collect()
    }
}
