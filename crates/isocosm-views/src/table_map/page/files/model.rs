use super::*;
use crate::appearance::LookInput;
use crate::scene::TokenBodies;
use isocosm_core::TokenId;
use isometer::mesh::LiveBodyProjector;
use isometer::render::geometry::material_colour;
use isometer::render::skinned::{Skeleton, SkinSettings, SkinnedMesh, glb_coloured};

fn model_of(ui: &UiState, person: &MapPerson) -> Option<Vec<u8>> {
    let mut bodies = TokenBodies::with_library(ui.appearance.clone());
    let id = TokenId(0);
    bodies.sync(id, &LookInput::class(look_of(person)));
    let body = bodies.body(id).0;
    let (mesh, _) = LiveBodyProjector::new()
        .project_body(&body.document, &bodies.volumes)
        .ok()?;
    let skeleton = Skeleton::of(&body.document, &mesh).ok()?;
    let skinned = SkinnedMesh::build(&skeleton, &mesh, SkinSettings::default()).ok()?;
    let colours = bodies.colours(id);
    let colour_of = |index: u8| match colours.get(usize::from(index)) {
        Some(held) => held.map(linear),
        None => material_colour(index),
    };
    glb_coloured(&skeleton, &skinned, &[], &colour_of).ok()
}

fn linear(channel: u8) -> f32 {
    let value = f32::from(channel) / 255.;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

impl UiState {
    pub(super) fn save_model(&mut self, person: &MapPerson) {
        match model_of(self, person) {
            Some(bytes) => {
                let name = format!("{}.glb", isocosm_core::table_files::file_stem(&person.name));
                self.files.request = Some(FileRequest::Write { name, bytes });
            },
            None => self.files.message = "Their model could not be made.".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_becomes_a_binary_gltf_in_its_own_colours() {
        let ui = UiState::new(isocosm_core::MapDocument::new("Test", 4, 4));
        let person = MapPerson {
            tags: vec!["look:knight".into()],
            ..MapPerson::default()
        };
        let bytes = model_of(&ui, &person).expect("a model");
        assert_eq!(&bytes[..4], b"glTF");
        let length = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(length(8), bytes.len());
        let document: serde_json::Value = serde_json::from_slice(&bytes[20..20 + length(12)]).unwrap();
        let material = &document["materials"][0]["pbrMetallicRoughness"];
        assert_eq!(material["metallicFactor"], 0.0);
        assert_eq!(document["meshes"][0]["primitives"][0]["material"], 0);
        let dressed = ui.appearance.clone();
        let mut bodies = TokenBodies::with_library(dressed);
        bodies.sync(TokenId(0), &LookInput::class(look_of(&person)));
        let own = bodies.colours(TokenId(0));
        let accessor = document["meshes"][0]["primitives"][0]["attributes"]["COLOR_0"].as_u64().unwrap() as usize;
        let view = document["accessors"][accessor]["bufferView"].as_u64().unwrap() as usize;
        let at = 20 + length(12) + 8 + document["bufferViews"][view]["byteOffset"].as_u64().unwrap() as usize;
        let first: Vec<f32> = (0..3)
            .map(|k| f32::from_le_bytes(bytes[at + 4 * k..at + 4 * k + 4].try_into().unwrap()))
            .collect();
        let known = own.iter().any(|held| held.map(linear).to_vec() == first);
        assert!(known, "the first vertex wears one of the look's own colours");
    }
}
