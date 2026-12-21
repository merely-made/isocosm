use super::*;

pub(super) fn resident_atlas(
    client: ResidentClient,
    identity: &'static str,
    values: &[u8],
    extent: [u32; 3],
    revision: u64,
    read_epoch: u64,
) -> (ResidentChunk<&'static str>, PlaneId) {
    let shape = [extent[2] as usize, extent[1] as usize, extent[0] as usize];
    let plane = PlaneId::new("atlas_zyx").expect("valid plane name");
    let mut chunk = ResidentChunk::new(
        client,
        identity,
        ChunkBounds {
            origin: [0; 3],
            extent,
        },
        revision,
        ReadEpoch::new(read_epoch),
        vec![DirtyRegion {
            origin: [0; 3],
            extent,
        }],
    );
    chunk
        .insert_paged_plane(plane.clone(), PlaneClass::Exact, shape, values, PAGE_BYTES)
        .expect("resident exact atlas");
    (chunk, plane)
}

pub(super) fn changed_texels(
    before: &BrickMap,
    after: &BrickMap,
    [x, y, z]: [u32; 3],
) -> Vec<usize> {
    let [width, height, _] = after.atlas_extent();
    let mut changed = Vec::new();
    for layer in z..z + 8 {
        for row in y..y + 8 {
            let start =
                (layer as usize * height as usize + row as usize) * width as usize + x as usize;
            changed.extend((start..start + 8).filter(|&i| before.atlas()[i] != after.atlas()[i]));
        }
    }
    changed
}
