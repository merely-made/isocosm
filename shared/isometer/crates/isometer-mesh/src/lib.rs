pub mod bake;
pub mod content;
pub mod figure;
pub mod flatten;
pub mod form;
pub mod greedy;
pub mod live;
pub mod profile;
pub mod token;
pub mod volume;
pub mod vox;
pub mod voxel;

use std::collections::BTreeMap;

use isometer_core::{BodyDocument, PartId, VolumeRef, Yaw};

pub use content::{
    ContentEntry, ContentError, ContentPack, MATERIAL_BODY, MATERIAL_EDGE, MATERIAL_JOINT,
    MATERIAL_LIMB, MATERIAL_PLATE, MATERIAL_SENSOR, MAX_PACK_VOLUMES, MAX_VOLUME_VOXELS, Palette,
    Shape, VOXEL_GRAMMAR_V1,
};
pub use flatten::{Flattened, flatten, flatten_attributed};
pub use greedy::{PartMesh, Quad, mesh_volume, mesh_volume_naive};
pub use live::{BodyDependencyRevision, DEFAULT_MESH_CACHE_CAPACITY, LiveBodyProjector};
pub use profile::{BodyProfile, PROFILE_SCHEMA, PROFILE_VERSION, ProfileError};
pub use token::{MissingLayer, Silhouette, TokenBody, material_colours, mesh_silhouette};
pub use volume::{Volume, VolumeError, VolumeMap, VolumeSource};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub part: PartId,
    pub volume: VolumeRef,
    pub pivot_at: [i32; 3],
    pub pivot: [i32; 3],
    pub yaw: Yaw,
    pub origin: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshError {
    MissingVolume { part: PartId, volume: VolumeRef },
    VolumeContentChanged { volume: VolumeRef },
    Unplaceable { part: PartId },
    EmptyBody,
    TooManyParts { parts: usize },
    Encode,
}

#[derive(Clone, Debug, Default)]
pub struct BodyMesh {
    meshes: BTreeMap<[u8; 32], PartMesh>,
    pub placements: Vec<Placement>,
}

impl BodyMesh {
    pub fn single(reference: VolumeRef, volume: &Volume) -> Self {
        let mut meshes = BTreeMap::new();
        meshes.insert(reference.0, mesh_volume(volume));
        Self {
            meshes,
            placements: vec![Placement {
                part: PartId(0),
                volume: reference,
                pivot_at: [0, 0, 0],
                pivot: [0, 0, 0],
                yaw: Yaw::Zero,
                origin: None,
            }],
        }
    }

    pub fn mesh_for(&self, reference: VolumeRef) -> Option<&PartMesh> {
        self.meshes.get(&reference.0)
    }

    pub fn mesh_count(&self) -> usize {
        self.meshes.len()
    }

    pub fn placement_count(&self) -> usize {
        self.placements.len()
    }

    pub fn drawn_quads(&self) -> usize {
        self.placements
            .iter()
            .filter_map(|p| self.mesh_for(p.volume))
            .map(|m| m.len())
            .sum()
    }

    pub fn bounds(&self) -> Option<([i32; 3], [i32; 3])> {
        let mut min = [i32::MAX; 3];
        let mut max = [i32::MIN; 3];
        let mut seen = false;

        for placement in &self.placements {
            let Some(mesh) = self.mesh_for(placement.volume) else {
                continue;
            };
            for quad in &mesh.quads {
                for corner in quad.corners() {
                    let placed =
                        place_point(corner, placement.yaw, placement.pivot, placement.pivot_at);
                    for axis in 0..3 {
                        min[axis] = min[axis].min(placed[axis]);
                        max[axis] = max[axis].max(placed[axis]);
                    }
                    seen = true;
                }
            }
        }

        seen.then_some((min, max))
    }
}

pub fn place_point(point: [i32; 3], yaw: Yaw, pivot: [i32; 3], pivot_at: [i32; 3]) -> [i32; 3] {
    let relative = [
        point[0] - pivot[0],
        point[1] - pivot[1],
        point[2] - pivot[2],
    ];
    let swung = rotate(relative, yaw);
    [
        swung[0] + pivot_at[0],
        swung[1] + pivot_at[1],
        swung[2] + pivot_at[2],
    ]
}

fn rotate(v: [i32; 3], yaw: Yaw) -> [i32; 3] {
    let [x, y, z] = v;
    match yaw {
        Yaw::Zero => [x, y, z],
        Yaw::Quarter => [z, y, -x],
        Yaw::Half => [-x, y, -z],
        Yaw::ThreeQuarter => [-z, y, x],
    }
}

pub fn mesh_body(body: &BodyDocument, source: &impl VolumeSource) -> Result<BodyMesh, MeshError> {
    let mut result = BodyMesh::default();

    for part in body.living() {
        let Some(pivot_at) = body.world_pivot(part.id) else {
            return Err(MeshError::Unplaceable { part: part.id });
        };
        let Some(yaw) = body.world_yaw(part.id) else {
            return Err(MeshError::Unplaceable { part: part.id });
        };
        let Some((reference, volume)) = source.resolve_part(part) else {
            return Err(MeshError::MissingVolume {
                part: part.id,
                volume: part.volume,
            });
        };

        result
            .meshes
            .entry(reference.0)
            .or_insert_with(|| mesh_volume(volume));

        result.placements.push(Placement {
            part: part.id,
            volume: reference,
            pivot_at,
            pivot: part.pivot,
            yaw,
            origin: part.origin,
        });
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use isometer_core::Attachment;

    fn source() -> VolumeMap {
        let mut map = VolumeMap::new();
        map.insert(VolumeRef::from_tag(1), Volume::solid([3, 3, 3], 1));
        map.insert(VolumeRef::from_tag(2), Volume::solid([2, 1, 1], 2));
        map
    }

    fn seed_body() -> BodyDocument {
        BodyDocument::new(VolumeRef::from_tag(1), [1, 1, 1])
    }

    #[test]
    fn a_lone_body_meshes_to_one_placement() {
        let mesh = mesh_body(&seed_body(), &source()).unwrap();
        assert_eq!(mesh.placement_count(), 1);
        assert_eq!(mesh.mesh_count(), 1);
        assert_eq!(mesh.drawn_quads(), 6);
    }

    #[test]
    fn attaching_a_part_adds_geometry_and_grows_the_bounds() {
        let mut body = seed_body();
        let before = mesh_body(&body, &source()).unwrap();
        let (_, max_before) = before.bounds().unwrap();

        body.attach(
            VolumeRef::from_tag(2),
            [1, 1, 1],
            Attachment {
                parent: body.root,
                offset: [8, 0, 0],
                yaw: Yaw::Zero,
            },
            None,
        )
        .unwrap();

        let after = mesh_body(&body, &source()).unwrap();
        let (_, max_after) = after.bounds().unwrap();

        assert_eq!(after.placement_count(), 2);
        assert!(after.drawn_quads() > before.drawn_quads());
        assert!(
            max_after[0] > max_before[0],
            "the new part must extend the drawn body"
        );
    }

    #[test]
    fn repeated_volumes_are_meshed_once() {
        let mut body = seed_body();
        for i in 0..4 {
            body.attach(
                VolumeRef::from_tag(2),
                [1, 1, 1],
                Attachment {
                    parent: body.root,
                    offset: [5 + i * 3, 0, 0],
                    yaw: Yaw::Zero,
                },
                None,
            )
            .unwrap();
        }
        let mesh = mesh_body(&body, &source()).unwrap();
        assert_eq!(mesh.placement_count(), 5);
        assert_eq!(
            mesh.mesh_count(),
            2,
            "two distinct volumes, five placements"
        );
    }

    #[test]
    fn severed_parts_leave_history_but_not_geometry() {
        let source = source();
        let mut body = seed_body();
        let arm = body
            .attach(
                VolumeRef::from_tag(2),
                [1, 1, 1],
                Attachment {
                    parent: body.root,
                    offset: [3, 0, 0],
                    yaw: Yaw::Zero,
                },
                None,
            )
            .unwrap();
        body.sever(arm);

        let mesh = mesh_body(&body, &source).unwrap();
        assert_eq!(mesh.placement_count(), 1);
        assert_eq!(mesh.placements[0].part, body.root);
        assert!(body.part(arm).is_some(), "the record retains the lost part");
    }

    #[test]
    fn a_parts_mesh_does_not_depend_on_where_it_is_attached() {
        let build = |offset: [i32; 3], yaw: Yaw| {
            let mut body = seed_body();
            body.attach(
                VolumeRef::from_tag(2),
                [1, 1, 1],
                Attachment {
                    parent: body.root,
                    offset,
                    yaw,
                },
                None,
            )
            .unwrap();
            mesh_body(&body, &source()).unwrap()
        };

        let near = build([4, 0, 0], Yaw::Zero);
        let far = build([40, 0, 12], Yaw::Half);

        assert_eq!(
            near.mesh_for(VolumeRef::from_tag(2)),
            far.mesh_for(VolumeRef::from_tag(2)),
            "geometry is cacheable by volume, independent of placement"
        );
    }

    #[test]
    fn rotation_moves_placed_geometry() {
        let mut body = seed_body();
        body.attach(
            VolumeRef::from_tag(2),
            [1, 1, 1],
            Attachment {
                parent: body.root,
                offset: [6, 0, 0],
                yaw: Yaw::Quarter,
            },
            None,
        )
        .unwrap();
        let mesh = mesh_body(&body, &source()).unwrap();
        let placement = &mesh.placements[1];
        assert_eq!(placement.yaw, Yaw::Quarter);

        let local = [2, 0, 0];
        let turned = place_point(local, placement.yaw, placement.pivot, placement.pivot_at);
        let straight = place_point(local, Yaw::Zero, placement.pivot, placement.pivot_at);

        assert_eq!(turned[1], straight[1], "yaw does not change height");
        assert_ne!(turned, straight, "but it does move the point");
    }

    #[test]
    fn a_missing_volume_is_reported_not_skipped() {
        let mut body = seed_body();
        body.attach(
            VolumeRef::from_tag(99),
            [1, 1, 1],
            Attachment {
                parent: body.root,
                offset: [4, 0, 0],
                yaw: Yaw::Zero,
            },
            None,
        )
        .unwrap();
        let err = mesh_body(&body, &source()).unwrap_err();
        assert_eq!(
            err,
            MeshError::MissingVolume {
                part: PartId(1),
                volume: VolumeRef::from_tag(99)
            }
        );
    }

    #[test]
    fn meshing_a_body_is_deterministic() {
        let mut body = seed_body();
        body.attach(
            VolumeRef::from_tag(2),
            [1, 1, 1],
            Attachment {
                parent: body.root,
                offset: [7, 1, -2],
                yaw: Yaw::ThreeQuarter,
            },
            None,
        )
        .unwrap();
        let a = mesh_body(&body, &source()).unwrap();
        let b = mesh_body(&body, &source()).unwrap();
        assert_eq!(a.placements, b.placements);
        assert_eq!(
            a.mesh_for(VolumeRef::from_tag(2)),
            b.mesh_for(VolumeRef::from_tag(2))
        );
    }
}
