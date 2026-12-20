use isometer::lens::SlabWall;

pub const SLAB_DEPTH: f32 = 16.0;

const UP: [f32; 3] = [0.0, 1.0, 0.0];

pub const OBLIQUE_DEGREES: f32 = 20.0;

pub const TERRARIUM_DEGREES: f32 = 12.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraMode {
    #[default]
    Dimetric,
    DimetricSouth,
    DimetricWest,
    DimetricNorth,
    Isometric,
    IsometricSouth,
    IsometricWest,
    IsometricNorth,
    Side,
    Across,
    Oblique,
    TerrariumEast,
    TerrariumSouth,
    TerrariumWest,
    TerrariumNorth,
}

impl CameraMode {
    pub const ALL: [CameraMode; 15] = [
        Self::Dimetric,
        Self::DimetricSouth,
        Self::DimetricWest,
        Self::DimetricNorth,
        Self::Isometric,
        Self::IsometricSouth,
        Self::IsometricWest,
        Self::IsometricNorth,
        Self::Side,
        Self::Across,
        Self::Oblique,
        Self::TerrariumEast,
        Self::TerrariumSouth,
        Self::TerrariumWest,
        Self::TerrariumNorth,
    ];

    pub const fn is_surface(self) -> bool {
        matches!(
            self,
            Self::Dimetric
                | Self::DimetricSouth
                | Self::DimetricWest
                | Self::DimetricNorth
                | Self::Isometric
                | Self::IsometricSouth
                | Self::IsometricWest
                | Self::IsometricNorth
        )
    }

    pub fn depth(self, half_height: f32, aspect: f32) -> f32 {
        if self.is_surface() {
            (half_height * aspect.max(1.0) * 4.0).max(64.0)
        } else {
            SLAB_DEPTH
        }
    }

    pub const fn is_terrarium(self) -> bool {
        matches!(
            self,
            Self::TerrariumEast | Self::TerrariumSouth | Self::TerrariumWest | Self::TerrariumNorth
        )
    }

    pub const fn quarter_turn(self, backwards: bool) -> Self {
        use CameraMode::*;
        match (self, backwards) {
            (Dimetric, false) => DimetricSouth,
            (DimetricSouth, false) => DimetricWest,
            (DimetricWest, false) => DimetricNorth,
            (DimetricNorth, false) => Dimetric,
            (Dimetric, true) => DimetricNorth,
            (DimetricNorth, true) => DimetricWest,
            (DimetricWest, true) => DimetricSouth,
            (DimetricSouth, true) => Dimetric,
            (Isometric, false) => IsometricSouth,
            (IsometricSouth, false) => IsometricWest,
            (IsometricWest, false) => IsometricNorth,
            (IsometricNorth, false) => Isometric,
            (Isometric, true) => IsometricNorth,
            (IsometricNorth, true) => IsometricWest,
            (IsometricWest, true) => IsometricSouth,
            (IsometricSouth, true) => Isometric,
            (TerrariumEast, false) => TerrariumSouth,
            (TerrariumSouth, false) => TerrariumWest,
            (TerrariumWest, false) => TerrariumNorth,
            (TerrariumNorth, false) => TerrariumEast,
            (TerrariumEast, true) => TerrariumNorth,
            (TerrariumNorth, true) => TerrariumWest,
            (TerrariumWest, true) => TerrariumSouth,
            (TerrariumSouth, true) => TerrariumEast,
            (mode, _) => mode,
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.name() == name.trim().to_ascii_lowercase())
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Dimetric => "dimetric",
            Self::DimetricSouth => "dimetric-south",
            Self::DimetricWest => "dimetric-west",
            Self::DimetricNorth => "dimetric-north",
            Self::Isometric => "isometric",
            Self::IsometricSouth => "isometric-south",
            Self::IsometricWest => "isometric-west",
            Self::IsometricNorth => "isometric-north",
            Self::Side => "side",
            Self::Across => "across",
            Self::Oblique => "oblique",
            Self::TerrariumEast => "terrarium-east",
            Self::TerrariumSouth => "terrarium-south",
            Self::TerrariumWest => "terrarium-west",
            Self::TerrariumNorth => "terrarium-north",
        }
    }

    pub fn forward(self) -> [f32; 3] {
        let (yaw, pitch) = (OBLIQUE_DEGREES.to_radians(), OBLIQUE_DEGREES.to_radians());
        let [dx, dy, dz] = dimetric_forward();
        match self {
            Self::Dimetric => [dx, dy, dz],
            Self::DimetricSouth => [-dx, dy, dz],
            Self::DimetricWest => [-dx, dy, -dz],
            Self::DimetricNorth => [dx, dy, -dz],
            Self::Isometric => [-1.0, -1.0, -1.0],
            Self::IsometricSouth => [1.0, -1.0, -1.0],
            Self::IsometricWest => [1.0, -1.0, 1.0],
            Self::IsometricNorth => [-1.0, -1.0, 1.0],
            Self::Side => [0.0, 0.0, -1.0],
            Self::Across => [-1.0, 0.0, 0.0],
            Self::Oblique => [
                -yaw.sin() * pitch.cos(),
                -pitch.sin(),
                -yaw.cos() * pitch.cos(),
            ],
            Self::TerrariumEast => terrarium_forward([-1.0, 0.0, 0.0]),
            Self::TerrariumSouth => terrarium_forward([0.0, 0.0, -1.0]),
            Self::TerrariumWest => terrarium_forward([1.0, 0.0, 0.0]),
            Self::TerrariumNorth => terrarium_forward([0.0, 0.0, 1.0]),
        }
    }

    pub fn basis(self) -> [[f32; 3]; 3] {
        let forward = normalize(self.forward()).unwrap_or([0.0, 0.0, -1.0]);
        let right = normalize(cross(forward, UP)).unwrap_or([1.0, 0.0, 0.0]);
        let up = normalize(cross(right, forward)).unwrap_or(UP);
        [right, up, forward]
    }

    pub fn vertical_half(self, half_height: f32) -> f32 {
        let [right, up, forward] = self.basis();
        right[1].abs() * half_height * WIDEST_ASPECT
            + up[1].abs() * half_height
            + forward[1].abs() * self.slab_reach(half_height, WIDEST_ASPECT)
    }

    pub fn slab_reach(self, half_height: f32, aspect: f32) -> f32 {
        SlabWall::new(
            self.forward(),
            UP,
            half_height,
            aspect,
            self.depth(half_height, aspect),
        )
        .map_or(SLAB_DEPTH * 0.5, |wall| wall.reach)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Framing {
    pub half_height: f32,
    pub mode: CameraMode,
}

impl Framing {
    pub fn new(half_height: f32, mode: CameraMode) -> Self {
        Self { half_height, mode }
    }
}

const WIDEST_ASPECT: f32 = 1.0;

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize(value: [f32; 3]) -> Option<[f32; 3]> {
    let length = dot(value, value).sqrt();
    (length > 1e-6).then(|| [value[0] / length, value[1] / length, value[2] / length])
}

fn dimetric_forward() -> [f32; 3] {
    isometer::SlabCamera::dimetric_2_1([0.0; 3], 1.0, 1.0, 1.0)
        .expect("unit extents frame")
        .forward
}

fn terrarium_forward(horizontal: [f32; 3]) -> [f32; 3] {
    let pitch = TERRARIUM_DEGREES.to_radians();
    [
        horizontal[0] * pitch.cos(),
        -pitch.sin(),
        horizontal[2] * pitch.cos(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_isometric_has_equal_axes_and_full_ground_depth() {
        for mode in [
            CameraMode::Isometric,
            CameraMode::IsometricSouth,
            CameraMode::IsometricWest,
            CameraMode::IsometricNorth,
        ] {
            let [r, u, f] = mode.basis();
            let lengths = [0, 1, 2].map(|i| r[i].hypot(u[i]));
            assert!((lengths[0] - lengths[1]).abs() < 1e-6);
            assert!((lengths[1] - lengths[2]).abs() < 1e-6);
            assert!(f[1] < -0.57);
            let camera = super::super::view::slab_camera(mode, [0.; 3], 28., 1.78);
            assert!(camera.depth > 100.);
            assert!(camera.window().holds([20., 0., 20.]));
            assert!(camera.clip().max - camera.clip().min > 100.);
            let turn = mode.quarter_turn(false).quarter_turn(true);
            assert_eq!(turn, mode);
            let centre =
                super::super::centre_on([0; 3], super::super::Pan { x: 2., y: 0. }, 28., mode);
            assert!((dot(centre, r) - 2.).abs() < 1e-6);
            assert!(dot(centre, u).abs() < 1e-6);
        }
    }

    #[test]
    fn the_default_is_the_wings_dimetric_in_quarter_turns() {
        assert_eq!(CameraMode::default(), CameraMode::Dimetric);
        let centre = [3.0, 30.0, -5.0];
        let wing = isometer::SlabCamera::dimetric_2_1(centre, 28.0, 1.78, 64.0)
            .expect("the wing's default frames");
        assert_eq!(CameraMode::Dimetric.forward(), wing.forward);
        let ours = super::super::view::slab_camera(CameraMode::Dimetric, centre, 28.0, 1.78);
        assert_eq!(ours.basis(), wing.basis());
        let mut mode = CameraMode::Dimetric;
        for _ in 0..4 {
            assert!(mode.is_surface(), "{} is not a surface view", mode.name());
            let forward = mode.forward();
            assert_eq!(forward[1], -0.5, "{} is not pitched 30 degrees", mode.name());
            assert_eq!(forward[0].abs(), forward[2].abs(), "{} is off the grid", mode.name());
            let [right, up, _] = mode.basis();
            let (dx, dy) = (dot(right, [1.0, 0.0, 0.0]), dot(up, [1.0, 0.0, 0.0]));
            assert!((dy.abs() / dx.abs() - 0.5).abs() < 1e-5, "{} tiles are not 2:1", mode.name());
            let camera = super::super::view::slab_camera(mode, [0.; 3], 28., 1.78);
            assert!(camera.depth > 100., "{} does not frame the ground", mode.name());
            mode = mode.quarter_turn(false);
        }
        assert_eq!(mode, CameraMode::Dimetric, "four turns come back");
        assert_eq!(CameraMode::Dimetric.quarter_turn(true), CameraMode::DimetricNorth);
    }

    #[test]
    fn every_mode_round_trips_through_its_name() {
        for mode in CameraMode::ALL {
            assert_eq!(CameraMode::parse(mode.name()), Some(mode));
            assert_eq!(CameraMode::parse(&mode.name().to_uppercase()), Some(mode));
        }
        assert_eq!(CameraMode::default(), CameraMode::Dimetric);
        assert_eq!(CameraMode::parse("unknown"), None);
        assert!(CameraMode::TerrariumEast.is_terrarium());
        assert!(!CameraMode::Oblique.is_terrarium());
    }

    #[test]
    fn terrarium_turns_four_times_back_to_the_start() {
        let mut mode = CameraMode::TerrariumEast;
        for _ in 0..4 {
            mode = mode.quarter_turn(false);
        }
        assert_eq!(mode, CameraMode::TerrariumEast);
        assert_eq!(
            CameraMode::TerrariumEast.quarter_turn(true),
            CameraMode::TerrariumNorth
        );
        assert_eq!(CameraMode::Side.quarter_turn(false), CameraMode::Side);
    }

    #[test]
    fn terrarium_views_keep_world_up_and_share_a_center() {
        let centre = [13.0, 29.0, -7.0];
        for mode in [
            CameraMode::TerrariumEast,
            CameraMode::TerrariumSouth,
            CameraMode::TerrariumWest,
            CameraMode::TerrariumNorth,
        ] {
            let forward = mode.forward();
            assert!((forward[1] + TERRARIUM_DEGREES.to_radians().sin()).abs() < 1e-5);
            let [right, up, basis_forward] = mode.basis();
            assert!(dot(up, UP) > 0.97, "{} lost world up", mode.name());
            assert!(
                dot(forward, basis_forward) > 0.999,
                "{} changed forward",
                mode.name()
            );
            assert!(
                super::super::view::slab_camera(mode, centre, 28.0, 1.0)
                    .window()
                    .holds([13.0, 29.0, -7.0])
            );
            assert!(dot(right, right) > 0.99);
        }
        let first = CameraMode::TerrariumEast.forward();
        assert!(
            first[0] < -0.9 && first[2].abs() < 1e-5,
            "east starts across -x"
        );
    }

    #[test]
    fn every_basis_is_orthonormal() {
        for mode in CameraMode::ALL {
            let axes = mode.basis();
            for axis in axes {
                assert!(
                    (dot(axis, axis) - 1.0).abs() < 1e-5,
                    "{} has a non-unit axis {axis:?}",
                    mode.name()
                );
            }
            for (a, b) in [(0, 1), (1, 2), (0, 2)] {
                assert!(
                    dot(axes[a], axes[b]).abs() < 1e-5,
                    "{}: axes {a} and {b} are not perpendicular",
                    mode.name()
                );
            }
        }
    }

    #[test]
    fn the_body_chain_projects_to_nothing_side_on_and_to_a_full_span_across() {
        let chain = [0.0, 0.0, 1.0];
        let screen = |mode: CameraMode| {
            let [right, up, _] = mode.basis();
            (dot(chain, right), dot(chain, up))
        };

        let (x, y) = screen(CameraMode::Side);
        assert!(x.abs() < 1e-5 && y.abs() < 1e-5, "side draws it end-on");

        let (x, y) = screen(CameraMode::Across);
        assert!((x.abs() - 1.0).abs() < 1e-5, "across draws it full length");
        assert!(y.abs() < 1e-5, "and level");

        let (x, y) = screen(CameraMode::Oblique);
        assert!(x.abs() > 0.3 && y.abs() > 0.3, "oblique draws a diagonal");
        let length = (x * x + y * y).sqrt();
        assert!(
            (0.4..0.55).contains(&length),
            "a short one: {length} of the across span"
        );
    }

    #[test]
    fn a_tilted_camera_declares_the_extra_height_it_frames() {
        assert_eq!(CameraMode::Side.vertical_half(28.0), 28.0);
        assert_eq!(CameraMode::Across.vertical_half(28.0), 28.0);
        let tilted = CameraMode::Oblique.vertical_half(28.0);
        assert!(
            (32.5..33.5).contains(&tilted),
            "28 cos20 plus the seeded slab's reach leaning into y: {tilted}"
        );
    }

    #[test]
    fn a_level_camera_reaches_exactly_the_half_depth_it_always_did() {
        for mode in [CameraMode::Side, CameraMode::Across] {
            for half in [20.0, 28.0, 48.0] {
                for aspect in [1.0, 1.78] {
                    assert_eq!(
                        mode.slab_reach(half, aspect),
                        SLAB_DEPTH * 0.5,
                        "{} moved its slab reach",
                        mode.name()
                    );
                }
            }
        }
        assert!(
            CameraMode::Oblique.slab_reach(28.0, 1.78) > SLAB_DEPTH * 0.5,
            "a tilted section reaches past its half depth"
        );
    }

    #[test]
    fn the_shared_camera_keeps_each_preset_to_the_bit() {
        let centre = [3.0, 30.0, -5.0];
        for mode in CameraMode::ALL {
            for half in [20.0, 28.0, 48.0] {
                for aspect in [1.0, 1.78] {
                    let camera = super::super::view::slab_camera(mode, centre, half, aspect);
                    assert_eq!(
                        camera.basis(),
                        mode.basis(),
                        "{} moved its basis on the shared camera",
                        mode.name()
                    );
                    assert_eq!(
                        camera.reach(),
                        mode.slab_reach(half, aspect),
                        "{} moved its slab reach on the shared camera",
                        mode.name()
                    );
                }
            }
        }
    }
}
