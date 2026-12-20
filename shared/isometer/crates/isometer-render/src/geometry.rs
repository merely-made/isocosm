use bytemuck::{Pod, Zeroable};
use isometer_mesh::{BodyMesh, place_point};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
}

impl Vertex {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x3,
            },
            wgpu::VertexAttribute {
                offset: size_of::<[f32; 3]>() as wgpu::BufferAddress,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x3,
            },
        ],
    };
}

pub const NEUTRAL_MATERIAL: u8 = 245;

pub fn material_colour(material: u8) -> [f32; 3] {
    let tone = match material {
        240 => Some(0.85),
        241 => Some(0.65),
        242 => Some(0.95),
        243 => Some(0.12),
        244 => Some(0.35),
        NEUTRAL_MATERIAL => Some(1.0),
        _ => None,
    };
    if let Some(tone) = tone {
        return [tone; 3];
    }
    let h = material.wrapping_mul(97).wrapping_add(31);
    let r = 0.35 + ((h & 0b111) as f32 / 7.0) * 0.55;
    let g = 0.35 + (((h >> 3) & 0b111) as f32 / 7.0) * 0.55;
    let b = 0.35 + (((h >> 5) & 0b111) as f32 / 7.0) * 0.55;
    [r, g, b]
}

pub fn trophic_colour(guise: u8) -> [f32; 3] {
    match guise {
        0 => [0.42, 0.68, 0.34],
        1 => [0.78, 0.47, 0.28],
        _ => [0.60, 0.52, 0.70],
    }
}

pub fn deadened(colour: [f32; 3]) -> [f32; 3] {
    let grey = (colour[0] + colour[1] + colour[2]) / 3.0 * 0.55;
    [
        colour[0] * 0.25 + grey,
        colour[1] * 0.25 + grey,
        colour[2] * 0.25 + grey,
    ]
}

pub fn warning_colour(base: [f32; 3]) -> [f32; 3] {
    [
        (base[0] * 0.4 + 0.85).min(1.0),
        (base[1] * 0.35 + 0.35).min(1.0),
        base[2] * 0.25,
    ]
}

pub fn face_shade(axis: u8, positive: bool) -> f32 {
    match (axis, positive) {
        (1, true) => 1.0,
        (1, false) => 0.45,
        (0, true) => 0.78,
        (0, false) => 0.66,
        (_, true) => 0.86,
        (_, false) => 0.58,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SceneItem<'a> {
    pub mesh: &'a BodyMesh,
    pub origin: [i32; 3],
    pub tint: f32,
    pub warns: bool,
    pub recolour: Option<[f32; 3]>,
    pub scale: f32,
}

impl<'a> SceneItem<'a> {
    pub fn new(mesh: &'a BodyMesh, origin: [i32; 3]) -> Self {
        Self {
            mesh,
            origin,
            tint: 1.0,
            warns: false,
            recolour: None,
            scale: 1.0,
        }
    }

    pub fn tinted(mesh: &'a BodyMesh, origin: [i32; 3], tint: f32) -> Self {
        Self {
            tint,
            ..Self::new(mesh, origin)
        }
    }

    pub fn creature(
        mesh: &'a BodyMesh,
        origin: [i32; 3],
        tint: f32,
        warns: bool,
        colour: [f32; 3],
        scale: f32,
    ) -> Self {
        Self {
            mesh,
            origin,
            tint,
            warns,
            recolour: Some(colour),
            scale,
        }
    }
}

pub fn build_scene_vertices(items: &[SceneItem]) -> Vec<Vertex> {
    let mut out = Vec::new();
    for item in items {
        append_body(&mut out, item);
    }
    out
}

pub fn build_vertices(mesh: &BodyMesh) -> Vec<Vertex> {
    let mut out = Vec::new();
    append_body(&mut out, &SceneItem::new(mesh, [0, 0, 0]));
    out
}

fn append_body(out: &mut Vec<Vertex>, item: &SceneItem) {
    let SceneItem {
        mesh,
        origin,
        tint,
        warns,
        recolour,
        scale,
    } = *item;
    for placement in &mesh.placements {
        let Some(part_mesh) = mesh.mesh_for(placement.volume) else {
            continue;
        };
        for quad in &part_mesh.quads {
            let shade = face_shade(quad.axis, quad.positive);
            let material = material_colour(quad.material);
            let base = match recolour {
                Some(colour) if (240..=245).contains(&quad.material) => {
                    [0, 1, 2].map(|axis| colour[axis] * material[axis])
                },
                Some(colour) => colour,
                None => material,
            };
            let base = if warns { warning_colour(base) } else { base };
            let colour = [base[0] * shade, base[1] * shade, base[2] * shade];

            let colour = [colour[0] * tint, colour[1] * tint, colour[2] * tint];

            let corners = quad.corners().map(|corner| {
                let placed =
                    place_point(corner, placement.yaw, placement.pivot, placement.pivot_at);
                [
                    placed[0] as f32 * scale + origin[0] as f32,
                    placed[1] as f32 * scale + origin[1] as f32,
                    placed[2] as f32 * scale + origin[2] as f32,
                ]
            });

            for index in [0usize, 1, 2, 0, 2, 3] {
                out.push(Vertex {
                    position: corners[index],
                    color: colour,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use isometer_core::{BodyDocument, VolumeRef};
    use isometer_mesh::{Volume, VolumeMap, mesh_body};

    fn source() -> VolumeMap {
        let mut map = VolumeMap::new();
        map.insert(VolumeRef::from_tag(1), Volume::solid([2, 2, 2], 1));
        map
    }

    #[test]
    fn a_cube_becomes_six_quads_of_triangles() {
        let body = BodyDocument::new(VolumeRef::from_tag(1), [1, 1, 1]);
        let mesh = mesh_body(&body, &source()).unwrap();
        let vertices = build_vertices(&mesh);
        assert_eq!(vertices.len(), 6 * 6, "six faces, two triangles each");
    }

    #[test]
    fn an_unresolvable_body_yields_no_vertices() {
        let mesh = BodyMesh::default();
        assert!(build_vertices(&mesh).is_empty());
    }

    #[test]
    fn faces_are_shaded_by_direction() {
        assert!(
            face_shade(1, true) > face_shade(1, false),
            "top beats bottom"
        );
        assert!(face_shade(1, true) > face_shade(0, true), "top beats sides");
    }

    #[test]
    fn materials_get_distinct_colours() {
        assert_ne!(material_colour(1), material_colour(2));
        assert_eq!(material_colour(7), material_colour(7));
    }

    #[test]
    fn vertex_is_tightly_packed() {
        assert_eq!(size_of::<Vertex>(), 24);
    }
}
