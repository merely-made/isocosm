use super::*;

const S: fn(i32, i32) -> Square = |col, row| Square { col, row };

#[test]
fn squares_and_levels_floor_from_the_origin() {
    let l = Lattice {
        origin: [-3, 10, 5],
        cells_per_square: 4,
    };
    assert_eq!(l.square_of([-3, 0, 5]), Some(S(0, 0)));
    assert_eq!(l.square_of([0, 0, 8]), Some(S(0, 0)));
    assert_eq!(l.square_of([1, 0, 9]), Some(S(1, 1)));
    assert_eq!(l.square_of([-4, 0, 4]), Some(S(-1, -1)));
    assert_eq!(l.columns(S(-1, 2)), [[-7, -3], [13, 17]]);
    assert_eq!(
        (
            l.level_of(10),
            l.level_of(13),
            l.level_of(14),
            l.level_of(9)
        ),
        (0, 0, 1, -1)
    );
    assert_eq!(
        l.squares_meeting([0, 0, 0], [1, 0, 9]),
        vec![
            S(0, -2),
            S(0, -1),
            S(0, 0),
            S(0, 1),
            S(1, -2),
            S(1, -1),
            S(1, 0),
            S(1, 1)
        ]
    );
}

#[test]
fn each_edition_counts_diagonals_its_own_way() {
    // PF2e: diagonals cost 5 feet, then 10. Two diagonals are 15 feet,
    // three are 20; 5e counts every diagonal as 5 feet.
    let a = S(0, 0);
    assert_eq!(Lattice::distance(a, S(2, 2), Diagonals::Alternating), 3);
    assert_eq!(Lattice::distance(a, S(3, 3), Diagonals::Alternating), 4);
    assert_eq!(Lattice::distance(a, S(3, 1), Diagonals::Alternating), 3);
    assert_eq!(Lattice::distance(a, S(2, 2), Diagonals::Uniform), 2);
    assert_eq!(Lattice::distance(a, S(-5, 1), Diagonals::Uniform), 5);
    let l = Lattice {
        origin: [0, 0, 0],
        cells_per_square: 2,
    };
    let spot = |col, row, floor| Spot {
        square: S(col, row),
        floor,
    };
    // Two squares across and two levels up: a diagonal in the vertical
    // plane, 3 squares alternating, 2 uniform.
    assert_eq!(
        l.distance3(spot(0, 0, 0), spot(2, 0, 4), Diagonals::Alternating),
        3
    );
    assert_eq!(
        l.distance3(spot(0, 0, 0), spot(2, 0, 4), Diagonals::Uniform),
        2
    );
    assert_eq!(
        l.distance3(spot(0, 0, 0), spot(0, 0, 5), Diagonals::Uniform),
        2
    );
}

#[test]
fn bursts_match_the_printed_templates() {
    // PF2e's 10-foot burst is the 4 by 4 square less its corners, its
    // 20-foot burst the 8 by 8 less five squares a corner; 5e's spheres on
    // a grid are the full squares.
    assert_eq!(burst([0, 0], 2, Diagonals::Alternating).len(), 12);
    assert_eq!(burst([0, 0], 4, Diagonals::Alternating).len(), 44);
    assert_eq!(burst([7, -3], 2, Diagonals::Uniform).len(), 16);
    let b = burst([0, 0], 2, Diagonals::Alternating);
    assert!(
        !b.contains(&S(1, 1))
            && !b.contains(&S(-2, -2))
            && b.contains(&S(1, 0))
            && b.contains(&S(-2, -1))
    );
}

#[test]
fn emanations_reach_out_from_every_side_of_a_space() {
    let large = [S(0, 0), S(1, 0), S(0, 1), S(1, 1)];
    let e = emanation(&large, 1, Diagonals::Uniform);
    assert_eq!(e.len(), 16);
    let e = emanation(&large, 2, Diagonals::Alternating);
    // 6 by 6 less the four corners a diagonal pair away.
    assert_eq!(e.len(), 32);
    assert!(!e.contains(&S(-2, -2)) && e.contains(&S(-2, -1)));
}

#[test]
fn cones_spread_by_the_edition_and_lines_skip_touched_corners() {
    // A quarter circle facing +x from a corner holds its ahead squares
    // whose sideways offset is at most their forward offset.
    let c = cone([0, 0], Facing8::PlusX, 3, (1, 1), Diagonals::Alternating);
    assert!(
        c.contains(&S(0, 0))
            && c.contains(&S(0, -1))
            && c.contains(&S(1, 1))
            && !c.contains(&S(2, 1))
    );
    assert!(!c.contains(&S(-1, 0)) && !c.contains(&S(0, 1)));
    let narrow = cone([0, 0], Facing8::PlusX, 3, (1, 2), Diagonals::Uniform);
    assert!(
        narrow
            .iter()
            .all(|s| c.contains(s) || Lattice::distance(S(0, 0), *s, Diagonals::Uniform) <= 3)
    );
    assert!(narrow.len() < cone([0, 0], Facing8::PlusX, 3, (1, 1), Diagonals::Uniform).len());
    // Diagonal cones are the axis cones turned.
    let d = cone([0, 0], Facing8::PlusXPlusZ, 2, (1, 1), Diagonals::Uniform);
    assert!(d.contains(&S(0, 0)) && d.contains(&S(1, 1)) && !d.contains(&S(-1, 0)));
    // A diagonal line passes the squares on its diagonal and none beside.
    assert_eq!(
        line(S(0, 0), S(1, 1), 3, Diagonals::Uniform),
        vec![S(1, 1), S(2, 2), S(3, 3)]
    );
    assert_eq!(
        line(S(0, 0), S(3, 0), 2, Diagonals::Uniform),
        vec![S(1, 0), S(2, 0)]
    );
    // A knight's-move line crosses the squares between.
    assert_eq!(
        line(S(0, 0), S(2, 1), 2, Diagonals::Uniform),
        vec![S(1, 0), S(1, 1), S(2, 1)]
    );
}
