use std::collections::BTreeSet;

use isometer_core::{BodyDocument, VolumeRef};

use crate::bake::sheet::{build_stamp, model_centre, project_voxel, sheet_frame};
use crate::bake::{Appearance, BakeParams, Palette, compose};
use crate::greedy::PartMesh;
use crate::volume::{Volume, VolumeMap};
use crate::voxel::{Rgb, Voxels};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingLayer(pub String);

#[derive(Clone, Debug)]
pub struct TokenBody {
    pub document: BodyDocument,
    pub volumes: VolumeMap,
    pub volume: VolumeRef,
}

impl TokenBody {
    pub fn from_voxels(voxels: &Voxels) -> Self {
        Self::from_volume(Volume::from_voxels(voxels))
    }

    pub fn from_articulated(document: BodyDocument, volumes: VolumeMap) -> Self {
        let volume = document
            .part(document.root)
            .map_or(VolumeRef::from_tag(0), |p| p.volume);
        Self {
            document,
            volumes,
            volume,
        }
    }

    pub fn from_layers(layers: &[&Voxels]) -> Self {
        Self::from_voxels(&compose(layers))
    }

    pub fn from_appearance<'a>(
        appearance: &Appearance,
        library: impl Fn(&str) -> Option<&'a Voxels>,
    ) -> Result<Self, MissingLayer> {
        let mut layers = Vec::with_capacity(appearance.layers.len());
        for name in &appearance.layers {
            match library(name) {
                Some(layer) => layers.push(layer),
                None => return Err(MissingLayer(name.clone())),
            }
        }
        Ok(Self::from_layers(&layers))
    }

    pub fn size(&self) -> [u32; 3] {
        use crate::VolumeSource;
        self.volumes
            .volume(self.volume)
            .map(|volume| volume.size)
            .unwrap_or([0; 3])
    }

    fn from_volume(volume: Volume) -> Self {
        let reference = volume.content_ref();
        let half_extent = volume.size.map(|d| d.div_ceil(2) as i32);
        let mut volumes = VolumeMap::new();
        volumes.insert(reference, volume);
        Self {
            document: BodyDocument::new(reference, half_extent),
            volumes,
            volume: reference,
        }
    }
}

pub fn material_colours(palette: &Palette) -> Vec<Rgb> {
    let mut colours = Vec::with_capacity(palette.0.len() + 1);
    colours.push([0, 0, 0]);
    colours.extend(palette.0.iter().copied());
    colours
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Silhouette {
    pub w: i32,
    pub h: i32,
    pub mask: Vec<bool>,
}

impl Silhouette {
    pub fn covered(&self) -> usize {
        self.mask.iter().filter(|c| **c).count()
    }

    pub fn disagreements(&self, other: &Silhouette) -> Option<usize> {
        (self.w == other.w && self.h == other.h).then(|| {
            self.mask
                .iter()
                .zip(&other.mask)
                .filter(|(a, b)| a != b)
                .count()
        })
    }
}

pub fn mesh_silhouette(
    mesh: &PartMesh,
    size: [u32; 3],
    facing: u8,
    params: &BakeParams,
) -> Option<Silhouette> {
    let mut voxels: BTreeSet<[i32; 3]> = BTreeSet::new();
    for quad in &mesh.quads {
        let [u, v] = quad.plane_axes();
        let axis = quad.axis as usize;
        for j in 0..quad.size[1] as i32 {
            for i in 0..quad.size[0] as i32 {
                let mut coord = quad.origin;
                coord[u] = quad.origin[u] + i;
                coord[v] = quad.origin[v] + j;
                coord[axis] = quad.origin[axis] - i32::from(quad.positive);
                voxels.insert(coord);
            }
        }
    }
    if voxels.is_empty() {
        return None;
    }

    let centre = model_centre(size[0] as i32, size[2] as i32);
    let mut points = Vec::with_capacity(voxels.len());
    let (mut minx, mut maxx, mut miny, mut maxy) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for coord in &voxels {
        let (sx, sy, _) = project_voxel((coord[0], coord[1], coord[2]), centre, facing, params);
        points.push((sx, sy));
        minx = minx.min(sx);
        maxx = maxx.max(sx);
        miny = miny.min(sy);
        maxy = maxy.max(sy);
    }
    let (w, h, ox, oy) = sheet_frame(minx, maxx, miny, maxy, params);

    let stamp = build_stamp(params.half_w, params.cube_h);
    let mut mask = vec![false; (w * h) as usize];
    for (sx, sy) in points {
        let px = (sx + ox).round() as i32;
        let py = (sy + oy).round() as i32;
        for &(dx, dy, _) in &stamp {
            let (x, y) = (px + dx, py + dy);
            if x >= 0 && x < w && y >= 0 && y < h {
                mask[(x + y * w) as usize] = true;
            }
        }
    }
    Some(Silhouette { w, h, mask })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::{bake_facing, demo, watchtower};
    use crate::live::LiveBodyProjector;

    const BOARD: BakeParams = BakeParams {
        half_w: 2,
        cube_h: 2,
        facings: 4,
        margin: 2,
    };

    #[test]
    fn a_token_body_is_one_part_addressing_its_own_content() {
        let (hero, _) = demo::hero();
        let token = TokenBody::from_voxels(&hero);

        assert_eq!(token.document.living().count(), 1);
        assert_eq!(token.document.root, isometer_core::PartId(0));
        assert_eq!(token.volumes.len(), 1);
        assert_eq!(token.size(), [10, 24, 8]);
        assert_eq!(
            token
                .document
                .part(token.document.root)
                .unwrap()
                .half_extent,
            [5, 12, 4],
            "the declared box covers the volume"
        );
        assert_eq!(
            token.volume,
            TokenBody::from_voxels(&hero).volume,
            "the same recipe is the same content address, whoever owns it"
        );
    }

    #[test]
    fn layers_compose_before_the_body_is_built() {
        let mut lower = Voxels::new(2, 1, 1);
        lower.set(0, 0, 0, 0);
        let mut upper = Voxels::new(2, 1, 1);
        upper.set(1, 0, 0, 3);

        let token = TokenBody::from_layers(&[&lower, &upper]);
        let volume = crate::VolumeSource::volume(&token.volumes, token.volume).unwrap();

        assert_eq!(volume.size, [2, 1, 1]);
        assert_eq!(volume.get(0, 0, 0), 1, "palette index 0 is material 1");
        assert_eq!(volume.get(1, 0, 0), 4);
    }

    #[test]
    fn an_appearance_resolves_its_layers_or_names_the_missing_one() {
        let (hero, palette) = demo::hero();
        let appearance = Appearance {
            layers: vec!["body".into()],
            palette,
            clips: Vec::new(),
        };

        let resolved =
            TokenBody::from_appearance(&appearance, |name| (name == "body").then_some(&hero))
                .expect("the library has the layer");
        assert_eq!(resolved.size(), [10, 24, 8]);

        let missing = TokenBody::from_appearance(&appearance, |_| None);
        assert_eq!(missing.unwrap_err(), MissingLayer("body".into()));
    }

    #[test]
    fn palette_entries_land_at_their_material_ids() {
        let (_, palette) = demo::hero();
        let colours = material_colours(&palette);

        assert_eq!(colours.len(), palette.0.len() + 1);
        assert_eq!(colours[0], [0, 0, 0], "material 0 is empty");
        for (index, colour) in palette.0.iter().enumerate() {
            assert_eq!(&colours[index + 1], colour, "palette index {index} moved");
        }
    }

    #[test]
    fn a_token_body_projects_to_a_mesh_with_quads() {
        let (hero, _) = demo::hero();
        let token = TokenBody::from_voxels(&hero);

        let mut projector = LiveBodyProjector::new();
        let (mesh, _revision) = projector
            .project_body(&token.document, &token.volumes)
            .expect("a token body projects");

        assert_eq!(mesh.placement_count(), 1, "a token is one part");
        assert_eq!(mesh.mesh_count(), 1);
        assert!(mesh.drawn_quads() > 0, "and it has geometry to draw");
        assert_eq!(
            mesh.mesh_for(token.volume).map(PartMesh::len),
            Some(mesh.drawn_quads())
        );
    }

    #[test]
    fn a_baked_sprite_and_a_live_body_agree_on_silhouette() {
        let subjects = [
            ("hero", demo::hero().0),
            ("tile", demo::tile().0),
            ("tower_beast", watchtower::tower_beast().0),
        ];
        for (name, voxels) in subjects {
            let (_, palette) = demo::hero();
            let token = TokenBody::from_voxels(&voxels);
            let mut projector = LiveBodyProjector::new();
            let (mesh, _) = projector
                .project_body(&token.document, &token.volumes)
                .expect("a token body projects");
            let part = mesh.mesh_for(token.volume).expect("the root is meshed");

            for facing in 0..4 {
                let sheet = bake_facing(&voxels, &palette, facing, &BOARD);
                let baked = Silhouette {
                    w: sheet.w,
                    h: sheet.h,
                    mask: sheet.alpha_mask(),
                };
                let live = mesh_silhouette(part, token.size(), facing, &BOARD)
                    .expect("a drawn body has a silhouette");

                assert_eq!(
                    (live.w, live.h),
                    (baked.w, baked.h),
                    "{name} facing {facing}: the two projections must frame alike"
                );
                assert!(baked.covered() > 0, "{name} facing {facing}: nothing baked");
                assert_eq!(
                    live.disagreements(&baked),
                    Some(0),
                    "{name} facing {facing}: live coverage {} vs baked {}",
                    live.covered(),
                    baked.covered()
                );
            }
        }
    }

    #[test]
    fn an_empty_mesh_has_no_silhouette() {
        assert!(mesh_silhouette(&PartMesh::default(), [1, 1, 1], 0, &BOARD).is_none());
    }
}
