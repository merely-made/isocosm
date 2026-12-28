use cubecl::client::Client;
use cubecl::prelude::*;
use cubecl::server::Handle;
use cubecl::wgpu::{RuntimeOptions, WgpuDevice, WgpuSetup, try_init_device};

use super::{Packed, RECORD, SUB, TURN, WORDS};

const CUBE: u32 = 64;
/// Minimum dirty occlusion words before dispatching the CubeCL kernel over CPU.
pub const MIN_WORDS_FOR_GPU: usize = 16 * WORDS;

#[cube(launch_unchecked)]
fn compose_words(
    bricks: &[i32],
    ground: &[u32],
    movers: &[i32],
    cells: &[u32],
    out: &mut [u32],
    words: u32,
    count: u32,
) {
    let at = ABSOLUTE_POS;
    if at < words as usize {
        let b = at / 16;
        let w = at % 16;
        let bx = bricks[b * 4];
        let by = bricks[b * 4 + 1];
        let bz = bricks[b * 4 + 2];
        let mut bits = ground[at];
        for mover in 0..count {
            let m = mover as usize * 24;
            for bit in 0..32u32 {
                let index = i32::cast_from(w as u32 * 32 + bit);
                let cx = bx * 8 + (index & 7);
                let cy = by * 8 + ((index >> 3) & 7);
                let cz = bz * 8 + (index >> 6);
                let inside_x = cx >= movers[m + 15] && cx <= movers[m + 18];
                let inside_y = cy >= movers[m + 16] && cy <= movers[m + 19];
                let inside_z = cz >= movers[m + 17] && cz <= movers[m + 20];
                if inside_x && inside_y && inside_z {
                    let dx = cx * 16 + 8 - movers[m + 9];
                    let dy = cy * 16 + 8 - movers[m + 10];
                    let dz = cz * 16 + 8 - movers[m + 11];
                    let lx = movers[m] * dx + movers[m + 1] * dy + movers[m + 2] * dz;
                    let ly = movers[m + 3] * dx + movers[m + 4] * dy + movers[m + 5] * dz;
                    let lz = movers[m + 6] * dx + movers[m + 7] * dy + movers[m + 8] * dz;
                    let turn = 16384i32;
                    let in_x = lx >= 0 && lx < movers[m + 12] * turn;
                    let in_y = ly >= 0 && ly < movers[m + 13] * turn;
                    let in_z = lz >= 0 && lz < movers[m + 14] * turn;
                    if in_x && in_y && in_z {
                        let start = movers[m + 21];
                        if start < 0 {
                            bits |= 1u32 << bit;
                        } else {
                            let sx = movers[m + 12] / 16;
                            let sy = movers[m + 13] / 16;
                            let i = (lx >> 18) + sx * ((ly >> 18) + sy * (lz >> 18));
                            let word = cells[u32::cast_from(start + (i >> 5)) as usize];
                            if (word >> u32::cast_from(i & 31)) & 1u32 == 1u32 {
                                bits |= 1u32 << bit;
                            }
                        }
                    }
                }
            }
        }
        out[at] = bits;
    }
}

#[derive(Clone)]
pub struct Cache {
    client: Client,
}

impl Cache {
    pub fn new(device: WgpuDevice) -> Self {
        Self {
            client: cubecl::Device::from(device).client(),
        }
    }

    /// Attach CubeCL to an existing `wgpu::Device`/`Queue` setup (register each
    /// setup once so no duplicate device is created).
    pub fn from_setup(setup: WgpuSetup) -> Result<Self, String> {
        let device = try_init_device(setup, RuntimeOptions::default())
            .map_err(|error| format!("cubecl shared wgpu device: {error:?}"))?;
        Ok(Self::new(device))
    }

    pub fn compose(&self, packed: &Packed) -> Option<Handle> {
        let words = packed.bricks.len() * WORDS;
        if words == 0 {
            return None;
        }
        const _: () = assert!(RECORD == 24 && SUB == 16 && TURN == 1 << 14 && WORDS == 16);
        let count = packed.movers.len() / RECORD;
        let movers = if packed.movers.is_empty() {
            vec![0; RECORD]
        } else {
            packed.movers.clone()
        };
        let bricks = self
            .client
            .create_from_slice(bytemuck::cast_slice(&packed.bricks));
        let ground = self
            .client
            .create_from_slice(bytemuck::cast_slice(&packed.ground));
        let records = self.client.create_from_slice(bytemuck::cast_slice(&movers));
        let cells = self
            .client
            .create_from_slice(bytemuck::cast_slice(&packed.cells));
        let out = self.client.empty(words * 4);
        unsafe {
            compose_words::launch_unchecked(
                &self.client,
                CubeCount::Static((words as u32).div_ceil(CUBE), 1, 1),
                CubeDim::new_1d(CUBE),
                BufferArg::from_raw_parts(bricks, packed.bricks.len() * 4),
                BufferArg::from_raw_parts(ground, packed.ground.len()),
                BufferArg::from_raw_parts(records, movers.len()),
                BufferArg::from_raw_parts(cells, packed.cells.len()),
                BufferArg::from_raw_parts(out.clone(), words),
                words as u32,
                count as u32,
            );
        }
        Some(out)
    }

    pub fn read(&self, handle: Handle) -> Vec<u32> {
        let bytes = self.client.read_one(handle).expect("occlusion readback");
        bytemuck::cast_slice(&bytes).to_vec()
    }
}
