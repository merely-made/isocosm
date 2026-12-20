use crate::{BrickFrameInput, BrickMap, BrickRevision, BrickTracer, Grade, TraceCamera};

use super::ground;

const SLAB_DEPTH: f32 = 16.0;
const HALF_HEIGHT: f32 = 28.0;
const PALETTE: u32 = 3;
const TILT: f32 = 20.0;

fn section(forward: [f32; 3]) -> Option<Vec<[u8; 3]>> {
    let ground = ground();
    let map = BrickMap::from_ground(&ground).expect("atlas capacity");
    let mut tracer = crate::test_gpu::tracer(192, 128)?;
    let top = ground.surface(0, 0).unwrap_or(0) as f32;
    let camera = TraceCamera::orthographic_slab(
        [0.0, top, 0.0],
        forward,
        [0.0, 1.0, 0.0],
        HALF_HEIGHT,
        1.5,
        SLAB_DEPTH,
    )
    .expect("a slab camera");
    let grade = Grade {
        dither: 0.0,
        ..Grade::retro(PALETTE)
    };
    let capture = tracer
        .capture(BrickFrameInput::for_camera(
            &map,
            BrickRevision(ground.revision()),
            camera,
            &grade,
        ))
        .expect("a graded section");
    Some(
        capture
            .pixels
            .chunks_exact(4)
            .map(|texel| [texel[0], texel[1], texel[2]])
            .collect(),
    )
}

fn oblique() -> Option<Vec<[u8; 3]>> {
    let (yaw, pitch) = (TILT.to_radians(), TILT.to_radians());
    section([
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        -yaw.cos() * pitch.cos(),
    ])
}

const RUNG: i32 = 64;

#[test]
fn a_tilted_section_never_splits_the_grounds_green_off_by_a_rung() {
    let Some(pixels) = oblique() else {
        eprintln!("no adapter; skipping the tilted grade receipt");
        return;
    };
    let split = |[r, g, b]: [u8; 3]| i32::from(r).min(i32::from(b)) - i32::from(g);
    let worst = pixels.iter().copied().max_by_key(|texel| split(*texel));
    let worst = worst.expect("a frame");
    assert!(
        split(worst) * 2 < RUNG,
        "{worst:?} splits green {} counts below both neighbours",
        split(worst)
    );
}

#[test]
fn a_tilted_section_shows_soil_lit_from_above_as_soil() {
    let Some(pixels) = oblique() else {
        eprintln!("no adapter; skipping the tilted grade control");
        return;
    };
    let warm = pixels
        .iter()
        .filter(|[r, g, b]| r > g && g > b && u32::from(*r) >= u32::from(*b) + 48)
        .count();
    assert!(
        warm * 200 > pixels.len(),
        "only {warm} of {} pixels read as lit soil",
        pixels.len()
    );
}

#[test]
fn a_level_section_still_lands_on_every_rung_of_the_per_channel_ladder() {
    let Some(pixels) = section([0.0, 0.0, -1.0]) else {
        eprintln!("no adapter; skipping the level grade receipt");
        return;
    };
    let rungs = [0u8, 64, 127, 128, 191, 255];
    let stray = pixels
        .iter()
        .filter(|texel| texel.iter().any(|c| !rungs.contains(c)))
        .copied()
        .collect::<Vec<_>>();
    assert!(
        stray.is_empty(),
        "{} level pixels are off the per-channel ladder, e.g. {:?}",
        stray.len(),
        &stray[..stray.len().min(4)]
    );
}
