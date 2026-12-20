use cosmograph::light::Light;
use tenant::{Ambient, LightBlock, Sun};

const SUN_WEIGHT: f32 = 0.62;

pub fn fixed() -> LightBlock {
    isometer::lens::fixed_light()
}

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

pub fn shadowed(mut block: LightBlock, on: bool) -> LightBlock {
    if let Some(sun) = &mut block.sun {
        sun.casts_shadows = on;
    }
    block
}

pub fn daylight(block: &LightBlock) -> f32 {
    block.sun.map_or(0.0, |sun| {
        let strongest = sun.color.into_iter().fold(0.0, f32::max) * sun.intensity;
        (strongest * -sun.direction[1] / 0.5).clamp(0.0, 1.0)
    })
}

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
        assert!((daylight(&fixed()) - 0.992).abs() < 1e-6);
    }
}
