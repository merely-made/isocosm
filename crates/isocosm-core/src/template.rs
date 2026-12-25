
use crate::iso::TileCoord;

pub fn away(from: TileCoord, to: TileCoord) -> (i32, i32) {
    ((to.0 - from.0).signum(), (to.1 - from.1).signum())
}

pub fn compass(step: (i32, i32)) -> Option<&'static str> {
    Some(match step {
        (0, -1) => "n",
        (1, -1) => "ne",
        (1, 0) => "e",
        (1, 1) => "se",
        (0, 1) => "s",
        (-1, 1) => "sw",
        (-1, 0) => "w",
        (-1, -1) => "nw",
        _ => return None,
    })
}

pub fn push_path(
    at: TileCoord,
    step: (i32, i32),
    tiles: u32,
    mut passable: impl FnMut(TileCoord) -> bool,
) -> Option<TileCoord> {
    if step == (0, 0) || tiles == 0 {
        return None;
    }
    let mut landed = None;
    let mut cur = at;
    for _ in 0..tiles {
        let next = (cur.0 + step.0, cur.1 + step.1);
        if !passable(next) {
            break;
        }
        cur = next;
        landed = Some(cur);
    }
    landed
}

pub fn distance(a: TileCoord, b: TileCoord) -> u32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs()) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chebyshev_distance() {
        assert_eq!(distance((0, 0), (3, 0)), 3);
        assert_eq!(distance((0, 0), (3, 2)), 3);
        assert_eq!(distance((1, 1), (4, 5)), 4);
    }
}
