use std::collections::BTreeMap;

use isometer_core::{BodyDocument, VolumeRef};
use isometer_mesh::{ContentError, Volume, VolumeMap, VolumeSource};

#[derive(Clone, Debug, Default)]
pub struct DeclaredExtentVolumes {
    volumes: VolumeMap,
    extents: BTreeMap<([u32; 3], String), VolumeRef>,
}

impl DeclaredExtentVolumes {
    pub fn from_documents<'a>(
        docs: impl IntoIterator<Item = &'a BodyDocument>,
        material: u8,
    ) -> Self {
        Self::build(docs, false, |half, _| {
            let volume = Volume::solid(half.map(|h| h as u32 * 2), material);
            Ok::<_, std::convert::Infallible>((volume.content_ref(), volume))
        })
        .unwrap_or_else(|never| match never {})
    }

    pub fn generated_from_documents<'a>(
        docs: impl IntoIterator<Item = &'a BodyDocument>,
    ) -> Result<Self, ContentError> {
        Self::build(docs, true, |half, shape| {
            let expressed = isometer_core::form::express(
                isometer_core::classify(half),
                shape,
                half,
                &[],
                0,
            );
            let volume = isometer_mesh::form::voxelize(&expressed, half);
            Ok((volume.content_ref(), volume))
        })
    }

    fn build<'a, E>(
        docs: impl IntoIterator<Item = &'a BodyDocument>,
        key_by_shape: bool,
        mut generate: impl FnMut([i32; 3], &str) -> Result<(VolumeRef, Volume), E>,
    ) -> Result<Self, E> {
        let mut extents = BTreeMap::new();
        let mut volumes = VolumeMap::new();
        for document in docs {
            for part in document.living() {
                let extent = part.half_extent.map(|half| (half.max(0) as u32) * 2);
                let shape_key = if key_by_shape {
                    part.shape.clone()
                } else {
                    String::new()
                };
                if let std::collections::btree_map::Entry::Vacant(slot) =
                    extents.entry((extent, shape_key))
                {
                    let (reference, volume) = if extent.contains(&0) {
                        let volume = Volume::empty(extent);
                        (volume.content_ref(), volume)
                    } else {
                        generate(part.half_extent, &part.shape)?
                    };
                    volumes.insert(reference, volume);
                    slot.insert(reference);
                }
            }
        }
        Ok(Self { volumes, extents })
    }

    pub fn len(&self) -> usize {
        self.volumes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.volumes.is_empty()
    }

    pub(crate) fn insert(&mut self, reference: VolumeRef, volume: Volume) {
        self.volumes.insert(reference, volume);
    }

    pub fn volumes(&self) -> &VolumeMap {
        &self.volumes
    }
}

impl VolumeSource for DeclaredExtentVolumes {
    fn volume(&self, reference: VolumeRef) -> Option<&Volume> {
        self.volumes.volume(reference)
    }

    fn resolve_part(&self, part: &isometer_core::Part) -> Option<(VolumeRef, &Volume)> {
        if let Some(volume) = self.volumes.volume(part.volume) {
            return Some((part.volume, volume));
        }
        let extent = part.half_extent.map(|half| (half.max(0) as u32) * 2);
        let reference = self
            .extents
            .get(&(extent, part.shape.clone()))
            .or_else(|| self.extents.get(&(extent, String::new())))
            .copied()?;
        self.volume(reference).map(|volume| (reference, volume))
    }
}

#[cfg(test)]
mod tests {
    use isometer_core::{Attachment, BodyDocument, VolumeRef, Yaw};
    use isometer_mesh::{LiveBodyProjector, flatten, mesh_body};

    use super::*;

    fn document(root: VolumeRef, half_extent: [i32; 3]) -> BodyDocument {
        BodyDocument::new(root, half_extent)
    }

    #[test]
    fn generated_native_parts_use_the_existing_grammar_without_rewriting_anatomy() {
        let plate = document(VolumeRef::from_tag(0), [4, 4, 1]);
        let original = plate.clone();
        let generated = DeclaredExtentVolumes::generated_from_documents([&plate]).unwrap();
        let (reference, volume) = generated.resolve_part(&plate.parts[0]).unwrap();
        let expected_form =
            isometer_core::form::express(isometer_core::Role::Plate, "", [4, 4, 1], &[], 0);
        let expected_vol = isometer_mesh::form::voxelize(&expected_form, [4, 4, 1]);
        assert_eq!((reference, volume), (expected_vol.content_ref(), &expected_vol));
        assert_eq!(volume.size, [8, 8, 2]);
        assert!(volume.solid_count() < 8 * 8 * 2);
        assert_eq!(plate, original);
        let mut projector = LiveBodyProjector::new();
        let (mesh, _) = projector.project_body(&plate, &generated).unwrap();
        assert_eq!(mesh.bounds(), Some(([-3, -3, -1], [3, 3, 1])));
    }

    #[test]
    fn unresolved_parts_keep_their_own_dimensions_in_both_mesh_paths() {
        let tag = VolumeRef::from_tag(0);
        let mut body = document(tag, [2, 2, 2]);
        body.attach(
            tag,
            [4, 1, 1],
            Attachment {
                parent: body.root,
                offset: [0, 6, 0],
                yaw: Yaw::Zero,
            },
            None,
        )
        .unwrap();
        let original = body.clone();
        let volumes = DeclaredExtentVolumes::from_documents([&body], 1);
        let mut projector = LiveBodyProjector::new();
        let (live, _) = projector.project_body(&body, &volumes).unwrap();
        let once = mesh_body(&body, &volumes).unwrap();
        assert_eq!(flatten(&body, &volumes).unwrap().volume.solid_count(), 96);
        for mesh in [&live, &once] {
            for placed in &mesh.placements {
                let quads = &mesh.mesh_for(placed.volume).unwrap().quads;
                let extent = [0, 1, 2].map(|axis| {
                    quads
                        .iter()
                        .flat_map(|q| q.corners())
                        .map(|p| p[axis])
                        .max()
                        .unwrap()
                });
                assert_eq!(
                    extent,
                    body.part(placed.part).unwrap().half_extent.map(|h| h * 2)
                );
            }
        }
        assert_eq!(
            body, original,
            "projection must not rewrite the saved anatomy"
        );
    }

    #[test]
    fn changed_extents_do_not_reuse_an_old_cached_box() {
        let first = document(VolumeRef::from_tag(0), [1, 1, 1]);
        let second = document(VolumeRef::from_tag(0), [2, 1, 1]);
        let mut projector = LiveBodyProjector::new();
        let (before, revision) = projector
            .project_body(&first, &DeclaredExtentVolumes::from_documents([&first], 1))
            .unwrap();
        let (after, changed) = projector
            .project_body(
                &second,
                &DeclaredExtentVolumes::from_documents([&second], 1),
            )
            .unwrap();
        assert_eq!(before.bounds(), Some(([-1, -1, -1], [1, 1, 1])));
        assert_eq!(after.bounds(), Some(([-2, -1, -1], [2, 1, 1])));
        assert_ne!(revision, changed);
        assert_eq!(projector.cached_mesh_count(), 2);
    }

    #[test]
    fn different_tags_with_identical_boxes_share_content() {
        let first = document(VolumeRef::from_tag(1), [1, 2, 3]);
        let second = document(VolumeRef::from_tag(2), [1, 2, 3]);
        let volumes = DeclaredExtentVolumes::from_documents([&first, &second], 1);
        assert_eq!(volumes.len(), 1);
        assert_eq!(
            volumes.resolve_part(&first.parts[0]),
            volumes.resolve_part(&second.parts[0])
        );
    }

    #[test]
    fn one_solid_per_extent_at_twice_its_declared_half_extent() {
        let mut body = document(VolumeRef::from_tag(1), [1, 2, 3]);
        body.attach(
            VolumeRef::from_tag(2),
            [2, 2, 2],
            Attachment {
                parent: body.root,
                offset: [5, 0, 0],
                yaw: Yaw::Zero,
            },
            None,
        )
        .unwrap();

        let volumes = DeclaredExtentVolumes::from_documents([&body], 245);

        assert_eq!(volumes.len(), 2);
        let (_, root) = volumes.resolve_part(&body.parts[0]).unwrap();
        assert_eq!(root.size, [2, 4, 6]);
        assert_eq!(root.get(0, 0, 0), 245);
        assert_eq!(
            volumes.resolve_part(&body.parts[1]).unwrap().1.size,
            [4, 4, 4]
        );
        assert!(volumes.volume(VolumeRef::from_tag(9)).is_none());
    }

    #[test]
    fn a_shared_tag_is_one_box_and_a_flat_part_keeps_its_children_drawable() {
        let first = document(VolumeRef::from_tag(1), [1, 1, 1]);
        let mut second = document(VolumeRef::from_tag(1), [1, 1, 1]);
        let flat = second
            .attach(
                VolumeRef::from_tag(7),
                [1, 0, 1],
                Attachment {
                    parent: second.root,
                    offset: [4, 0, 0],
                    yaw: Yaw::Zero,
                },
                None,
            )
            .unwrap();
        second
            .attach(
                VolumeRef::from_tag(1),
                [1, 1, 1],
                Attachment {
                    parent: flat,
                    offset: [0, 3, 0],
                    yaw: Yaw::Zero,
                },
                None,
            )
            .unwrap();

        for volumes in [
            DeclaredExtentVolumes::from_documents([&first, &second], 1),
            DeclaredExtentVolumes::generated_from_documents([&first, &second]).unwrap(),
        ] {
            assert_eq!(volumes.len(), 2);
            assert!(volumes.resolve_part(&second.parts[1]).unwrap().1.is_empty());
            let mut projector = LiveBodyProjector::new();
            let (mesh, _) = projector.project_body(&second, &volumes).unwrap();
            let once = mesh_body(&second, &volumes).unwrap();
            assert_eq!(mesh.placements, once.placements);
            for placed in &mesh.placements {
                assert_eq!(mesh.mesh_for(placed.volume), once.mesh_for(placed.volume));
            }
            assert!(
                mesh.mesh_for(mesh.placements[1].volume)
                    .unwrap()
                    .quads
                    .is_empty()
            );
            assert_eq!(mesh.placements[2].pivot_at, [4, 3, 0]);
            assert!(flatten(&second, &volumes).unwrap().volume.solid_count() > 0);
        }
    }

    #[test]
    fn one_tag_at_two_extents_resolves_two_boxes() {
        let first = document(VolumeRef::from_tag(4), [1, 1, 1]);
        let second = document(VolumeRef::from_tag(4), [3, 3, 3]);

        let volumes = DeclaredExtentVolumes::from_documents([&first, &second], 1);

        assert_eq!(volumes.len(), 2);
        assert_eq!(
            volumes.resolve_part(&first.parts[0]).unwrap().1.size,
            [2, 2, 2]
        );
        assert_eq!(
            volumes.resolve_part(&second.parts[0]).unwrap().1.size,
            [6, 6, 6]
        );
        assert!(DeclaredExtentVolumes::from_documents(std::iter::empty(), 1).is_empty());
    }
}
