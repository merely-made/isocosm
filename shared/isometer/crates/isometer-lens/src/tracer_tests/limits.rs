use modulus::MAX_BRICKS;

use crate::{
    ATLAS_BUDGET_BYTES, BrickFrameInput, BrickMap, BrickProjectionRevision, BrickRevision,
    BrickTracer, Flight, Grade,
};

const SIDE: i16 = 46;
const TARGET: [i16; 3] = [SIDE - 1, 0, SIDE - 1];

fn slab() -> Vec<[i16; 3]> {
    (0..SIDE)
        .flat_map(|x| (0..SIDE).map(move |z| [x, 0, z]))
        .collect()
}

fn map(tracer: &BrickTracer, selections: &[&[[i16; 3]]]) -> (BrickMap, u32) {
    let limits = tracer.atlas_limits();
    let (soil, target) = ([1u8; 512], [2u8; 512]);
    let mut map = BrickMap::with_limits(
        BrickProjectionRevision(0),
        limits.max_bricks(),
        [SIDE as u32, 1, SIDE as u32],
        limits,
    )
    .expect("a card-sized map");
    for (revision, keys) in selections.iter().enumerate() {
        map.retarget_with(
            BrickProjectionRevision(revision as u64 + 1),
            keys.iter().copied(),
            |key| {
                Some(if key == TARGET {
                    &target[..]
                } else {
                    &soil[..]
                })
            },
        )
        .expect("the card holds the slab");
    }
    let origin = map.origin();
    let coord = [0, 1, 2].map(|axis| (TARGET[axis] - origin[axis]) as u32);
    let slot = map.pointer_at(coord).expect("in the volume");
    (map, slot)
}

fn picture(map: &BrickMap) -> Option<Vec<u8>> {
    let mut tracer = crate::test_gpu::tracer(32, 32)?;
    let camera = Flight {
        eye: [364.0, 20.0, 364.0],
        yaw: 0.0,
        pitch: -1.52,
        fov: 0.15,
        far: 48.0,
    };
    let grade = Grade::clay();
    let frame = BrickFrameInput::new(map, BrickRevision(1), &camera, &grade);
    Some(tracer.capture(frame).expect("a frame").pixels)
}

#[test]
fn a_card_sized_atlas_draws_a_brick_past_the_old_cap() {
    let Some(tracer) = crate::test_gpu::tracer(32, 32) else {
        eprintln!("no adapter; skipping the card-sized atlas receipt");
        return;
    };
    let limits = tracer.atlas_limits();
    assert_eq!(
        limits.max_texture_dimension_3d,
        tracer.device().limits().max_texture_dimension_3d
    );
    assert_eq!(limits.max_atlas_bytes, ATLAS_BUDGET_BYTES);
    assert!(limits.max_bricks() > MAX_BRICKS, "{limits:?}");

    let slab = slab();
    let without: Vec<_> = slab.iter().copied().filter(|key| *key != TARGET).collect();
    let (late, late_slot) = map(&tracer, &[&slab]);
    let (early, early_slot) = map(&tracer, &[&[TARGET], &slab]);
    let (bare, _) = map(&tracer, &[&without]);
    assert!(late_slot as usize > MAX_BRICKS, "slot {late_slot}");
    assert_eq!(early_slot, 1);

    let late = picture(&late).expect("the adapter is still there");
    assert_eq!(late, picture(&early).expect("the early picture"));
    assert_ne!(late, picture(&bare).expect("the bare picture"));
}
