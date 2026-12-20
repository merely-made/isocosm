use super::*;

impl BodyLayer {
    pub fn posed_part_bounds(
        &mut self,
        body: &SceneBody<'_>,
        volumes: SceneVolumes<'_>,
        part: PartId,
    ) -> Result<Option<([f32; 3], [f32; 3])>, String> {
        let (mesh, _) = self
            .project(body, volumes)
            .map_err(|error| format!("body projection: {error:?}"))?;
        Ok(part_box(posed(body, &mesh), &mesh, part))
    }

    pub fn eye(
        &mut self,
        body: &SceneBody<'_>,
        volumes: SceneVolumes<'_>,
        part: Option<PartId>,
    ) -> Result<Option<[f32; 3]>, String> {
        for part in part.into_iter().chain([body.document.root]) {
            if let Some((min, max)) = self.posed_part_bounds(body, volumes, part)? {
                return Ok(Some([(min[0] + max[0]) * 0.5, max[1], (min[2] + max[2]) * 0.5]));
            }
        }
        Ok(None)
    }
}

pub fn eye_of(
    body: &SceneBody<'_>,
    volumes: SceneVolumes<'_>,
    part: Option<PartId>,
) -> Result<Option<[f32; 3]>, String> {
    let mut projector = LiveBodyProjector::default();
    let (mesh, _) = match volumes {
        SceneVolumes::Voxels(map) => projector.project_body(body.document, map),
        SceneVolumes::DeclaredSolid(solid) => projector.project_body(body.document, solid),
    }
    .map_err(|error| format!("body projection: {error:?}"))?;
    for part in part.into_iter().chain([body.document.root]) {
        if let Some((min, max)) = part_box(posed(body, &mesh), &mesh, part) {
            return Ok(Some([(min[0] + max[0]) * 0.5, max[1], (min[2] + max[2]) * 0.5]));
        }
    }
    Ok(None)
}

pub(super) fn part_box(live: LiveBody<'_>, mesh: &BodyMesh, part: PartId) -> Option<([f32; 3], [f32; 3])> {
    let placement = mesh.placements.iter().find(|p| p.part == part)?;
    let quads = mesh.mesh_for(placement.volume)?.quads.len();
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for index in 0..quads {
        for corner in isometer_render::live_body::posed_quad(live, part, index).ok()? {
            for axis in 0..3 {
                min[axis] = min[axis].min(corner[axis]);
                max[axis] = max[axis].max(corner[axis]);
            }
        }
    }
    (min[0] <= max[0]).then_some((min, max))
}

pub fn below_the_eye(document: &BodyDocument, sensing: Option<PartId>) -> BodyDocument {
    let part = sensing.filter(|part| document.part(*part).is_some_and(|p| !p.severed)).unwrap_or(document.root);
    let top = |id: PartId| Some(document.world_pivot(id)?[1] + document.part(id)?.half_extent[1]);
    let mut drawn = document.clone();
    let Some(eye) = top(part) else { return drawn };
    for p in &mut drawn.parts {
        if top(p.id).is_none_or(|t| t >= eye) {
            p.severed = true;
        }
    }
    drawn
}
