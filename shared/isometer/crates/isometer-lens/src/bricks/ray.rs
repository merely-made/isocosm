use super::BrickMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrickRayHit {
    pub material: u8,
    pub voxel: [i32; 3],
    pub distance: f32,
    pub point: [f32; 3],
    pub normal: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrickRayError {
    InvalidRay,
    Missing,
    TraversalLimit,
}

impl std::fmt::Display for BrickRayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => f.write_str("terrain has not loaded here"),
            Self::InvalidRay => f.write_str("invalid presented-terrain ray"),
            Self::TraversalLimit => f.write_str("presented-terrain traversal budget exhausted"),
        }
    }
}

impl std::error::Error for BrickRayError {}

impl BrickMap {
    pub fn trace_ray(
        &self,
        origin: [f32; 3],
        direction: [f32; 3],
        far: f32,
    ) -> Result<Option<BrickRayHit>, BrickRayError> {
        if !origin.into_iter().chain(direction).all(f32::is_finite)
            || !far.is_finite()
            || far <= 0.0
        {
            return Err(BrickRayError::InvalidRay);
        }
        let length = direction
            .iter()
            .map(|&v| f64::from(v).powi(2))
            .sum::<f64>()
            .sqrt();
        if length == 0.0 {
            return Err(BrickRayError::InvalidRay);
        }
        let direction = direction.map(|v| (f64::from(v) / length) as f32);
        let pages = self.pages();
        let space = pages.space(self.origin(), 0);
        let modulus::pages::Trace::Resolved(trace) = pages
            .trace_skip(&space, origin, direction, far, i32::MAX, 0)
            .trace
        else {
            return Err(BrickRayError::Missing);
        };
        match trace {
            modulus::BrickTrace::Hit(hit) => Ok(Some(BrickRayHit {
                material: hit.material,
                voxel: hit.voxel,
                distance: hit.t,
                point: [0, 1, 2].map(|i| origin[i] + direction[i] * hit.t),
                normal: hit.normal,
            })),
            modulus::BrickTrace::Clear => Ok(None),
            modulus::BrickTrace::Exhausted => Err(BrickRayError::TraversalLimit),
        }
    }
}

#[cfg(test)]
#[path = "ray_tests.rs"]
mod tests;
