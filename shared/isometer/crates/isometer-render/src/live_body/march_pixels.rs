use super::*;

type Gpu = (wgpu::Device, wgpu::Queue);

pub(super) fn address(body: usize, voxel: [i32; 3]) -> u32 {
    assert!(body < 4 && voxel.iter().all(|n| (0..10).contains(n)));
    voxel
        .into_iter()
        .fold(body as u32, |a, n| 10 * a + n as u32)
}

pub(super) fn voxel_passes(gpu: &Gpu, camera: [[f32; 4]; 4], drawn: &[LiveBody<'_>]) -> [Shot; 4] {
    let mut colours = [[0; 3]; 9];
    for bits in 0..8 {
        colours[bits + 1] = [1, 2, 4].map(|mask| if bits & mask == 0 { 0 } else { 255 });
    }
    let mut live = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 8);
    std::array::from_fn(|pass| {
        let marked: Vec<_> = drawn
            .iter()
            .enumerate()
            .map(|(index, body)| {
                let part = &body.mesh.placements[0];
                let mesh = body.mesh.mesh_for(part.volume).unwrap();
                let mut v = mesh.voxels.as_deref().unwrap().clone();
                for x in 0..v.size[0] {
                    for y in 0..v.size[1] {
                        for z in 0..v.size[2] {
                            if v.get(x, y, z) != 0 {
                                let key = address(index, [x as i32, y as i32, z as i32]);
                                v.set(x, y, z, 1 + ((key >> (3 * pass)) & 7) as u8);
                            }
                        }
                    }
                }
                BodyMesh::single(VolumeRef::from_tag((4 * pass + index) as u8), &v)
            })
            .collect();
        let scene: Vec<_> = drawn
            .iter()
            .zip(&marked)
            .map(|(body, mesh)| LiveBody {
                mesh,
                palette: Some(MaterialPalette::new(&colours)),
                ..*body
            })
            .collect();
        let shot = shoot(gpu, &mut live, camera, &scene);
        assert_eq!(shot.stats.marched, drawn.len());
        shot
    })
}

pub(super) fn read(passes: &[Shot; 4], i: usize) -> u32 {
    let mut id = 0;
    for (pass, shot) in passes.iter().enumerate() {
        assert!(shot.depth[i] < 1.0, "missing address at pixel {i}");
        for channel in 0..3 {
            if shot.colour[i * 4 + channel] > 127 {
                id |= 1 << (pass * 3 + channel);
            }
        }
    }
    id
}

pub(super) fn coplanar_tie(
    gpu: &Gpu,
    mesh: &mut LiveBodyRenderer,
    march: &mut LiveBodyRenderer,
    camera: [[f32; 4]; 4],
    drawn: &[LiveBody<'_>],
    [a, b]: [&Shot; 2],
    i: usize,
) -> bool {
    let rgb = |s: &Shot| [0, 1, 2].map(|c| s.colour[4 * i + c]);
    let at_surface = |s: &Shot| s.depth[i] < 1.0 && (s.depth[i] - a.depth[i]).abs() < 1e-5;
    if !at_surface(a) || !at_surface(b) || rgb(a) == rgb(b) {
        return false;
    }
    let (mut found_a, mut found_b) = (false, false);
    for body in drawn {
        let one = std::slice::from_ref(body);
        let x = shoot(gpu, mesh, camera, one);
        let y = shoot(gpu, march, camera, one);
        if at_surface(&x) || at_surface(&y) {
            if !at_surface(&x) || !at_surface(&y) || rgb(&x) != rgb(&y) {
                return false;
            }
            found_a |= rgb(&x) == rgb(a);
            found_b |= rgb(&x) == rgb(b);
        }
    }
    found_a && found_b
}
