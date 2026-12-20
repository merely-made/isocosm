use std::hash::{DefaultHasher, Hash, Hasher};

use isometer_core::LIGHT_POINTS;
pub use tenant::{Ambient, LIGHT_BLOCK_WGSL, LightBlock, LightError, PointLight, Sun};

pub(crate) const LIGHT_LEN: usize = LightBlock::packed_len(LIGHT_POINTS);

pub(crate) fn light_wgsl() -> String {
    format!("const LIGHT_POINTS: u32 = {LIGHT_POINTS}u;\n{LIGHT_BLOCK_WGSL}\n")
}

pub(crate) fn packed(block: &LightBlock) -> Result<[[f32; 4]; LIGHT_LEN], LightError> {
    Ok(block
        .packed(LIGHT_POINTS)?
        .try_into()
        .expect("packed_len vec4s"))
}

pub fn quantized(block: &LightBlock, step: f32) -> LightBlock {
    if !(step.is_finite() && step > 0.0) {
        return block.clone();
    }
    let round = |value: f32| (value / step).round() * step;
    let lit = |color: [f32; 3], intensity: f32| color.map(|c| round(c * intensity));
    LightBlock {
        sun: block.sun.map(|sun| {
            let direction = sun.direction.map(round);
            let length = direction.iter().map(|v| v * v).sum::<f32>().sqrt();
            Sun {
                direction: if length > 0.0 {
                    direction.map(|v| v / length)
                } else {
                    sun.direction
                },
                color: lit(sun.color, sun.intensity),
                intensity: 1.0,
                ..sun
            }
        }),
        ambient: Ambient {
            color: lit(block.ambient.color, block.ambient.intensity),
            intensity: 1.0,
        },
        points: block
            .points
            .iter()
            .map(|point| PointLight {
                position: point.position.map(round),
                color: lit(point.color, point.intensity),
                intensity: 1.0,
                radius: round(point.radius).max(step),
                ..*point
            })
            .collect(),
    }
}

pub fn stamp(block: &LightBlock) -> u64 {
    let mut hasher = DefaultHasher::new();
    let bits = |v: &[f32], h: &mut DefaultHasher| v.iter().for_each(|x| x.to_bits().hash(h));
    if let Some(sun) = block.sun {
        bits(&sun.direction, &mut hasher);
        bits(&sun.color.map(|c| c * sun.intensity), &mut hasher);
        sun.casts_shadows.hash(&mut hasher);
    }
    bits(
        &block.ambient.color.map(|c| c * block.ambient.intensity),
        &mut hasher,
    );
    for point in &block.points {
        bits(&point.position, &mut hasher);
        bits(&point.color.map(|c| c * point.intensity), &mut hasher);
        point.radius.to_bits().hash(&mut hasher);
        point.casts_shadows.hash(&mut hasher);
    }
    hasher.finish().max(1)
}

pub fn local(
    block: &LightBlock,
    origin: [f32; 3],
    scale: f32,
    (min, max): ([f32; 3], [f32; 3]),
) -> LightBlock {
    let gap = |point: &PointLight| -> f32 {
        (0..3)
            .map(|k| {
                (min[k] - point.position[k])
                    .max(point.position[k] - max[k])
                    .max(0.0)
                    .powi(2)
            })
            .sum()
    };
    let reaching = block
        .points
        .iter()
        .filter(|point| gap(point) < point.radius * point.radius);
    LightBlock {
        points: keep_nearest(reaching, gap)
            .into_iter()
            .map(|point| PointLight {
                position: std::array::from_fn(|k| (point.position[k] - origin[k]) / scale),
                radius: point.radius / scale,
                intensity: point.intensity / (scale * scale),
                ..*point
            })
            .collect(),
        ..block.clone()
    }
}

pub fn nearest(block: &LightBlock, at: [f32; 3]) -> LightBlock {
    let distance =
        |point: &PointLight| -> f32 { (0..3).map(|k| (point.position[k] - at[k]).powi(2)).sum() };
    LightBlock {
        points: keep_nearest(block.points.iter(), distance)
            .into_iter()
            .copied()
            .collect(),
        ..block.clone()
    }
}

fn keep_nearest<'a>(
    points: impl Iterator<Item = &'a PointLight>,
    key: impl Fn(&PointLight) -> f32,
) -> Vec<&'a PointLight> {
    let mut ranked: Vec<(usize, &PointLight)> = points.enumerate().collect();
    if ranked.len() > LIGHT_POINTS {
        ranked.sort_by(|a, b| key(a.1).total_cmp(&key(b.1)).then(a.0.cmp(&b.0)));
        ranked.truncate(LIGHT_POINTS);
        ranked.sort_by_key(|(index, _)| *index);
    }
    ranked.into_iter().map(|(_, point)| point).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn torch(position: [f32; 3]) -> PointLight {
        PointLight {
            position,
            color: [1.0, 0.5, 0.25],
            intensity: 3.0,
            radius: 6.0,
            casts_shadows: false,
        }
    }

    #[test]
    fn a_local_block_keeps_each_surface_s_light_and_drops_what_cannot_reach() {
        let block = LightBlock {
            points: vec![torch([4.0, 2.0, 0.0]), torch([40.0, 0.0, 0.0])],
            ..Default::default()
        };
        let (origin, scale) = ([1.0, 1.0, 1.0], 2.0);
        let local = local(&block, origin, scale, ([0.0; 3], [3.0; 3]));
        assert_eq!(local.points.len(), 1, "the far torch reaches nothing");
        let light = |p: &PointLight, at: [f32; 3]| {
            let d2: f32 = (0..3).map(|k| (p.position[k] - at[k]).powi(2)).sum();
            let r = d2.sqrt() / p.radius;
            p.intensity * (1.0 - r.powi(4)).max(0.0).powi(2) / d2
        };
        let world = [2.0, 1.5, 0.5];
        let baked = world.map(|_| 0.0);
        let baked: [f32; 3] = std::array::from_fn(|k| (world[k] - origin[k]) / scale + baked[k]);
        let (a, b) = (
            light(&block.points[0], world),
            light(&local.points[0], baked),
        );
        assert!((a - b).abs() <= 1e-5 * a, "{a} vs {b}");
    }

    #[test]
    fn a_frame_keeps_the_nearest_points_in_their_order() {
        let block = LightBlock {
            points: (0..LIGHT_POINTS + 4)
                .map(|i| torch([(LIGHT_POINTS + 4 - i) as f32, 0.0, 0.0]))
                .collect(),
            ..Default::default()
        };
        let kept = nearest(&block, [0.0; 3]);
        assert_eq!(kept.points.len(), LIGHT_POINTS);
        assert_eq!(kept.points[..], block.points[4..]);
        assert_eq!(
            nearest(&kept, [0.0; 3]),
            kept,
            "a block that fits is kept whole"
        );
        let wide = local(&block, [0.0; 3], 1.0, ([0.0; 3], [30.0; 3]));
        assert_eq!(wide.points.len(), LIGHT_POINTS);
    }

    #[test]
    fn quantizing_rounds_every_term_and_equal_blocks_stamp_alike() {
        let block = LightBlock {
            points: vec![torch([4.01, 2.0, 0.0])],
            ..Default::default()
        };
        let near = LightBlock {
            points: vec![torch([3.99, 2.0, 0.0])],
            ..Default::default()
        };
        assert_ne!(stamp(&block), stamp(&near));
        assert_eq!(
            stamp(&quantized(&block, 0.25)),
            stamp(&quantized(&near, 0.25))
        );
        assert_eq!(quantized(&block, 0.0), block);
        let moved = LightBlock {
            points: vec![torch([4.5, 2.0, 0.0])],
            ..Default::default()
        };
        assert_ne!(
            stamp(&quantized(&block, 0.25)),
            stamp(&quantized(&moved, 0.25))
        );
    }
}
