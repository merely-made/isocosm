use super::*;
use isometer_space::cells::{BRICK, brick_of};

fn pour(w: &mut World, at: [i64; 3]) {
    w.sim
        .world_effect(
            w.site,
            &WorldEffect::Pour {
                material: "world:water".into(),
                at,
                units: FULL,
            },
            EditBy::Dev,
        )
        .unwrap();
}

fn advance(w: &mut World, cap: usize) {
    let mut p = Physics::of(w.sim.genesis()).unwrap().unwrap();
    p.cap = cap as u32;
    w.sim.step_cells(&p, 1).unwrap();
    w.holds();
}

#[test]
fn a_remote_brick_cannot_teleport_a_pour_or_put_it_to_sleep() {
    let mut alone = world(1409);
    let mut busy = world(1409);
    let at = [12, 63, 12];
    pour(&mut alone, at);
    pour(&mut busy, at);
    pour(&mut busy, [52, 63, 52]);
    advance(&mut alone, BRICK);
    advance(&mut busy, BRICK);
    let brick = brick_of(at).0;
    let local = &busy.sim.state.cells.sites[&busy.site].bricks[&brick];
    assert_eq!(
        local,
        &alone.sim.state.cells.sites[&alone.site].bricks[&brick]
    );
    assert_eq!(local.still, 0);
    assert_eq!(busy.amount(at), 0);
    assert_eq!(
        (0..64)
            .map(|x| (0..32).map(|z| busy.amount([x, 62, z])).sum::<u32>())
            .sum::<u32>(),
        FULL as u32
    );
}

#[test]
fn batching_never_cuts_an_active_face_or_changes_a_site_revision() {
    let make = || {
        let mut w = world(1409);
        for x in [15, 17, 49] {
            pour(&mut w, [x, 63, 12]);
        }
        w
    };
    let mut separated = make();
    let mut together = make();
    advance(&mut separated, BRICK);
    advance(&mut together, 3 * BRICK);
    assert!(separated.amount([16, 62, 12]) > 0);
    assert_eq!(separated.sim.state.cells, together.sim.state.cells);
    assert_eq!(separated.sim.state.stores, together.sim.state.stores);
    assert_eq!(separated.sim.conserved, together.sim.conserved);
}
