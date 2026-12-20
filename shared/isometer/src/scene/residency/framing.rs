use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FramedBricks {
    pub keys: Vec<[i16; 3]>,
    pub overflow: usize,
    search: Option<SlabWindow>,
    bounds: Option<[[i16; 3]; 2]>,
}

impl FramedBricks {
    pub fn layers(&self) -> Option<[i16; 2]> {
        self.bounds.map(|[low, high]| [low[1], high[1]])
    }

    pub fn extent(&self, [low, top]: [i16; 2]) -> [u32; 3] {
        let height = (i32::from(top) - i32::from(low) + 1).max(1) as u32;
        let (Some(search), Some([least, most])) = (self.search, self.bounds) else {
            return [1, height, 1];
        };
        let span = |axis: usize| (i32::from(most[axis]) - i32::from(least[axis]) + 1).max(1) as u32;
        let edge = BRICK as f32;
        let slab = [f32::from(low) * edge, (f32::from(top) + 1.0) * edge];
        let standing = SlabWindow {
            centre: [0.0, (slab[0] + slab[1]) / 2.0, 0.0],
            ..search
        };
        let region = region(standing, slab);
        let across = |horizontal: usize, axis: usize| {
            region
                .map(|[near, far]| far[horizontal] - near[horizontal])
                .filter(|width| width.is_finite())
                .map_or(span(axis), |width| {
                    ((width / edge).floor() as u32 + 3).clamp(1, span(axis))
                })
        };
        [across(0, 0), height, across(1, 2)]
    }
}

pub fn framed_bricks(
    camera: SlabCamera,
    margin: f32,
    source: &dyn BrickSource,
    capacity: usize,
) -> FramedBricks {
    let Some([low, high]) = source.bounds() else {
        return FramedBricks::default();
    };
    let edge = BRICK as f32;
    let slab = [f32::from(low[1]) * edge, (f32::from(high[1]) + 1.0) * edge];
    let window = grown(camera.window(), margin);
    let frame = Frame::of(window, margin);
    let search = SlabWindow {
        half: [0, 1, 2].map(|axis| window.half[axis] + 2.0 * frame.spread[axis]),
        ..window
    };
    let unframed = FramedBricks {
        keys: Vec::new(),
        overflow: 0,
        search: Some(search),
        bounds: Some([low, high]),
    };
    let Some([near, far]) = region(search, slab) else {
        return unframed;
    };
    let key = |value: f32| (value / edge).floor() as i32;
    let columns = |axis: usize, horizontal: usize| {
        key(near[horizontal]).max(low[axis].into())..=key(far[horizontal]).min(high[axis].into())
    };
    let mut framed = Vec::new();
    for z in columns(2, 1) {
        for x in columns(0, 0) {
            let column = [x as i16, z as i16];
            let layers = source.layers(column);
            for y in layers.start.max(low[1])..layers.end.min(high[1] + 1) {
                let brick = [column[0], y, column[1]];
                if let Some(distance) = frame.distance(brick) {
                    framed.push((distance, brick));
                }
            }
        }
    }
    let overflow = framed.len().saturating_sub(capacity);
    if overflow > 0 {
        framed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        framed.truncate(capacity);
    }
    let mut keys: Vec<_> = framed.into_iter().map(|(_, brick)| brick).collect();
    keys.sort_unstable();
    FramedBricks {
        keys,
        overflow,
        ..unframed
    }
}

fn grown(window: SlabWindow, margin: f32) -> SlabWindow {
    SlabWindow {
        half: [
            window.half[0] + margin,
            window.half[1] + margin,
            window.half[2],
        ],
        ..window
    }
}

struct Frame {
    centre: [f32; 3],
    axes: [[f32; 3]; 3],
    reach: [f32; 3],
    unit: [f32; 2],
    spread: [f32; 3],
}

impl Frame {
    fn of(window: SlabWindow, margin: f32) -> Self {
        let half = BRICK as f32 / 2.0;
        Self {
            centre: window.centre,
            axes: window.axes,
            reach: window.half,
            unit: [
                (window.half[0] - margin).max(f32::EPSILON),
                (window.half[1] - margin).max(f32::EPSILON),
            ],
            spread: window
                .axes
                .map(|axis| half * axis.iter().map(|v| v.abs()).sum::<f32>()),
        }
    }

    fn distance(&self, key: [i16; 3]) -> Option<f32> {
        let half = BRICK as f32 / 2.0;
        let offset = [0, 1, 2].map(|i| f32::from(key[i]) * BRICK as f32 + half - self.centre[i]);
        let mut nearest = 0.0f32;
        for axis in 0..3 {
            let along: f32 = (0..3).map(|i| offset[i] * self.axes[axis][i]).sum();
            let gap = along.abs() - self.spread[axis];
            if gap > self.reach[axis] {
                return None;
            }
            if axis < 2 {
                nearest = nearest.max(gap.max(0.0) / self.unit[axis]);
            }
        }
        Some(nearest)
    }
}

fn region(window: SlabWindow, slab: [f32; 2]) -> Option<[[f32; 2]; 2]> {
    let corners: [[f32; 3]; 8] = std::array::from_fn(|bits| {
        let mut point = window.centre;
        for axis in 0..3 {
            let sign = if bits >> axis & 1 == 1 { 1.0 } else { -1.0 };
            for (i, value) in point.iter_mut().enumerate() {
                *value += sign * window.half[axis] * window.axes[axis][i];
            }
        }
        point
    });
    let mut low = [f32::INFINITY; 2];
    let mut high = [f32::NEG_INFINITY; 2];
    let mut take = |point: [f32; 3]| {
        for (slot, value) in [point[0], point[2]].into_iter().enumerate() {
            low[slot] = low[slot].min(value);
            high[slot] = high[slot].max(value);
        }
    };
    for point in corners {
        if (slab[0]..=slab[1]).contains(&point[1]) {
            take(point);
        }
    }
    for bits in 0..8 {
        for axis in 0..3 {
            if bits >> axis & 1 == 1 {
                continue;
            }
            let (p, q) = (corners[bits], corners[bits | 1 << axis]);
            for level in slab {
                if (p[1] - level) * (q[1] - level) < 0.0 {
                    let t = (level - p[1]) / (q[1] - p[1]);
                    take([0, 1, 2].map(|i| p[i] + t * (q[i] - p[i])));
                }
            }
        }
    }
    (low[0] <= high[0] && low[1] <= high[1]).then_some([low, high])
}
