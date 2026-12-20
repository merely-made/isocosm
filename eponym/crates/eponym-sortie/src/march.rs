use eponym_play::walking::{WALKER_HEIGHT, step};
use isometer_space::volume::Volume;

pub fn toward(volume: &Volume, at: [i32; 3], goal: [i32; 2], shoulder: &mut i8) -> [i32; 3] {
    let heading = [(goal[0] - at[0]).signum(), (goal[1] - at[2]).signum()];
    if heading == [0, 0] {
        return at;
    }
    let attempt =
        |from: [i32; 3], h: [i32; 2]| step(volume, from, [from[0] + h[0], from[1], from[2] + h[1]]);

    let direct = attempt(at, heading);
    if direct != at {
        *shoulder = 0;
        return direct;
    }
    let side = |sign: i8| {
        if sign >= 0 {
            [heading[1], -heading[0]]
        } else {
            [-heading[1], heading[0]]
        }
    };
    let first = if *shoulder == 0 { 1 } else { *shoulder };
    let along = attempt(at, side(first));
    if along != at {
        *shoulder = first;
        return along;
    }
    let other = attempt(at, side(-first));
    if other != at {
        *shoulder = -first;
        return other;
    }
    at
}

pub fn arrived(at: [i32; 3], goal: [i32; 2]) -> bool {
    at[0] == goal[0] && at[2] == goal[1]
}

pub fn apart(a: [i32; 3], b: [i32; 3]) -> i32 {
    (a[0] - b[0]).abs().max((a[2] - b[2]).abs())
}

pub fn stand(volume: &Volume, x: i32, z: i32) -> Option<[i32; 3]> {
    let ground = volume.ground();
    let top = ground.surface(x, z)?;
    let at = [x, top + 1, z];
    ground.stands(at, WALKER_HEIGHT).then_some(at)
}
