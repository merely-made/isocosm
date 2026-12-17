// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The one light block terrain and bodies read (rulings 472, 971): the
//! stack's `LightBlock`, made once from the sim's sun and handed to the
//! scene's terrain and, scaled by `--body-light`, to its bodies. Both read
//! the same block, so they cannot disagree.

use cosmograph::light::Light;
use tenant::{Ambient, LightBlock, Sun};

/// The sun's weight in the terrain's Lambert term at full strength: the
/// tracer's literal 0.62 (ruling 970); ambient is the light's own.
const SUN_WEIGHT: f32 = 0.62;

/// Ruling 970's fixed sun, the tracer's own: the bench default.
pub fn fixed() -> LightBlock {
    isometer::lens::fixed_light()
}

/// The sim's light (971): its sun at [`SUN_WEIGHT`], white ambient.
pub fn from_sim(light: Light) -> LightBlock {
    LightBlock {
        sun: light.sun.map(|sun| Sun {
            direction: sun.direction.map(|c| -c),
            color: sun.colour,
            intensity: sun.intensity * SUN_WEIGHT,
            casts_shadows: false,
        }),
        ambient: Ambient { color: [1.0; 3], intensity: light.ambient },
        points: Vec::new(),
    }
}

/// `block` with every term scaled by `scale`, as `--body-light` scales the
/// bodies' (1 matches the terrain, 0 is dark).
pub fn scaled(block: &LightBlock, scale: f32) -> LightBlock {
    LightBlock {
        sun: block.sun.map(|sun| Sun { intensity: sun.intensity * scale, ..sun }),
        ambient: Ambient { intensity: block.ambient.intensity * scale, ..block.ambient },
        points: block
            .points
            .iter()
            .map(|point| tenant::PointLight { intensity: point.intensity * scale, ..*point })
            .collect(),
    }
}

/// `block` with its sun stopped by whatever stands in its way, or not.
pub fn shadowed(mut block: LightBlock, on: bool) -> LightBlock {
    if let Some(sun) = &mut block.sun {
        sun.casts_shadows = on;
    }
    block
}

/// How bright the sky reads, 0 at night to 1 by mid-morning: the sun's
/// strongest channel times its height, over half the tracer's full sun.
pub fn daylight(block: &LightBlock) -> f32 {
    block.sun.map_or(0.0, |sun| {
        let strongest = sun.color.into_iter().fold(0.0, f32::max) * sun.intensity;
        (strongest * -sun.direction[1] / 0.5).clamp(0.0, 1.0)
    })
}

/// Where the sky comes from: the sim at the presented tick, the sim at a
/// named tick (a bench's dawn, noon, dusk or night), or ruling 970's fixed sun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SunSource {
    Sim,
    Fixed,
    At(u64),
}

impl SunSource {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "sim" => Some(Self::Sim),
            "fixed" => Some(Self::Fixed),
            tick => tick.parse().ok().map(Self::At),
        }
    }

    pub fn block(self, rules: &cosmograph::rules::Rules, tick: u64) -> LightBlock {
        match self {
            Self::Fixed => fixed(),
            Self::Sim => from_sim(cosmograph::light::at(rules, tick, None)),
            Self::At(at) => from_sim(cosmograph::light::at(rules, at, None)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmograph::{Founding, light, preset::Preset};

    fn rules(preset: Option<Preset>) -> cosmograph::rules::Rules {
        Founding { seed: 9, sites: 3, population: 24, cohort_size: 8, lineages: 2, preset,
            ..Default::default() }.generate().unwrap().rules
    }

    fn unit(v: [f32; 3]) -> [f32; 3] {
        let len = v.iter().map(|c| c * c).sum::<f32>().sqrt();
        v.map(|c| c / len)
    }

    /// The sim's tidal lock reproduces ruling 970's fixed sun, the tracer's.
    #[test]
    fn the_fixed_block_is_the_tracers_default() {
        let fixed = fixed();
        let locked = rules(Some(Preset::TidalShelf));
        let block = from_sim(light::at(&locked, 12_345, None));
        let (sun, want) = (block.sun.expect("a sun"), fixed.sun.expect("a sun"));
        let (a, b) = (unit(sun.direction), unit(want.direction));
        assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6), "{a:?} vs {b:?}");
        assert!((block.ambient.intensity - fixed.ambient.intensity).abs() < 1e-6);
        let weight = |sun: Sun| sun.color.map(|c| c * sun.intensity);
        assert!(weight(sun).iter().zip(weight(want)).all(|(a, b)| (a - b).abs() < 1e-6));
    }

    /// The CPU control (972): across a day and a season the block is valid
    /// and the sun's weight is the sim's at [`SUN_WEIGHT`].
    #[test]
    fn the_block_carries_the_sims_sun_across_a_day_and_a_season() {
        for preset in [None, Some(Preset::HeavyDeep), Some(Preset::LongYear)] {
            let rules = rules(preset);
            for tick in (0..3 * 1_440).step_by(37).chain([131_490, 394_470]) {
                let sim = light::at(&rules, tick, None);
                let block = from_sim(sim);
                assert!(block.is_valid(), "tick {tick}");
                assert_eq!(block.ambient.intensity, sim.ambient);
                if let (Some(lit), Some(sun)) = (block.sun, sim.sun) {
                    assert!(lit.direction.iter().zip(sun.direction).all(|(d, t)| *d == -t));
                    for channel in 0..3 {
                        let weight = lit.color[channel] * lit.intensity;
                        let want = sun.colour[channel] * sun.intensity * SUN_WEIGHT;
                        assert!((weight - want).abs() < 1e-6, "tick {tick}");
                    }
                }
            }
        }
    }

    #[test]
    fn night_is_ambient_only_and_body_light_scales_every_term() {
        let night = from_sim(light::at(&rules(None), 0, None));
        assert_eq!(night.sun.map_or(0.0, |sun| sun.intensity), 0.0);
        assert!(night.ambient.intensity < 0.38);
        assert_eq!(daylight(&night), 0.0);
        let mut torchlit = fixed();
        torchlit.points.push(tenant::PointLight {
            position: [1.0, 2.0, 3.0],
            color: [1.0, 0.5, 0.2],
            intensity: 4.0,
            radius: 6.0,
            casts_shadows: false,
        });
        let dark = scaled(&torchlit, 0.0);
        assert!(dark.is_valid());
        assert_eq!(dark.ambient.intensity, 0.0);
        assert_eq!(dark.sun.expect("sun").intensity, 0.0);
        assert_eq!(dark.points[0].intensity, 0.0);
        assert_eq!(scaled(&torchlit, 1.0), torchlit);
        // The fixed sun is full daylight (0.62 at height 0.8, over 0.5).
        assert!((daylight(&fixed()) - 0.992).abs() < 1e-6);
    }
}
