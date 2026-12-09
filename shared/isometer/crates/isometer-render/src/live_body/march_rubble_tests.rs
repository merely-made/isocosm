// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! H18's rubble cap measurement (the hunks plan; brief §16): a site's
//! rubble at the cap drawn by the march, each piece its own content, on
//! whatever adapter the machine has. A release measurement left out of the
//! default run.

use super::tests::{device, shoot};
use super::*;
use crate::camera::Camera;
use isometer_core::VolumeRef;
use isometer_mesh::{BodyMesh, Volume};
use std::time::Instant;

/// Drawn rubble: a 3 a side block with one to four cells knocked out,
/// under the rubble threshold.
fn rubble(i: u32) -> Volume {
    let mut v = Volume::solid([3, 3, 3], 1 + (i % 5) as u8);
    for k in 0..=(i % 4) {
        let c = i.wrapping_mul(2_654_435_761).rotate_left(k * 7) % 27;
        v.set(c % 3, (c / 3) % 3, c / 9, 0);
    }
    v
}

#[test]
#[ignore = "a release measurement: frame cost of rubble at its cap"]
fn measure_frame_cost_at_the_rubble_cap() {
    let Some(gpu) = device(wgpu::Limits::default()) else {
        eprintln!("H18 rubble: no adapter");
        return;
    };
    let cap = isometer_core::hunk::Settings::default().rubble_cap;
    let side = (1..=cap).find(|n| n * n * n >= cap).unwrap_or(cap);
    let meshes: Vec<BodyMesh> = (0..cap)
        .map(|i| {
            let mut address = [0u8; 32];
            address[..4].copy_from_slice(&i.to_le_bytes());
            address[31] = 0xAB;
            BodyMesh::single(VolumeRef(address), &rubble(i))
        })
        .collect();
    let at = |i: u32| [i % side, (i / side) % side, i / (side * side)].map(|c| (c * 4) as f32);
    let bodies: Vec<LiveBody<'_>> = meshes
        .iter()
        .zip(0..)
        .map(|(m, i)| LiveBody::new(m, at(i)))
        .collect();
    let reach = (side * 4) as i32;
    let clip = Camera::framing([-2, -2, -2], [reach, reach, reach], 1.0).view_proj_array();
    for n in [1, cap as usize] {
        let mut live = LiveBodyRenderer::new(&gpu.0, wgpu::TextureFormat::Rgba8Unorm, n + 16);
        let started = Instant::now();
        let first = shoot(&gpu, &mut live, clip, &bodies[..n]).stats;
        let loaded = started.elapsed();
        let frames = 8u32;
        let started = Instant::now();
        let mut steady = first;
        for _ in 0..frames {
            steady = shoot(&gpu, &mut live, clip, &bodies[..n]).stats;
        }
        let each = started.elapsed() / frames;
        eprintln!(
            "H18 rubble: {n} pieces; first frame {loaded:?} ({} marched, {} unresident, {} content bytes, {} instance bytes); steady frame {each:?} ({} marched, {} draws, {} instance bytes)",
            first.marched,
            first.unresident,
            first.march_upload_bytes,
            first.instance_upload_bytes,
            steady.marched,
            steady.draws,
            steady.instance_upload_bytes,
        );
        assert_eq!(steady.marched + steady.unresident, n);
    }
}
