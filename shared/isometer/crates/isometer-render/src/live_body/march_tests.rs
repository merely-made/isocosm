// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H9 draws, on whatever adapter the machine has (a
//! software one where there is no card), each beside a control: the march
//! covers and depths drawn bodies as the greedy mesh did; identical content
//! loads once; it runs within WebGL2-class limits; a coarser mip stands in
//! for content that does not fit, and the mesh for content with no level;
//! the damage mask hides by its seed; a pick lands on the voxel the pixel
//! shows.

use super::*;
use crate::camera::Camera;
use isometer_core::{VolumeRef, Yaw};
use isometer_mesh::{BodyMesh, Volume};

#[path = "march_pixels.rs"]
mod pixels;

pub(in crate::live_body) const SIDE: u32 = 96;

fn draw(seed: u64, k: u64, n: u64) -> u64 {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(seed.to_le_bytes());
    h.update(k.to_le_bytes());
    u64::from_le_bytes(h.finalize()[..8].try_into().unwrap()) % n.max(1)
}

pub(in crate::live_body) fn device(limits: wgpu::Limits) -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
    let descriptor = wgpu::DeviceDescriptor {
        required_limits: limits,
        ..Default::default()
    };
    pollster::block_on(adapter.request_device(&descriptor)).ok()
}

/// A drawn volume: a solid core with drawn holes and bumps, `n` a side at
/// most.
fn volume(seed: u64, n: u32) -> Volume {
    let size = [0, 1, 2].map(|a| 2 + draw(seed, a, u64::from(n - 1)) as u32);
    let mut v = Volume::solid(size, 1);
    for x in 0..size[0] {
        for y in 0..size[1] {
            for z in 0..size[2] {
                let k = u64::from(x + 97 * y + 9409 * z);
                match draw(seed, 100 + k, 5) {
                    0 => v.set(x, y, z, 0),
                    1 => v.set(x, y, z, 2 + draw(seed, 50_000 + k, 6) as u8),
                    _ => {},
                }
            }
        }
    }
    v
}

pub(in crate::live_body) struct Shot {
    pub(in crate::live_body) colour: Vec<u8>,
    pub(in crate::live_body) depth: Vec<f32>,
    pub(in crate::live_body) stats: BodyDrawStats,
}

pub(in crate::live_body) fn shoot(
    (device, queue): &(wgpu::Device, wgpu::Queue),
    live: &mut LiveBodyRenderer,
    clip: [[f32; 4]; 4],
    bodies: &[LiveBody<'_>],
) -> Shot {
    let size = wgpu::Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 1,
    };
    let target = |format, label| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    };
    let colour = target(wgpu::TextureFormat::Rgba8Unorm, "march test colour");
    let depth = target(wgpu::TextureFormat::Depth32Float, "march test depth");
    let (cv, dv) = (
        colour.create_view(&Default::default()),
        depth.create_view(&Default::default()),
    );
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &cv,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &dv,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    let stats = live
        .draw(device, queue, &mut encoder, &cv, &dv, clip, None, bodies)
        .unwrap();
    let row = (SIDE * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffers = [0, 1].map(|_| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * SIDE),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        })
    });
    for (texture, buffer, aspect) in [
        (&colour, &buffers[0], wgpu::TextureAspect::All),
        (&depth, &buffers[1], wgpu::TextureAspect::DepthOnly),
    ] {
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect,
            },
            wgpu::TexelCopyBufferInfo {
                buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(SIDE),
                },
            },
            size,
        );
    }
    queue.submit(Some(encoder.finish()));
    let read = |buffer: &wgpu::Buffer| {
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let mapped = slice.get_mapped_range().unwrap();
        let mut out = Vec::new();
        for y in 0..SIDE {
            let start = (y * row) as usize;
            out.extend_from_slice(&mapped[start..start + (SIDE * 4) as usize]);
        }
        out
    };
    let colour = read(&buffers[0]);
    let depth = read(&buffers[1])
        .chunks(4)
        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
        .collect();
    Shot {
        colour,
        depth,
        stats,
    }
}

/// Drawn bodies of one part each, at drawn origins and yaws.
fn scene(seed: u64, n: usize) -> (Vec<BodyMesh>, Vec<([f32; 3], f32, Yaw)>) {
    let mut meshes = Vec::new();
    let mut poses = Vec::new();
    for i in 0..n as u64 {
        let v = volume(seed * 31 + i, 10);
        meshes.push(BodyMesh::single(
            VolumeRef::from_tag((seed * 10 + i) as u8),
            &v,
        ));
        let origin = [0, 1, 2].map(|a| draw(seed, 1000 + i * 3 + a, 16) as f32 - 8.0);
        let yaw = [Yaw::Zero, Yaw::Quarter, Yaw::Half, Yaw::ThreeQuarter]
            [draw(seed, 2000 + i, 4) as usize];
        poses.push((
            origin,
            draw(seed, 3000 + i, 4) as f32 * core::f32::consts::FRAC_PI_2,
            yaw,
        ));
    }
    (meshes, poses)
}

fn bodies<'a>(meshes: &'a [BodyMesh], poses: &[([f32; 3], f32, Yaw)]) -> Vec<LiveBody<'a>> {
    meshes
        .iter()
        .zip(poses)
        .map(|(mesh, (origin, yaw, _))| LiveBody {
            yaw_radians: *yaw,
            ..LiveBody::new(mesh, *origin)
        })
        .collect()
}

pub(in crate::live_body) fn clip() -> [[f32; 4]; 4] {
    Camera::framing([-12, -8, -12], [20, 18, 20], 1.0).view_proj_array()
}

/// A perspective camera over the same bodies, depth 0 to 1.
#[allow(deprecated)]
pub(in crate::live_body) fn perspective() -> [[f32; 4]; 4] {
    let view = Mat4::look_at_rh(
        Vec3::new(30.0, 26.0, 34.0),
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::Y,
    );
    (Mat4::perspective_rh(0.9, 1.0, 1.0, 200.0) * view).to_cols_array_2d()
}

/// Whether world point `w` lies on a voxel edge of some body, within
/// `within` voxels: two of its local coordinates at whole numbers. A pixel
/// whose ray meets a voxel edge is where raster's subpixel snapping and the
/// walk's exact crossing may choose different faces.
fn on_edge(drawn: &[LiveBody<'_>], w: Vec3, within: f32) -> bool {
    drawn.iter().any(|body| {
        let p = &body.mesh.placements[0];
        let local = model_matrix(*body, p.yaw, p.pivot, p.pivot_at)
            .inverse()
            .transform_point3(w);
        local
            .to_array()
            .iter()
            .filter(|c| (*c - c.round()).abs() < within)
            .count()
            >= 2
    })
}

#[test]
fn the_march_covers_and_depths_drawn_bodies_as_the_greedy_mesh_did_under_either_projection() {
    let Some(gpu) = device(wgpu::Limits::default()) else {
        return;
    };
    let (mut covered, mut edges, mut ties, mut off_edge, mut deep) =
        (0usize, 0usize, 0usize, 0usize, 0f32);
    for (seed, camera) in (0..6).flat_map(|seed| [(seed, clip()), (seed, perspective())]) {
        let inverse = Mat4::from_cols_array_2d(&camera).inverse();
        let (meshes, poses) = scene(seed, 4);
        let drawn = bodies(&meshes, &poses);
        let mut mesh = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 64);
        mesh.set_geometry(BodyGeometry::Mesh);
        let mut march = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 64);
        let a = shoot(&gpu, &mut mesh, camera, &drawn);
        let b = shoot(&gpu, &mut march, camera, &drawn);
        assert_eq!(b.stats.marched, 4, "seed {seed}");
        assert_eq!(a.stats.marched, 0, "seed {seed}: the control draws by mesh");
        for i in 0..(SIDE * SIDE) as usize {
            let (ma, mb) = (a.depth[i] < 1.0, b.depth[i] < 1.0);
            covered += usize::from(ma || mb);
            let same = ma == mb
                && (!ma
                    || ((a.depth[i] - b.depth[i]).abs() < 1e-5
                        && a.colour[i * 4..i * 4 + 3] == b.colour[i * 4..i * 4 + 3]));
            if same {
                deep = deep.max(if ma {
                    (a.depth[i] - b.depth[i]).abs()
                } else {
                    0.0
                });
                continue;
            }
            let (px, py) = (i as u32 % SIDE, i as u32 / SIDE);
            let ndc = [
                (px as f32 + 0.5) / SIDE as f32 * 2.0 - 1.0,
                1.0 - (py as f32 + 0.5) / SIDE as f32 * 2.0,
            ];
            let hit =
                |d: f32| (d < 1.0).then(|| inverse.project_point3(Vec3::new(ndc[0], ndc[1], d)));
            if [hit(a.depth[i]), hit(b.depth[i])]
                .into_iter()
                .flatten()
                .any(|w| on_edge(&drawn, w, 0.01))
            {
                edges += 1;
            } else if pixels::coplanar_tie(&gpu, &mut mesh, &mut march, camera, &drawn, [&a, &b], i)
            {
                ties += 1;
            } else {
                off_edge += 1;
            }
        }
    }
    eprintln!(
        "H9 coverage: {covered} covered, {edges} differ on a voxel edge, {ties} coplanar, {off_edge} elsewhere, worst depth {deep:e}"
    );
    assert!(covered > 2000, "too little drawn: {covered}");
    assert_eq!(off_edge, 0, "pixels differ away from any voxel edge");
    assert!(
        edges * 500 <= covered,
        "edge ties past 0.2%: {edges} of {covered}"
    );
    assert!(deep < 1e-5, "depth differs by {deep}");
}

#[test]
fn identical_content_loads_once_an_unchanged_frame_writes_nothing_and_a_return_reloads_nothing() {
    let Some(gpu) = device(wgpu::Limits::default()) else {
        return;
    };
    let v = volume(7, 12);
    let one = BodyMesh::single(VolumeRef::from_tag(1), &v);
    let other = BodyMesh::single(VolumeRef::from_tag(2), &v);
    let mut live = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 8);
    let twins = [
        LiveBody::new(&one, [0.0; 3]),
        LiveBody::new(&one, [12.0, 0.0, 0.0]),
    ];
    let first = shoot(&gpu, &mut live, clip(), &twins).stats;
    let again = shoot(&gpu, &mut live, clip(), &twins).stats;
    assert_eq!(first.marched, 2);
    assert!(first.march_upload_bytes > 0 && first.instance_upload_bytes > 0);
    assert_eq!(
        (again.march_upload_bytes, again.instance_upload_bytes),
        (0, 0)
    );
    // Control: two addresses of the same voxels load twice.
    let mut control = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 8);
    let pair = [
        LiveBody::new(&one, [0.0; 3]),
        LiveBody::new(&other, [12.0, 0.0, 0.0]),
    ];
    let both = shoot(&gpu, &mut control, clip(), &pair).stats;
    assert_eq!(both.march_upload_bytes, 2 * first.march_upload_bytes);
    // A content that leaves the frame stays resident behind the next one's
    // and returns with no upload while the atlas has room.
    let alone = shoot(&gpu, &mut control, clip(), &pair[1..]).stats;
    let back = shoot(&gpu, &mut control, clip(), &pair[..1]).stats;
    assert_eq!((alone.march_upload_bytes, back.march_upload_bytes), (0, 0));
    assert_eq!(back.marched, 1);
}

#[test]
fn the_march_runs_within_webgl2_class_limits() {
    let limits = wgpu::Limits::downlevel_webgl2_defaults();
    let Some(gpu) = device(limits.clone()) else {
        return;
    };
    let contents =
        MarchContents::new(MarchSettings::default(), limits.max_texture_dimension_3d).unwrap();
    assert!(
        contents
            .map
            .atlas_extent()
            .iter()
            .chain(&contents.map.pool_extent())
            .all(|e| *e <= 256)
    );
    let (meshes, poses) = scene(3, 3);
    let drawn = bodies(&meshes, &poses);
    let mut live = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 8);
    let shot = shoot(&gpu, &mut live, clip(), &drawn);
    assert_eq!(shot.stats.marched, 3);
    assert!(shot.depth.iter().any(|d| *d < 1.0));
}

#[test]
fn a_coarser_mip_stands_in_and_content_with_no_level_draws_by_its_mesh() {
    let Some(gpu) = device(wgpu::Limits::default()) else {
        return;
    };
    // A 64-cell content needs a page of 8³ pointer cells; a pool of 8 holds
    // one such page, so two of them cannot both be resident at level 0.
    let settings = MarchSettings {
        atlas_bytes: 2 * 256 * 512,
        page_edge: 8,
        pool_edge: 8,
        mips: 1,
    };
    let big = [Volume::solid([40, 9, 40], 3), Volume::solid([40, 9, 40], 4)];
    let meshes: Vec<_> = big
        .iter()
        .enumerate()
        .map(|(i, v)| BodyMesh::single(VolumeRef::from_tag(200 + i as u8), v))
        .collect();
    let drawn: Vec<_> = meshes
        .iter()
        .enumerate()
        .map(|(i, m)| LiveBody::new(m, [i as f32 * 44.0 - 40.0, 0.0, 0.0]))
        .collect();
    let mut live = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 8);
    live.set_march_settings(&gpu.0, settings).unwrap();
    let far = Camera::framing([-48, -4, -48], [56, 16, 56], 1.0).view_proj_array();
    let shot = shoot(&gpu, &mut live, far, &drawn);
    assert_eq!(shot.stats.marched + shot.stats.unresident, 2);
    let (contents, _) = live.march.as_ref().unwrap();
    let levels: Vec<bool> = meshes
        .iter()
        .map(|m| {
            contents
                .map
                .space(level_address(m.placements[0].volume.0, 1))
                .is_some()
        })
        .collect();
    assert!(levels.iter().any(|l| *l), "a mip stands in: {levels:?}");
    // Control: with room for both, each draws at its own level.
    let mut roomy = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 8);
    let shot = shoot(&gpu, &mut roomy, far, &drawn);
    assert_eq!((shot.stats.marched, shot.stats.unresident), (2, 0));
    // With no room at any level, the content is listed and its mesh draws.
    let none = MarchSettings {
        atlas_bytes: 256 * 512,
        page_edge: 1,
        pool_edge: 1,
        mips: 0,
    };
    let mut starved = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 8);
    starved.set_march_settings(&gpu.0, none).unwrap();
    let shot = shoot(&gpu, &mut starved, far, &drawn);
    assert_eq!((shot.stats.marched, shot.stats.unresident), (0, 2));
    assert_eq!(starved.last_unresident().len(), 2);
    assert!(shot.depth.iter().any(|d| *d < 1.0), "the mesh drew them");
}

#[test]
fn the_damage_mask_hides_by_its_seed() {
    let Some(gpu) = device(wgpu::Limits::default()) else {
        return;
    };
    let v = Volume::solid([10, 10, 10], 2);
    let mesh = BodyMesh::single(VolumeRef::from_tag(9), &v);
    let count = |damage: &[PartDamage]| {
        let mut live = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 8);
        let body = [LiveBody {
            damage,
            ..LiveBody::new(&mesh, [-5.0, -5.0, -5.0])
        }];
        let shot = shoot(&gpu, &mut live, clip(), &body);
        (shot.depth.iter().filter(|d| **d < 1.0).count(), shot.depth)
    };
    let part = mesh.placements[0].part;
    let (whole, plain) = count(&[]);
    let (gone, _) = count(&[PartDamage {
        part,
        seed: 5,
        hidden: 1.0,
    }]);
    let (half, a) = count(&[PartDamage {
        part,
        seed: 5,
        hidden: 0.5,
    }]);
    let (_, b) = count(&[PartDamage {
        part,
        seed: 5,
        hidden: 0.5,
    }]);
    let (_, c) = count(&[PartDamage {
        part,
        seed: 6,
        hidden: 0.5,
    }]);
    assert!(whole > 0 && gone == 0);
    assert!(
        half > 0 && a != plain,
        "half hides some surface voxels and shows deeper ones"
    );
    assert_eq!(a, b, "one seed, one mask");
    assert_ne!(a, c, "another seed, another mask");
}

#[test]
fn a_pick_lands_on_the_voxel_the_pixel_shows() {
    let Some(gpu) = device(wgpu::Limits::default()) else {
        return;
    };
    let (meshes, poses) = scene(11, 3);
    let drawn = bodies(&meshes, &poses);
    let mut live = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 8);
    let matrix = clip();
    let shot = shoot(&gpu, &mut live, matrix, &drawn);
    let projection = Mat4::from_cols_array_2d(&matrix);
    let inverse = projection.inverse();
    let marked = pixels::voxel_passes(&gpu, matrix, &drawn);
    let mut checked = 0;
    for py in (0..SIDE).step_by(2) {
        for px in (0..SIDE).step_by(2) {
            let i = (py * SIDE + px) as usize;
            if shot.depth[i] >= 1.0 {
                continue;
            }
            let ndc = [
                (px as f32 + 0.5) / SIDE as f32 * 2.0 - 1.0,
                1.0 - (py as f32 + 0.5) / SIDE as f32 * 2.0,
            ];
            let near = inverse.project_point3(Vec3::new(ndc[0], ndc[1], 0.0));
            let far = inverse.project_point3(Vec3::new(ndc[0], ndc[1], 1.0));
            let direction = (far - near).normalize();
            let hit = live
                .pick_marched(
                    &drawn,
                    near.to_array(),
                    direction.to_array(),
                    (far - near).length(),
                )
                .expect("a visible voxel must be pickable");
            let point = near + direction * hit.distance;
            let depth = projection.project_point3(point).z;
            assert!(
                (depth - shot.depth[i]).abs() < 1e-5,
                "pick depth at ({px}, {py})"
            );
            assert_eq!(
                pixels::read(&marked, i),
                pixels::address(hit.body, hit.voxel),
                "picked {hit:?} at ({px}, {py})"
            );
            checked += 1;
        }
    }
    eprintln!("H9 pick: {checked} pixels matched body, voxel and depth");
    assert!(checked > 50, "too few picks: {checked}");
}
