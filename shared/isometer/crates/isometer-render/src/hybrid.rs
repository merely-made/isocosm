use std::num::NonZeroU64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BodyDetail {
    Unavailable,
    Sprite,
    Live,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshClass {
    Slow,
    Medium,
    Fast,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HybridPolicy {
    bands: [[f32; 2]; 3],
    periods: [NonZeroU64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodyChoice {
    pub detail: BodyDetail,
    pub refresh: RefreshClass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodySelection {
    pub choice: BodyChoice,
    pub request_live_detail: bool,
}

impl HybridPolicy {
    pub fn new(bands: [[f32; 2]; 3], periods: [NonZeroU64; 3]) -> Option<Self> {
        let thresholds = bands.iter().flatten().copied();
        if bands[0][0] < 0.0
            || !thresholds.clone().all(f32::is_finite)
            || !thresholds.is_sorted()
            || !periods.iter().rev().is_sorted()
        {
            return None;
        }
        Some(Self { bands, periods })
    }

    pub fn refresh_period(self, class: RefreshClass) -> NonZeroU64 {
        self.periods[class as usize]
    }

    pub fn select(
        self,
        pixels: f32,
        previous: Option<BodyChoice>,
        examined: bool,
        held: BodyDetail,
    ) -> BodySelection {
        use BodyDetail::{Live, Sprite};
        use RefreshClass::{Fast, Medium, Slow};

        let pixels = if pixels.is_finite() {
            pixels.max(0.0)
        } else {
            0.0
        };
        let above =
            |band: usize, was_above: bool| pixels >= self.bands[band][usize::from(!was_above)];
        let wants_live = examined || above(2, previous.is_some_and(|p| p.detail == Live));
        let detail = (if wants_live { Live } else { Sprite }).min(held);
        let refresh = if above(1, previous.is_some_and(|p| p.refresh == Fast)) {
            Fast
        } else if above(0, previous.is_some_and(|p| p.refresh != Slow)) {
            Medium
        } else {
            Slow
        };

        BodySelection {
            choice: BodyChoice { detail, refresh },
            request_live_detail: examined && held < Live,
        }
    }
}
