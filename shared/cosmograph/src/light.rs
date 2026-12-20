use crate::{
    rules::{Rules, year_ticks},
    schema::{Site, Tick},
};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

mod credit;
pub use credit::CreditRule;
pub(crate) use credit::{SunMemo, sunlight_credit};

pub const DAY_MICROSECONDS: u64 = 86_400_000_000;

pub const LATITUDE: &str = "light:latitude";
pub const DEFAULT_LATITUDE: i64 = 4_000;

pub const FIXED_TOWARD_SUN: [f64; 3] = [0.4, 0.8, 0.3];
pub const DAY_AMBIENT: f32 = 0.38;
pub const NIGHT_AMBIENT: f32 = 0.10;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SunRules {
    pub tidal_lock: bool,
    pub tilt: u32,
    pub intensity_percent: u32,
    pub colour: [u32; 3],
    #[serde(default, skip_serializing_if = "is_zero")]
    pub start_hour: u32,
}

fn is_zero(hour: &u32) -> bool { *hour == 0 }

impl Default for SunRules {
    fn default() -> Self {
        Self {
            tidal_lock: false,
            tilt: 2_350,
            intensity_percent: 100,
            colour: [1_000; 3],
            start_hour: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    pub direction: [f32; 3],
    pub intensity: f32,
    pub colour: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub sun: Option<Sun>,
    pub ambient: f32,
}

fn smoothstep(low: f64, high: f64, x: f64) -> f64 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn at(rules: &Rules, tick: Tick, site: Option<&Site>) -> Light {
    let sun_rules = rules.sun.clone().unwrap_or_default();
    let strength = f64::from(sun_rules.intensity_percent) / 100.0;
    let ambient_by_day = NIGHT_AMBIENT + (DAY_AMBIENT - NIGHT_AMBIENT) * strength as f32;
    let colour = sun_rules.colour.map(|c| c as f32 / 1_000.0);

    let toward = if sun_rules.tidal_lock {
        let [x, y, z] = FIXED_TOWARD_SUN;
        let len = (x * x + y * y + z * z).sqrt();
        [x / len, y / len, z / len]
    } else {
        let unit = rules.tick_microseconds().max(1);
        let day = (DAY_MICROSECONDS / unit).max(1);
        let year = year_ticks(unit);
        let tick = tick + u64::from(sun_rules.start_hour % 24) * day / 24;
        let hour = TAU * ((tick % day) as f64 / day as f64 - 0.5);
        let season = TAU * ((tick % year) as f64 / year as f64);
        let declination = (f64::from(sun_rules.tilt) / 100.0).to_radians() * season.sin();
        let latitude = site
            .and_then(|s| s.conditions.get(LATITUDE).copied())
            .unwrap_or(DEFAULT_LATITUDE) as f64
            / 100.0;
        let lat = latitude.to_radians();
        let up = lat.sin() * declination.sin() + lat.cos() * declination.cos() * hour.cos();
        let east = -declination.cos() * hour.sin();
        let north = declination.sin() * lat.cos() - declination.cos() * lat.sin() * hour.cos();
        [east, up, -north]
    };

    let up = toward[1];
    if up <= 0.0 {
        return Light { sun: None, ambient: NIGHT_AMBIENT };
    }
    let rise = if sun_rules.tidal_lock { 1.0 } else { smoothstep(0.0, 0.2, up) };
    let intensity = match rules.sunlight_credit {
        CreditRule::Legacy => (rise * strength).clamp(0.0, 1.0) as f32,
        CreditRule::FixedV1 => credit::rendered_intensity(rules, tick, site),
    };
    let ambient = if sun_rules.tidal_lock {
        ambient_by_day
    } else {
        let day_share = smoothstep(-0.1, 0.25, up) as f32;
        NIGHT_AMBIENT + (ambient_by_day - NIGHT_AMBIENT) * day_share
    };
    Light {
        sun: Some(Sun {
            direction: toward.map(|c| c as f32),
            intensity,
            colour,
        }),
        ambient,
    }
}
