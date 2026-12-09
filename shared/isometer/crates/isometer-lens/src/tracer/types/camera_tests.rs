// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;

#[test]
fn orthographic_rays_share_direction_but_move_across_the_slab() {
    let camera = TraceCamera::orthographic_slab(
        [0.0, 4.0, 8.0],
        [0.0, 0.0, -1.0],
        [0.0, 1.0, 0.0],
        5.0,
        2.0,
        6.0,
    )
    .unwrap();
    let left = camera.ray_at([-1.0, 0.0]).unwrap();
    let right = camera.ray_at([1.0, 0.0]).unwrap();
    assert_eq!(left.1, right.1);
    assert_eq!(left.0[0], -10.0);
    assert_eq!(right.0[0], 10.0);
    assert_eq!(left.0[2], 11.0);
    assert_eq!(camera.far(), 6.0);
    assert!(camera.ray_at([f32::NAN, 0.0]).is_none());
    let invalid = TraceCamera {
        forward: [0.0, 0.0, -2.0],
        ..camera
    };
    assert!(invalid.ray_at([0.0, 0.0]).is_none());
}

#[test]
fn perspective_rays_share_an_eye_and_diverge() {
    let camera = TraceCamera::perspective(
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        [0.0, 1.0, 0.0],
        std::f32::consts::FRAC_PI_2,
        1.0,
        20.0,
    )
    .unwrap();
    let left = camera.ray_at([-1.0, 0.0]).unwrap();
    let right = camera.ray_at([1.0, 0.0]).unwrap();
    assert_eq!(left.0, right.0);
    assert!(left.1[0] < 0.0);
    assert!(right.1[0] > 0.0);
    assert_eq!(camera.far(), 20.0);
    assert!(camera.ray_at([0.0, f32::INFINITY]).is_none());
}
