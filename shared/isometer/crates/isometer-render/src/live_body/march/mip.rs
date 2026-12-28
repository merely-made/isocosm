use isometer_mesh::Volume;

pub(in crate::live_body) fn reduce(volume: &Volume, weights: Option<&[u64; 256]>) -> Volume {
    let size = volume.size.map(|n| n.div_ceil(2).max(1));
    let thin_volume = volume.size.iter().any(|&n| n <= 4);
    let mut voxels = vec![0u8; (size[0] * size[1] * size[2]) as usize];
    for z in 0..size[2] {
        for y in 0..size[1] {
            for x in 0..size[0] {
                let mut sums = [0u64; 256];
                let mut solid_children = 0u32;
                for (dx, dy, dz) in (0..8).map(|i| (i & 1, (i >> 1) & 1, i >> 2)) {
                    let m = volume.get(2 * x + dx, 2 * y + dy, 2 * z + dz);
                    if m != 0 {
                        solid_children += 1;
                        sums[usize::from(m)] += weights.map_or(1, |w| w[usize::from(m)].max(1));
                    }
                }
                if solid_children == 0 {
                    continue;
                }
                // Preserve porous foliage crowns and contoured silhouettes instead of AnySolid
                // bloat, while keeping 1..2-voxel thin limbs/twigs connected when isolated.
                let keep = if solid_children >= 3 || thin_volume {
                    true
                } else {
                    let mut near_solid = 0u32;
                    for nz in -1i32..=2 {
                        for ny in -1i32..=2 {
                            for nx in -1i32..=2 {
                                let coord = [
                                    i64::from(2 * x) + i64::from(nx),
                                    i64::from(2 * y) + i64::from(ny),
                                    i64::from(2 * z) + i64::from(nz),
                                ];
                                if volume.get_signed(coord) != 0 {
                                    near_solid += 1;
                                }
                            }
                        }
                    }
                    near_solid <= 7
                };
                if keep {
                    let best = (1..256).fold(0usize, |b, m| if sums[m] > sums[b] { m } else { b });
                    voxels[(x + y * size[0] + z * size[0] * size[1]) as usize] = best as u8;
                }
            }
        }
    }
    Volume::new(size, voxels).expect("sized above")
}
