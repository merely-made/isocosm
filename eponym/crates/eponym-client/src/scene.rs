use glam::{Mat4, Vec3};
use eponym_play::walking::WALKER_HEIGHT;
use isometer::core::VolumeRef;
use isometer::core::ground::{BRICK, Ground};
use isometer::lens::{CritterPose, TraceCamera, critter::Capsule};
use isometer::mesh::{BodyMesh, Volume};
use isometer::render::geometry::{SceneItem, Vertex, build_scene_vertices};
use netrender::Scene;

pub const MESH_REACH: i32 = 20;
const BODY_COLOUR: [f32; 3] = [0.92, 0.62, 0.28];

fn volume_of(ground: &Ground, key: [i16; 3]) -> Option<(Volume, [i32; 3])> {
    let (brick, origin) = ground.brick_materials(key)?;
    let side = BRICK as u32;
    let mut voxels = Vec::with_capacity((side * side * side) as usize);
    for z in 0..side as i32 {
        for y in 0..side as i32 {
            for x in 0..side as i32 {
                voxels.push(brick.get([x, y, z]));
            }
        }
    }
    Volume::new([side, side, side], voxels)
        .ok()
        .map(|volume| (volume, origin))
}

pub fn room_vertices(room: &crate::Room) -> Vec<Vertex> {
    let placed: Vec<(BodyMesh, [i32; 3])> = room
        .nearby_bricks(MESH_REACH)
        .into_iter()
        .filter_map(|key| {
            let (volume, origin) = volume_of(&room.ground, key)?;
            (!volume.is_empty())
                .then(|| (BodyMesh::single(VolumeRef::from_tag(1), &volume), origin))
        })
        .collect();

    let items: Vec<SceneItem> = placed
        .iter()
        .map(|(mesh, origin)| SceneItem::new(mesh, *origin))
        .collect();
    build_scene_vertices(&items)
}

pub fn body_vertices(at: [i32; 3]) -> Vec<Vertex> {
    let volume = Volume::solid([1, WALKER_HEIGHT as u32, 1], 1);
    let mesh = BodyMesh::single(VolumeRef::from_tag(2), &volume);
    build_scene_vertices(&[SceneItem::creature(&mesh, at, 1.0, false, BODY_COLOUR, 1.0)])
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub projection: Mat4,
    pub view: Mat4,
    pub eye: Vec3,
    pub target: Vec3,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    pub fn tenant(&self) -> tenant::Camera {
        tenant::Camera {
            view: self.view.to_cols_array_2d(),
            projection: self.projection.to_cols_array_2d(),
            near: self.near,
            far: self.far,
        }
    }

    pub fn trace(self, aspect: f32) -> TraceCamera {
        TraceCamera::perspective(
            self.eye.to_array(),
            self.target.to_array(),
            Vec3::Y.to_array(),
            std::f32::consts::FRAC_PI_3,
            aspect,
            200.0,
        )
        .expect("Eponym room camera is valid")
    }
}

pub fn camera(room: &crate::Room, at: [i32; 3], heading: [i32; 2], aspect: f32) -> Camera {
    let head = Vec3::new(at[0] as f32 + 0.5, at[1] as f32 + 1.4, at[2] as f32 + 0.5);
    let aim = Vec3::new(heading[0] as f32, 0.0, heading[1] as f32);
    let forward = if aim.length_squared() > 0.0 {
        aim.normalize()
    } else {
        Vec3::X
    };

    let (low, high) = room.interior();
    let middle = Vec3::new(
        room.centre[0] as f32 + 0.5,
        head.y,
        room.centre[2] as f32 + 0.5,
    );
    let offset = middle - head;
    let (back, reach) = if offset.length_squared() > 0.25 {
        (offset.normalize(), (offset.length() + 2.2).min(4.4))
    } else {
        (-forward, 2.4)
    };

    let eye = Vec3::new(
        (head.x + back.x * reach).clamp(low[0] as f32 + 0.7, high[0] as f32 + 0.3),
        (head.y + 1.2).clamp(low[1] as f32 + 0.7, high[1] as f32 + 0.3),
        (head.z + back.z * reach).clamp(low[2] as f32 + 0.7, high[2] as f32 + 0.3),
    );

    Camera {
        projection: Mat4::perspective_rh(std::f32::consts::FRAC_PI_3, aspect, 0.05, 200.0),
        view: Mat4::look_at_rh(eye, head, Vec3::Y),
        eye,
        target: head,
        near: 0.05,
        far: 200.0,
    }
}

#[cfg(feature = "d1-proof")]
pub const PILLAR_COLOUR: [f32; 3] = [0.10, 0.85, 0.95];

#[cfg(feature = "d1-proof")]
#[derive(Clone, Copy, Debug)]
pub struct Pillar {
    pub role: &'static str,
    pub min: [i32; 3],
    pub extent: [i32; 3],
}

#[cfg(feature = "d1-proof")]
pub fn d1_pillars(room: &crate::Room) -> [Pillar; 3] {
    let [cx, cy, cz] = room.centre;
    let column = |dz, buried, height| {
        let (x, z) = (cx + 2, cz + dz);
        let floor = (cy - room.radius..=cy)
            .find(|&y| room.ground.stands([x, y, z], 3))
            .expect("D1 needs three clear cells above this column");
        let base = floor - buried;
        for y in base..base + height {
            assert_eq!(room.ground.solid([x, y, z]), y < floor);
            assert_eq!(room.ground.solid([x - 1, y, z]), y < floor);
        }
        [x, base, z]
    };
    [
        Pillar {
            role: "standing before the wall",
            min: column(-2, 0, 3),
            extent: [1, 3, 1],
        },
        Pillar {
            role: "base buried a voxel under the floor",
            min: column(1, 1, 3),
            extent: [1, 3, 1],
        },
        Pillar {
            role: "entirely under the floor",
            min: column(2, 3, 2),
            extent: [1, 2, 1],
        },
    ]
}

#[cfg(feature = "d1-proof")]
pub fn pillar_vertices(pillars: &[Pillar]) -> Vec<Vertex> {
    let items: Vec<(BodyMesh, [i32; 3])> = pillars
        .iter()
        .map(|pillar| {
            let extent = [
                pillar.extent[0] as u32,
                pillar.extent[1] as u32,
                pillar.extent[2] as u32,
            ];
            let volume = Volume::solid(extent, 1);
            (
                BodyMesh::single(VolumeRef::from_tag(3), &volume),
                pillar.min,
            )
        })
        .collect();
    let items: Vec<SceneItem> = items
        .iter()
        .map(|(mesh, min)| SceneItem::creature(mesh, *min, 1.0, false, PILLAR_COLOUR, 1.0))
        .collect();
    build_scene_vertices(&items)
}

pub fn body_pose(at: [i32; 3]) -> CritterPose {
    let centre = [at[0] as f32 + 0.5, at[1] as f32, at[2] as f32 + 0.5];
    CritterPose::from_capsules(
        vec![Capsule {
            a: [centre[0], centre[1] + 0.35, centre[2]],
            ra: 0.34,
            b: [centre[0], centre[1] + 1.65, centre[2]],
            rb: 0.30,
        }],
        [
            [centre[0] - 0.13, centre[1] + 1.52, centre[2] - 0.27, 0.07],
            [centre[0] + 0.13, centre[1] + 1.52, centre[2] - 0.27, 0.07],
        ],
        BODY_COLOUR,
    )
}

pub const TORCH_REACH: f32 = 13.0;
pub const TORCH_FLOOR: f32 = 0.14;
pub const TORCH_INTENSITY: f32 = 1.0;

pub fn torch(eye: Vec3, ambient: f32) -> tenant::LightBlock {
    let ambient = if ambient.is_finite() {
        ambient.clamp(0.0, 1.0)
    } else {
        0.0
    };
    tenant::LightBlock {
        sun: None,
        ambient: tenant::Ambient {
            color: [1.0; 3],
            intensity: TORCH_FLOOR + (1.0 - TORCH_FLOOR) * ambient,
        },
        points: vec![tenant::PointLight {
            position: eye.to_array(),
            color: [1.0; 3],
            intensity: TORCH_INTENSITY,
            radius: TORCH_REACH,
            casts_shadows: false,
        }],
    }
}

pub fn chrome(size: [u32; 2], tick: usize, ticks: usize) -> Scene {
    let (width, height) = (size[0] as f32, size[1] as f32);
    let mut scene = Scene::new(size[0], size[1]);

    scene.push_rect(0.0, 0.0, width, 40.0, [0.03, 0.04, 0.06, 0.86]);
    let done = (tick as f32 / ticks.max(1) as f32).clamp(0.0, 1.0);
    scene.push_rect(
        16.0,
        14.0,
        16.0 + (width - 32.0) * done,
        26.0,
        [0.94, 0.66, 0.32, 0.95],
    );
    scene.push_rect(16.0, 14.0, width - 16.0, 15.0, [0.55, 0.60, 0.68, 0.60]);

    let edge = [0.94, 0.66, 0.32, 1.0];
    scene.push_rect(0.0, 0.0, width, 2.0, edge);
    scene.push_rect(0.0, height - 2.0, width, height, edge);
    scene.push_rect(0.0, 0.0, 2.0, height, edge);
    scene.push_rect(width - 2.0, 0.0, width, height, edge);
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Probe;
    use crate::room::SEED;

    #[test]
    fn the_room_and_the_body_both_produce_geometry() {
        let probe = Probe::new(SEED).unwrap();
        let room = room_vertices(probe.room());
        assert!(
            room.len() > 600,
            "a chamber is more than a few faces: {}",
            room.len()
        );
        assert_eq!(room.len() % 3, 0, "triangles come in threes");

        let body = body_vertices(probe.at());
        assert_eq!(body.len(), 6 * 6, "six faces, two triangles each");
    }

    #[test]
    fn the_camera_stays_inside_the_room_all_the_way_through_the_trace() {
        let mut probe = Probe::new(SEED).unwrap();
        let (low, high) = probe.room().interior();
        loop {
            let camera = camera(probe.room(), probe.at(), probe.heading(), 16.0 / 9.0);
            for axis in 0..3 {
                assert!(
                    camera.eye[axis] >= low[axis] as f32
                        && camera.eye[axis] <= high[axis] as f32 + 1.0,
                    "the camera left the room on axis {axis}: {:?}",
                    camera.eye
                );
            }
            let from_view = camera.view.inverse().w_axis.truncate();
            assert!((from_view - camera.eye).length() < 1e-3);
            if !probe.advance() {
                break;
            }
        }
    }

    #[test]
    fn the_torch_rides_the_eye_over_its_floor() {
        let eye = Vec3::new(1.0, 2.0, 3.0);
        let block = torch(eye, 0.0);
        assert!(block.is_valid());
        assert_eq!(block.points[0].position, [1.0, 2.0, 3.0]);
        assert_eq!(block.ambient.intensity, TORCH_FLOOR);
        assert_eq!(torch(eye, f32::NAN).ambient.intensity, TORCH_FLOOR);
        assert_eq!(torch(eye, 1.0).ambient.intensity, 1.0);
    }
}
