use super::super::{DeclaredExtentVolumes, PlacedBody};
use isometer::{SkinBody, SkinRules, SubjectKey};

pub(crate) use cosmograph::attention::spatial::skin_parts;

pub(crate) fn body_volumes(bodies: &mut [PlacedBody]) -> Result<DeclaredExtentVolumes, String> {
    let mut skin = isometer::skin(
        bodies.iter().map(|body| SkinBody {
            subject: SubjectKey(body.id),
            document: &body.document,
            parts: &body.parts,
            seed: body.id,
        }),
        &SkinRules::default(),
    )
    .map_err(|why| format!("native body appearance: {why:?}"))?;
    for body in bodies.iter_mut() {
        let subject = SubjectKey(body.id);
        if let Some(document) = skin.documents.remove(&subject) {
            body.document = document;
        }
        body.materials = skin.marks.remove(&subject).unwrap_or_default();
        body.palette = skin.palettes.remove(&subject).unwrap_or_default();
    }
    Ok(skin.volumes)
}
