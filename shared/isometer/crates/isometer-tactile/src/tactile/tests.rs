// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The ground and critter projection over drawn fixture ground: a pick names
//! the exact surface cell, a committed carve reaches it through sync, a
//! stale update is refused before any edit, and a critter capsule is picked
//! before the ground under it.

use super::*;
use isometer_core::ground::Ground;

fn ground() -> Ground {
    isometer_core::fixtures::ground(4_242, 64)
}

fn down_pick(world: &TactileWorld, x: i32, z: i32) -> TactileHit {
    world
        .pick(
            [x as f32 + 0.5, 200.0, z as f32 + 0.5],
            [0.0, -1.0, 0.0],
            400.0,
        )
        .expect("a vertical pick is a valid query")
        .expect("a grown column has ground under it")
}

#[test]
fn a_vertical_pick_names_the_exact_surface_cell() {
    let ground = ground();
    let profile = GroundVoxelProfile::from_ground(&ground).unwrap();
    let world = TactileWorld::from_profile(&profile).unwrap();

    for (x, z) in [(4, 4), (4, 18), (10, 3)] {
        let top = ground.surface(x, z).expect("a grown column");
        let hit = down_pick(&world, x, z);
        assert_eq!(hit.pick, TactilePick::Ground { cell: [x, top, z] });
        assert!(hit.normal[1] > 0.9, "a top face looks up: {:?}", hit.normal);
    }
}

#[test]
fn a_committed_carve_reaches_the_pick_through_sync() {
    let mut ground = ground();
    let mut profile = GroundVoxelProfile::from_ground(&ground).unwrap();
    let mut world = TactileWorld::from_profile(&profile).unwrap();
    let before = ground.revision();
    let top = ground.surface(4, 4).expect("a grown column");
    assert!(ground.carve([4, top, 4], 0) > 0);

    let update = profile.sync(before, &ground).unwrap();
    let changed = world.sync(&update).unwrap();

    assert!(changed > 0);
    assert_eq!(world.source_revision(), ground.revision());
    let hit = down_pick(&world, 4, 4);
    let after = ground.surface(4, 4).expect("carving one voxel leaves rock");
    assert!(after < top);
    assert_eq!(
        hit.pick,
        TactilePick::Ground {
            cell: [4, after, 4]
        }
    );
}

#[test]
fn a_stale_update_is_refused_before_any_edit() {
    let mut ground = ground();
    let mut profile = GroundVoxelProfile::from_ground(&ground).unwrap();
    let mut world = TactileWorld::from_profile(&profile).unwrap();
    let before = ground.revision();
    let top = ground.surface(4, 4).expect("a grown column");
    assert!(ground.carve([4, top, 4], 0) > 0);
    let update = profile.sync(before, &ground).unwrap();
    world.sync(&update).unwrap();
    let held = down_pick(&world, 4, 4);

    assert!(matches!(
        world.sync(&update),
        Err(TactileError::StaleSource { .. })
    ));
    assert_eq!(world.source_revision(), ground.revision());
    assert_eq!(down_pick(&world, 4, 4), held);
}

#[test]
fn a_critter_capsule_is_picked_before_the_ground_under_it() {
    let ground = ground();
    let profile = GroundVoxelProfile::from_ground(&ground).unwrap();
    let mut world = TactileWorld::from_profile(&profile).unwrap();
    // Above every column the capsule spans, whatever the fixture's relief.
    let top = (3..=6)
        .map(|x| ground.surface(x, 18).expect("the fixture columns"))
        .max()
        .unwrap() as f32;
    // The G2 fixture: one X-aligned tapered capsule hovering over the
    // surface.
    let centre = [4.5, top + 1.15, 18.5];
    world
        .set_critter(
            7,
            &[TactileCapsule {
                a: [centre[0] - 0.7, centre[1], centre[2]],
                b: [centre[0] + 0.7, centre[1], centre[2]],
                ra: 0.65,
                rb: 0.52,
            }],
        )
        .unwrap();

    // Straight down through the capsule's off-centre length: only a
    // correctly rotated capsule is there to hit.
    let through_end = world
        .pick([centre[0] + 0.6, 200.0, centre[2]], [0.0, -1.0, 0.0], 400.0)
        .unwrap()
        .expect("the capsule end is under this ray");
    assert_eq!(through_end.pick, TactilePick::Critter { key: 7 });

    // Beside the capsule, the same ray reaches the ground.
    let beside = world
        .pick([centre[0] + 2.5, 200.0, centre[2]], [0.0, -1.0, 0.0], 400.0)
        .unwrap()
        .expect("ground continues beside the critter");
    assert!(matches!(beside.pick, TactilePick::Ground { .. }));

    world.clear_critter(7).unwrap();
    let cleared = world
        .pick([centre[0] + 0.6, 200.0, centre[2]], [0.0, -1.0, 0.0], 400.0)
        .unwrap()
        .expect("ground remains after the critter leaves");
    assert!(matches!(cleared.pick, TactilePick::Ground { .. }));
}
