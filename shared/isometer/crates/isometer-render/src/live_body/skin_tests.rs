// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The hunks plan's H11 draw on whatever adapter the machine has: the
//! skinned pass at rest covers the pixels the rigid parts do, under either
//! projection, beside the control that a posed skin does not.

use super::*;
use crate::live_body::march::tests::{SIDE, Shot, clip, device, perspective, shoot};
use crate::skinned::tests::{draw, drawn, motor};
use crate::skinned::{Pose, Skeleton, SkinSettings, SkinnedMesh};
use glam::Vec3;

/// Whether world point `w` lies on a voxel edge of some part, within
/// `within` voxels: two of its part-local coordinates at whole numbers.
/// There, the rasterizer's subpixel snap of two different triangulations
/// (the skin's band cuts against the greedy quads' T-junctions) may pick
/// different faces of one corner.
fn on_edge(body: &LiveBody<'_>, w: Vec3, within: f32) -> bool {
    body.mesh.placements.iter().any(|p| {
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

/// Pixels covered by one shot and not the other.
fn differ(a: &Shot, b: &Shot) -> usize {
    (0..(SIDE * SIDE) as usize)
        .filter(|&i| (a.depth[i] < 1.0) != (b.depth[i] < 1.0))
        .count()
}

#[test]
fn the_skinned_pass_at_rest_covers_the_pixels_the_rigid_parts_do() {
    let Some(gpu) = device(wgpu::Limits::default()) else {
        return;
    };
    let (mut covered, mut posed_off, mut edges, mut off_edge, mut deep) =
        (0usize, 0usize, 0usize, 0usize, 0f32);
    for (seed, camera) in (0..10).flat_map(|seed| [(seed, clip()), (seed, perspective())]) {
        let (doc, mesh) = drawn(seed);
        let skeleton = Skeleton::of(&doc, &mesh).unwrap();
        let skinned = SkinnedMesh::build(&skeleton, &mesh, SkinSettings::default()).unwrap();
        let rest = Pose::rest(&skeleton).bones(&skeleton).unwrap();
        let posed = motor(&skeleton, 0.9).bones(&skeleton).unwrap();
        // Off the cell grid, so no pixel centre sits on a face edge.
        let origin = [0, 1, 2].map(|a| draw(seed, 50 + a, 7) as f32 - 3.0 + 0.37);
        let yaw = [0.0, 0.3, core::f32::consts::FRAC_PI_2, 2.1][draw(seed, 60, 4) as usize];
        let rigid = LiveBody {
            yaw_radians: yaw,
            ..LiveBody::new(&mesh, origin)
        };
        let at_rest = LiveBody {
            skin: Some(SkinnedPose {
                mesh: &skinned,
                bones: &rest,
            }),
            ..rigid
        };
        let moved = LiveBody {
            skin: Some(SkinnedPose {
                mesh: &skinned,
                bones: &posed,
            }),
            ..rigid
        };
        let mut parts = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 64);
        parts.set_geometry(BodyGeometry::Mesh);
        let mut skin = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 64);
        let a = shoot(&gpu, &mut parts, camera, &[rigid]);
        let b = shoot(&gpu, &mut skin, camera, &[at_rest]);
        let c = shoot(&gpu, &mut skin, camera, &[moved]);
        assert_eq!(
            (b.stats.skinned, b.stats.marched, b.stats.draw_parts),
            (1, 0, 0),
            "seed {seed}"
        );
        assert_eq!(a.stats.skinned, 0, "seed {seed}: the control draws parts");
        assert_eq!(
            c.stats.mesh_uploads, 0,
            "seed {seed}: a new pose uploads no mesh"
        );
        let shown = (0..(SIDE * SIDE) as usize)
            .filter(|&i| a.depth[i] < 1.0)
            .count();
        assert!(shown > 50, "seed {seed}: the body is in view ({shown})");
        let inverse = Mat4::from_cols_array_2d(&camera).inverse();
        for i in 0..(SIDE * SIDE) as usize {
            let (ma, mb) = (a.depth[i] < 1.0, b.depth[i] < 1.0);
            if ma == mb && (!ma || (a.depth[i] - b.depth[i]).abs() < 1e-5) {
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
            match [hit(a.depth[i]), hit(b.depth[i])]
                .into_iter()
                .flatten()
                .any(|w| on_edge(&rigid, w, 0.01))
            {
                true => edges += 1,
                false => off_edge += 1,
            }
        }
        covered += shown;
        posed_off += differ(&a, &c);
    }
    eprintln!(
        "H11 coverage: {covered} covered, {edges} differ on a voxel edge, {off_edge} elsewhere, worst depth {deep:e}, {posed_off} moved by a pose"
    );
    assert_eq!(off_edge, 0, "pixels differ away from any voxel edge");
    assert!(
        edges * 500 <= covered,
        "edge ties past 0.2%: {edges} of {covered}"
    );
    assert!(deep < 1e-5, "depth differs by {deep}");
    assert!(
        posed_off > covered / 50,
        "a posed skin moves: {posed_off} of {covered}"
    );
}

#[test]
fn a_skin_whose_bones_do_not_match_its_mesh_is_refused() {
    let Some(gpu) = device(wgpu::Limits::default()) else {
        return;
    };
    let (doc, mesh) = drawn(4);
    let skeleton = Skeleton::of(&doc, &mesh).unwrap();
    let skinned = SkinnedMesh::build(&skeleton, &mesh, SkinSettings::default()).unwrap();
    let mut bones = Pose::rest(&skeleton).bones(&skeleton).unwrap();
    let mut live = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, 64);
    let size = wgpu::Extent3d {
        width: 4,
        height: 4,
        depth_or_array_layers: 1,
    };
    let target = |format| {
        gpu.0
            .create_texture(&wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default())
    };
    let (colour, depth) = (
        target(wgpu::TextureFormat::Rgba8Unorm),
        target(wgpu::TextureFormat::Depth32Float),
    );
    let mut try_draw = |bones: &[crate::skinned::Bone]| {
        let body = LiveBody {
            skin: Some(SkinnedPose {
                mesh: &skinned,
                bones,
            }),
            ..LiveBody::new(&mesh, [0.0; 3])
        };
        let mut encoder = gpu.0.create_command_encoder(&Default::default());
        live.draw(
            &gpu.0,
            &gpu.1,
            &mut encoder,
            &colour,
            &depth,
            clip(),
            None,
            &[body],
        )
        .map(|_| ())
    };
    assert_eq!(try_draw(&bones), Ok(()));
    assert_eq!(try_draw(&bones[1..]), Err(LiveBodyError::InvalidSkin));
    bones[0][1][3] = f32::NAN;
    assert_eq!(try_draw(&bones), Err(LiveBodyError::InvalidSkin));
}
