use std::sync::atomic::{AtomicU64, Ordering};

use isometer_core::PartId;
use isometer_core::ground::BRICK;
use isometer_lens::{BrickRayHit, TraceCamera};

use crate::anchors::GlyphAnchor;
use crate::bodies::{PartAddress, SceneBody, SceneVolumes, SubjectKey};
use crate::camera::SlabCamera;
use crate::scene::Scene;

pub(crate) mod snapshot;
pub use snapshot::{QuerySnapshot, QuerySnapshotStats};

static NEXT_QUERY_FRAME: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyPick {
    pub address: PartAddress,
    pub frame: u64,
    pub distance: f32,
    pub point: [f32; 3],
    pub tied: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainHit {
    pub point: [f32; 3],
    pub brick: [i16; 3],
    pub voxel: [i32; 3],
    pub normal: [f32; 3],
    pub distance: f32,
    pub material: u8,
}

impl TerrainHit {
    fn of(hit: BrickRayHit) -> Self {
        Self {
            point: hit.point,
            brick: hit.voxel.map(|v| v.div_euclid(BRICK) as i16),
            voxel: hit.voxel,
            normal: hit.normal,
            distance: hit.distance,
            material: hit.material,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    Body(BodyPick),
    Terrain(TerrainHit),
}

#[derive(Clone, Debug, PartialEq)]
pub enum BodyPickError {
    NotReady,
    InvalidCoordinates,
    CapsuleFallback,
    Body(isometer_render::live_body::BodyQueryError),
    Terrain(isometer_lens::BrickRayError),
}

#[derive(Clone, Copy)]
pub(crate) struct PresentedFrame {
    pub camera: SlabCamera,
    pub generation: u64,
    pub terrain: bool,
}

impl Scene {
    pub fn invalidate_query(&mut self) {
        self.presented = None;
    }

    pub fn presented_camera(&self) -> Option<SlabCamera> {
        self.presented.map(|frame| frame.camera)
    }

    pub fn query_generation(&self) -> Option<u64> {
        self.presented.map(|frame| frame.generation)
    }

    pub(crate) fn complete_query_frame(&mut self, camera: SlabCamera, terrain: bool) {
        let Ok(generation) =
            NEXT_QUERY_FRAME.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(1)
            })
        else {
            self.presented = None;
            return;
        };
        self.presented = Some(PresentedFrame {
            camera,
            generation,
            terrain,
        });
    }

    pub fn set_body_focus(&mut self, subject: Option<SubjectKey>, selected: Option<PartAddress>) {
        if self.bodies_mut().set_focus(subject, selected) {
            self.invalidate_query();
        }
    }

    pub fn presentation_bounds(
        &mut self,
        body: &SceneBody<'_>,
        volumes: SceneVolumes<'_>,
    ) -> Result<Option<([f32; 3], [f32; 3])>, String> {
        self.bodies_mut().presentation_bounds(body, volumes)
    }

    pub fn eye(
        &mut self,
        body: &SceneBody<'_>,
        volumes: SceneVolumes<'_>,
        part: Option<PartId>,
    ) -> Result<Option<[f32; 3]>, String> {
        self.bodies_mut().eye(body, volumes, part)
    }

    pub fn part_bounds(&self, subject: SubjectKey, part: PartId) -> Option<([f32; 3], [f32; 3])> {
        self.bodies().part_bounds(subject, part)
    }

    pub fn glyph_anchors(
        &mut self,
        body: &SceneBody<'_>,
        volumes: SceneVolumes<'_>,
        selected: Option<PartAddress>,
    ) -> Result<Vec<GlyphAnchor>, String> {
        self.bodies_mut().glyph_anchors(body, volumes, selected)
    }

    fn ndc_of_pixel(&self, pixel: [u32; 2]) -> Result<[f32; 2], BodyPickError> {
        if pixel[0] >= self.width || pixel[1] >= self.height {
            return Err(BodyPickError::InvalidCoordinates);
        }
        Ok([
            2.0 * (pixel[0] as f32 + 0.5) / self.width as f32 - 1.0,
            1.0 - 2.0 * (pixel[1] as f32 + 0.5) / self.height as f32,
        ])
    }

    fn pick_ray(
        &self,
        ndc: [f32; 2],
    ) -> Result<(PresentedFrame, TraceCamera, [f32; 3], [f32; 3]), BodyPickError> {
        if ndc
            .iter()
            .any(|v| !v.is_finite() || !(-1.0..=1.0).contains(v))
        {
            return Err(BodyPickError::InvalidCoordinates);
        }
        let frame = self.presented.ok_or(BodyPickError::NotReady)?;
        if self.bodies().stats.fallback_bodies != 0 {
            return Err(BodyPickError::CapsuleFallback);
        }
        let camera = frame.camera.trace().ok_or(BodyPickError::NotReady)?;
        let (origin, direction) = camera
            .ray_at(ndc)
            .ok_or(BodyPickError::InvalidCoordinates)?;
        Ok((frame, camera, origin, direction))
    }

    fn terrain_under(
        &self,
        frame: PresentedFrame,
        camera: TraceCamera,
        origin: [f32; 3],
        direction: [f32; 3],
    ) -> Result<Option<BrickRayHit>, BodyPickError> {
        if !frame.terrain {
            return Ok(None);
        }
        self.terrain_ray(origin, direction, camera.far())
            .map_err(BodyPickError::Terrain)
    }

    pub fn pick_pixel(&self, pixel: [u32; 2]) -> Result<Option<BodyPick>, BodyPickError> {
        let ndc = self.ndc_of_pixel(pixel)?;
        self.pick_ndc(ndc)
    }

    pub fn pick_at_pixel(&self, pixel: [u32; 2]) -> Result<Option<Pick>, BodyPickError> {
        let ndc = self.ndc_of_pixel(pixel)?;
        self.pick(ndc)
    }

    pub fn pick(&self, ndc: [f32; 2]) -> Result<Option<Pick>, BodyPickError> {
        let (frame, camera, origin, direction) = self.pick_ray(ndc)?;
        let body = self
            .bodies()
            .pick(origin, direction, camera.far(), frame.camera.clip())
            .map_err(BodyPickError::Body)?;
        let terrain = self.terrain_under(frame, camera, origin, direction)?;
        Ok(nearest(frame.generation, body, terrain))
    }

    pub fn pick_ground(&self, ndc: [f32; 2]) -> Result<Option<Pick>, BodyPickError> {
        let (frame, camera, origin, direction) = self.pick_ray(ndc)?;
        let terrain = self.terrain_under(frame, camera, origin, direction)?;
        Ok(nearest(frame.generation, None, terrain))
    }

    pub fn pick_ndc(&self, ndc: [f32; 2]) -> Result<Option<BodyPick>, BodyPickError> {
        let (frame, camera, origin, direction) = self.pick_ray(ndc)?;
        let Some((address, hit)) = self
            .bodies()
            .pick(origin, direction, camera.far(), frame.camera.clip())
            .map_err(BodyPickError::Body)?
        else {
            return Ok(None);
        };
        let terrain = self.terrain_under(frame, camera, origin, direction)?;
        if terrain.is_some_and(|terrain| terrain.distance <= hit.distance) {
            return Ok(None);
        }
        Ok(Some(BodyPick {
            address,
            frame: frame.generation,
            distance: hit.distance,
            point: hit.point,
            tied: hit.tied,
        }))
    }

    pub fn validate_pick(
        &mut self,
        pick: BodyPick,
        body: &SceneBody<'_>,
        volumes: SceneVolumes<'_>,
    ) -> bool {
        self.query_generation() == Some(pick.frame)
            && self
                .bodies_mut()
                .validate_address(pick.address, body, volumes)
    }

    pub fn select_part(
        &self,
        subject: SubjectKey,
        current: Option<PartAddress>,
        backwards: bool,
    ) -> Option<PartAddress> {
        self.presented?;
        self.bodies().select_part(subject, current, backwards)
    }
}

fn nearest(
    generation: u64,
    body: Option<(PartAddress, isometer_render::live_body::BodyHit)>,
    terrain: Option<BrickRayHit>,
) -> Option<Pick> {
    let body = match body {
        Some((_, hit)) if terrain.is_some_and(|ground| ground.distance <= hit.distance) => None,
        other => other,
    };
    match (body, terrain) {
        (Some((address, hit)), _) => Some(Pick::Body(BodyPick {
            address,
            frame: generation,
            distance: hit.distance,
            point: hit.point,
            tied: hit.tied,
        })),
        (None, Some(ground)) => Some(Pick::Terrain(TerrainHit::of(ground))),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod perspective_tests;
