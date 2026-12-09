//! Moves planned at one revision and walked at another, and height in each
//! edition's terms.

use super::tests::{CPS, ROCK, boxed, flat, ground, lattice, window};
use super::*;
use isocosm_core::lattice::{Spot, Square};
use isometer_space::Op;

const C: i64 = CPS as i64;
const AREA: [Square; 2] = [Square { col: 0, row: 0 }, Square { col: 7, row: 7 }];

fn spot(col: i32, row: i32, floor: i64) -> Spot {
    Spot {
        square: Square { col, row },
        floor,
    }
}

/// A straight path along a row from column 0 to column 7, all at `floor`.
fn along(row: i32, floor: i64, revision: isocosm_core::lattice::OccupancyRevision) -> PlannedMove {
    PlannedMove {
        from: spot(0, row, floor),
        path: (1..8).map(|col| spot(col, row, floor)).collect(),
        revision,
    }
}

#[test]
fn a_stale_move_stops_at_the_last_spot_it_still_reaches() {
    let grid = flat();
    let mut seen = [0usize; 3];
    for seed in 0..24u64 {
        let d = |k: u64, m: u64| isometer_space::draw(seed, "board-moves", &[k]) % m;
        let mut v = window(&grid, &[]);
        let g = ground(&v);
        let rule = Edition::Pf2e.rule(Size::Medium, CPS, &isometer_core::hunk::Settings::default());
        let mut readings = Readings::read(&v, lattice(g), rule, AREA);
        let old = readings.clone();
        let row = d(0, 8) as i32;
        let wall = 3 + d(1, 4) as i32;
        let rubble = d(2, 3) as i64;
        let kind = d(3, 3) as usize;
        let spent = d(4, (wall - 1) as u64) as usize;
        let planned = along(row, g, readings.revision());
        let (x, z) = (i64::from(wall) * C, i64::from(row) * C);
        let mut edits = vec![match kind {
            // Half the square walled: blocked.
            0 => boxed(Op::Fill(ROCK), [x, g, z], [x + C / 2, g + 10, z + C]),
            // The whole square walled: its only spot is on top.
            1 => boxed(Op::Fill(ROCK), [x, g, z], [x + C, g + 10, z + C]),
            // A slab three cells up: headroom under the band.
            _ => boxed(Op::Fill(ROCK), [x, g + 3, z], [x + C, g + 5, z + C]),
        }];
        if rubble > 0 {
            edits.push(boxed(Op::Fill(ROCK), [x - C, g, z], [x, g + rubble, z + C]));
        }
        for (_, e) in &edits {
            v.apply(&grid, 0, e).unwrap();
        }
        let dirty = v.drain_dirty();
        readings.update(&v, &dirty);
        assert_ne!(readings.revision(), planned.revision);
        let walked = walk(&readings, Edition::Pf2e, Size::Medium, &planned, spent);
        let square = Square { col: wall, row };
        let stop = [
            Stop::Blocked { square },
            Stop::Unreachable { square },
            Stop::Low { square },
        ][kind];
        // The rubble before the wall is a step up: the walk stands on it.
        let expected = Walked {
            at: spot(wall - 1, row, g + rubble),
            steps: wall as usize - 1,
            stop: Some(stop),
        };
        assert_eq!(walked, expected, "seed {seed}");
        seen[kind] += 1;
        // Control: the readings it was planned at walk it to the end.
        let unchanged = walk(&old, Edition::Pf2e, Size::Medium, &planned, spent);
        assert_eq!(
            unchanged,
            Walked {
                at: spot(7, row, g),
                steps: 7,
                stop: None
            },
            "seed {seed}"
        );
    }
    assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
}

#[test]
fn a_body_whose_floor_is_carved_away_falls_by_the_edition() {
    let grid = flat();
    for (edition, damage) in [
        (Edition::Srd5e, Damage::Dice { count: 1, sides: 6 }),
        (Edition::Pf2e, Damage::Flat(6)),
    ] {
        let g = ground(&window(&grid, &[]));
        // A bridge over squares 2 to 5 of row 1, its floor ten cells up.
        let mut v = window(
            &grid,
            &[boxed(
                Op::Fill(ROCK),
                [2 * C, g + 9, C],
                [6 * C, g + 10, 2 * C],
            )],
        );
        let rule = edition.rule(Size::Medium, CPS, &isometer_core::hunk::Settings::default());
        let mut readings = Readings::read(&v, lattice(g), rule, AREA);
        let old = readings.clone();
        let planned = PlannedMove {
            from: spot(2, 1, g + 10),
            path: (3..6).map(|col| spot(col, 1, g + 10)).collect(),
            revision: readings.revision(),
        };
        let (_, e) = boxed(Op::Carve, [4 * C, g + 9, C], [5 * C, g + 10, 2 * C]);
        v.apply(&grid, 0, &e).unwrap();
        let dirty = v.drain_dirty();
        readings.update(&v, &dirty);
        // Standing on the carved span: it falls ten cells, twelve feet.
        let fell = Fall { feet: 12, damage };
        assert_eq!(
            drop(&readings, edition, spot(4, 1, g + 10)),
            Some((spot(4, 1, g), fell))
        );
        assert_eq!(
            walk(&readings, edition, Size::Medium, &planned, 2),
            Walked {
                at: spot(4, 1, g),
                steps: 2,
                stop: Some(Stop::Fell { fall: fell })
            }
        );
        // Walking onto it from the start: the gap stops the walk.
        assert_eq!(
            walk(&readings, edition, Size::Medium, &planned, 0),
            Walked {
                at: spot(3, 1, g + 10),
                steps: 1,
                stop: Some(Stop::Unreachable {
                    square: Square { col: 4, row: 1 }
                })
            }
        );
        // Control: the bridge standing, nobody falls and the walk ends.
        assert_eq!(drop(&old, edition, spot(4, 1, g + 10)), None);
        assert_eq!(
            walk(&old, edition, Size::Medium, &planned, 2),
            Walked {
                at: spot(5, 1, g + 10),
                steps: 3,
                stop: None
            }
        );
    }
}

#[test]
fn steps_read_as_each_edition_states_them() {
    assert_eq!(Edition::from_pack("5e-srd"), Some(Edition::Srd5e));
    assert_eq!(Edition::from_pack(crate::pf2e::SYSTEM), Some(Edition::Pf2e));
    assert_eq!(Edition::from_pack("ars-magica"), None);
    let rule = Edition::Pf2e.rule(Size::Medium, CPS, &isometer_core::hunk::Settings::default());
    assert_eq!(rule.step, 2);
    // A rise within the step is a walk either way.
    for e in [Edition::Srd5e, Edition::Pf2e] {
        assert_eq!(step(e, &rule, CPS, 0, 2, false), Step::Walk);
        assert_eq!(step(e, &rule, CPS, 2, 0, false), Step::Walk);
        assert_eq!(step(e, &rule, CPS, 4, 0, false), Step::Refused);
    }
    // A square's rise, five feet: 5e climbs at a foot a foot, PF2e's Stride
    // climbs nothing; a climbing speed climbs at no extra cost.
    assert_eq!(
        step(Edition::Srd5e, &rule, CPS, 0, 4, false),
        Step::Climb { extra_feet: 5 }
    );
    assert_eq!(
        step(Edition::Srd5e, &rule, CPS, 0, 4, true),
        Step::Climb { extra_feet: 0 }
    );
    assert_eq!(step(Edition::Pf2e, &rule, CPS, 0, 4, false), Step::Refused);
    assert_eq!(
        step(Edition::Pf2e, &rule, CPS, 0, 4, true),
        Step::Climb { extra_feet: 0 }
    );
}

#[test]
fn falls_read_as_each_edition_states_them() {
    let f = |e, cells| fall(e, cells, CPS);
    assert_eq!(
        f(Edition::Srd5e, 4),
        Fall {
            feet: 5,
            damage: Damage::None
        }
    );
    assert_eq!(
        f(Edition::Srd5e, 8),
        Fall {
            feet: 10,
            damage: Damage::Dice { count: 1, sides: 6 }
        }
    );
    assert_eq!(
        f(Edition::Srd5e, 200).damage,
        Damage::Dice {
            count: 20,
            sides: 6
        }
    );
    assert_eq!(
        f(Edition::Pf2e, 4),
        Fall {
            feet: 5,
            damage: Damage::None
        }
    );
    assert_eq!(
        f(Edition::Pf2e, 8),
        Fall {
            feet: 10,
            damage: Damage::Flat(5)
        }
    );
}

#[test]
fn jumps_read_as_each_edition_states_them() {
    let j = |strength_score, strength_modifier, speed_feet, running| Jumper {
        strength_score,
        strength_modifier,
        speed_feet,
        running,
    };
    assert_eq!(
        jump(Edition::Srd5e, j(16, 3, 30, true)),
        Jump {
            across_feet: 16,
            up_feet: 6
        }
    );
    assert_eq!(
        jump(Edition::Srd5e, j(16, 3, 30, false)),
        Jump {
            across_feet: 8,
            up_feet: 3
        }
    );
    assert_eq!(
        jump(Edition::Srd5e, j(8, -1, 30, true)),
        Jump {
            across_feet: 8,
            up_feet: 2
        }
    );
    assert_eq!(
        jump(Edition::Pf2e, j(16, 3, 25, true)),
        Jump {
            across_feet: 10,
            up_feet: 3
        }
    );
    assert_eq!(
        jump(Edition::Pf2e, j(16, 3, 30, true)),
        Jump {
            across_feet: 15,
            up_feet: 3
        }
    );
    assert_eq!(
        jump(Edition::Pf2e, j(16, 3, 10, true)),
        Jump {
            across_feet: 0,
            up_feet: 3
        }
    );
}
