// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A content's mips by 2³ reduction, the most massive material winning, as
//! terrain's grains reduce (brief §10, Presentation 2).

use isometer_mesh::Volume;

/// `volume` halved on each axis, rounding up: each voxel the material of its
/// up to eight children whose summed weight is greatest (ties to the lower
/// id), air only where all are air. `weights` by material; `None` counts.
pub(in crate::live_body) fn reduce(volume: &Volume, weights: Option<&[u64; 256]>) -> Volume {
    let size = volume.size.map(|n| n.div_ceil(2).max(1));
    let mut voxels = vec![0u8; (size[0] * size[1] * size[2]) as usize];
    for z in 0..size[2] {
        for y in 0..size[1] {
            for x in 0..size[0] {
                let mut sums = [0u64; 256];
                for (dx, dy, dz) in (0..8).map(|i| (i & 1, (i >> 1) & 1, i >> 2)) {
                    let m = volume.get(2 * x + dx, 2 * y + dy, 2 * z + dz);
                    if m != 0 {
                        sums[usize::from(m)] += weights.map_or(1, |w| w[usize::from(m)].max(1));
                    }
                }
                let best = (1..256).fold(0usize, |b, m| if sums[m] > sums[b] { m } else { b });
                voxels[(x + y * size[0] + z * size[0] * size[1]) as usize] = best as u8;
            }
        }
    }
    Volume::new(size, voxels).expect("sized above")
}
