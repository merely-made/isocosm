use isometer_mesh::Volume;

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
