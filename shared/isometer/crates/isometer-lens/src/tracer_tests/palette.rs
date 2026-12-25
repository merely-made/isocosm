use isometer_core::ground::{Ground, Terrain};

use crate::{
    BrickFrameInput, BrickMap, BrickRevision, BrickTracer, Grade, TerrainAppearance,
    TerrainPalette, TraceCamera,
};
use crate::{Ambient, LightBlock, PointLight, Sun, fixed_light};

const BANDS: i32 = 17;
const EXTENT: i32 = 17;
const SURFACE: i32 = 6;
const WIDTH: u32 = 256;
const HEIGHT: u32 = 64;
const HALF: f32 = 18.0;

struct Bands;

impl Terrain for Bands {
    fn sea_level(&self, _extent: i32) -> i32 {
        1
    }

    fn surface(&self, _extent: i32, _x: i32, _z: i32) -> i32 {
        SURFACE
    }
}

fn band_of(x: i32) -> i32 {
    ((x + EXTENT) / 2).min(BANDS - 1)
}

fn material_of(band: i32) -> u8 {
    if band == BANDS - 1 {
        40
    } else {
        band as u8 + 1
    }
}

fn column_of(band: i32) -> i32 {
    band * 2 - EXTENT
}

fn banded_ground() -> Ground {
    Ground::grow_with(&Bands, EXTENT, |x, _z, _depth| material_of(band_of(x)))
}

fn overhead() -> TraceCamera {
    TraceCamera::orthographic_slab(
        [0.5, SURFACE as f32 + 8.0, 0.5],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, -1.0],
        HALF,
        1.0,
        16.0,
    )
    .expect("a level overhead slab")
}

fn probe(world_x: f32) -> usize {
    let ndc = (world_x - 0.5) / HALF;
    let column = (((ndc + 1.0) * WIDTH as f32 / 2.0) - 0.5).round() as usize;
    let row = (HEIGHT / 2) as usize;
    (row * WIDTH as usize + column) * 4
}

fn unfogged() -> Grade {
    Grade {
        fog_start: 1.0,
        ..Grade::clay()
    }
}

#[test]
fn surface_patterns_stay_on_the_map_when_the_window_moves() {
    use crate::Surface::*;
    let Some(mut tracer) = crate::test_gpu::tracer(256, 256) else {
        eprintln!("no adapter; skipping surface projection");
        return;
    };
    let ground = Ground::grow_with(&Bands, EXTENT, |_, _, _| 1);
    let map = BrickMap::from_ground(&ground).unwrap();
    let grade = unfogged();
    let appearance = TerrainAppearance {
        soil: [0.0; 3], rock: [0.0; 3], unknown: [0.0; 3], sky: [0.0; 3],
        underground: [0.0; 3], section_centre: [0.0; 3], clearing_y: 0.0,
    };
    let mut draw = |surface, phase, eye_x| {
        let camera = TraceCamera::orthographic_slab(
            [eye_x, SURFACE as f32 + 8.0, 0.0],
            [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], 8.0, 1.0, 16.0,
        ).unwrap();
        let palette = TerrainPalette::new([[0.0; 3], [0.24, 0.36, 0.19]])
            .with_surfaces([phase, 0, -1], [Plain, surface]);
        let input = BrickFrameInput::for_camera(&map, BrickRevision(ground.revision()), camera, &grade)
            .with_terrain_appearance(appearance)
            .with_terrain_palette(&palette);
        tracer.capture(input).unwrap().pixels
    };
    let flat = draw(Plain, 0, 0.0);
    for finish in [Meadow, Water, Stone, Timber, Foliage, Tile, Earth, Brick] {
        let original = draw(finish, -1, 0.0);
        assert!(original != flat, "{finish:?} did not affect the visible material");
        assert!(original == draw(finish, 251, 4.0), "{finish:?} moved with the window");
        assert!(original != draw(finish, 251, 0.0), "{finish:?} ignored the origin");
    }
}

fn top_face_light() -> f32 {
    let sun = [0.4f32, 0.8, 0.3];
    let length = (sun[0] * sun[0] + sun[1] * sun[1] + sun[2] * sun[2]).sqrt();
    0.38 + 0.62 * (sun[1] / length)
}

fn expect_colour(pixels: &[u8], at: usize, colour: [f32; 3], what: &str) {
    expect_lit(pixels, at, colour.map(|c| c * top_face_light()), what);
}

fn expect_habitat(pixels: &[u8], at: usize, colour: [f32; 3], what: &str) {
    let encoded = colour.map(|c| {
        let lit = c * top_face_light();
        if lit <= 0.0031308 {
            12.92 * lit
        } else {
            1.055 * lit.powf(1.0 / 2.4) - 0.055
        }
    });
    expect_lit(pixels, at, encoded, what);
}

fn expect_lit(pixels: &[u8], at: usize, colour: [f32; 3], what: &str) {
    for channel in 0..3 {
        let expected = (colour[channel] * 255.0).round() as i32;
        let actual = pixels[at + channel] as i32;
        assert!(
            (expected - actual).abs() <= 2,
            "{what}: channel {channel} read {actual}, expected {expected}"
        );
    }
}

#[test]
fn a_bound_palette_draws_every_material_at_its_table_colour() {
    let ground = banded_ground();
    let map = BrickMap::from_ground(&ground).expect("atlas capacity");
    let Some(mut tracer) = crate::test_gpu::tracer(WIDTH, HEIGHT) else {
        eprintln!("no adapter; skipping terrain palette receipt");
        return;
    };
    let unknown = [0.9, 0.1, 0.9];
    let colour = |material: u8| {
        let index = material as f32;
        [
            index / 20.0,
            ((material * 3) % 20) as f32 / 20.0,
            ((material * 7) % 20) as f32 / 20.0,
        ]
    };
    let palette =
        TerrainPalette::new(std::iter::once(unknown).chain((1..=(BANDS - 1) as u8).map(colour)));
    assert_eq!(palette.len(), BANDS as usize);

    let grade = unfogged();
    let frame = tracer
        .capture(
            BrickFrameInput::for_camera(&map, BrickRevision(ground.revision()), overhead(), &grade)
                .with_terrain_palette(&palette),
        )
        .expect("palette frame");

    for band in 0..BANDS {
        let at = probe(column_of(band) as f32 + 0.5);
        let material = material_of(band);
        let expected = palette.colour(material).expect("a non-empty table");
        if band == BANDS - 1 {
            assert_eq!(
                expected, unknown,
                "a material past the table reads as entry 0"
            );
        } else {
            assert_eq!(expected, colour(material));
        }
        expect_colour(&frame.pixels, at, expected, &format!("material {material}"));
    }
}

#[test]
fn an_unbound_palette_keeps_the_classic_and_habitat_colours_exact() {
    let ground = Ground::grow(&Bands, EXTENT);
    let map = BrickMap::from_ground(&ground).expect("atlas capacity");
    let Some(mut tracer) = crate::test_gpu::tracer(WIDTH, HEIGHT) else {
        eprintln!("no adapter; skipping unbound palette receipt");
        return;
    };
    let grade = unfogged();
    let at = probe(0.5);
    let input =
        BrickFrameInput::for_camera(&map, BrickRevision(ground.revision()), overhead(), &grade);

    let classic = tracer.capture(input).expect("classic frame");
    expect_colour(&classic.pixels, at, [0.38, 0.24, 0.13], "classic soil");

    let appearance = TerrainAppearance {
        soil: [0.30, 0.22, 0.17],
        rock: [0.25, 0.31, 0.34],
        unknown: [0.60, 0.23, 0.58],
        sky: [0.64, 0.73, 0.76],
        underground: [0.09, 0.12, 0.14],
        section_centre: [0.5, 8.0, 0.5],
        clearing_y: 8.0,
    };
    let habitat = tracer
        .capture(input.with_terrain_appearance(appearance))
        .expect("habitat frame");
    expect_habitat(&habitat.pixels, at, appearance.soil, "habitat soil");

    let empty = TerrainPalette::default();
    let still_classic = tracer
        .capture(input.with_terrain_palette(&empty))
        .expect("empty-palette classic frame");
    assert_eq!(still_classic.pixels, classic.pixels);
    let still_habitat = tracer
        .capture(
            input
                .with_terrain_appearance(appearance)
                .with_terrain_palette(&empty),
        )
        .expect("empty-palette habitat frame");
    assert_eq!(still_habitat.pixels, habitat.pixels);

    let palette = TerrainPalette::new([[0.0, 0.0, 0.0]]).with_material(3, [0.0, 0.8, 0.4]);
    let repainted = tracer
        .capture(
            input
                .with_terrain_appearance(appearance)
                .with_terrain_palette(&palette),
        )
        .expect("habitat palette frame");
    expect_habitat(
        &repainted.pixels,
        at,
        [0.0, 0.8, 0.4],
        "habitat soil repainted",
    );
}

#[test]
fn the_light_block_replaces_the_fixed_sun_and_its_points_light_the_ground() {
    let ground = Ground::grow(&Bands, EXTENT);
    let map = BrickMap::from_ground(&ground).expect("atlas capacity");
    let Some(mut tracer) = crate::test_gpu::tracer(WIDTH, HEIGHT) else {
        eprintln!("no adapter; skipping light slot receipt");
        return;
    };
    let grade = unfogged();
    let at = probe(0.5);
    let input =
        BrickFrameInput::for_camera(&map, BrickRevision(ground.revision()), overhead(), &grade);
    let soil = [0.38, 0.24, 0.13];
    let read = |tracer: &mut BrickTracer, light: &LightBlock| {
        let frame = tracer.capture(input.with_light(light)).expect("lit frame");
        frame.pixels[at..at + 3].to_vec()
    };
    let default = tracer.capture(input).expect("default frame");
    assert_eq!(read(&mut tracer, &fixed_light()), default.pixels[at..at + 3]);

    let ambient = |intensity| Ambient { color: [1.0; 3], intensity };
    let zenith = |intensity, sun: f32| LightBlock {
        sun: Some(Sun { direction: [0.0, -1.0, 0.0], color: [1.0; 3], intensity: sun, casts_shadows: false }),
        ambient: ambient(intensity),
        points: Vec::new(),
    };
    let top = SURFACE as f32 + 1.0;
    let torch = |height: f32| LightBlock {
        sun: None,
        ambient: ambient(0.1),
        points: vec![PointLight {
            position: [0.5, top + height, 0.5],
            color: [1.0; 3],
            intensity: 2.0,
            radius: 12.0,
            casts_shadows: false,
        }],
    };
    let window = (1.0f32 - (3.0f32 / 12.0).powi(4)).powi(2);
    for (light, level, what) in [
        (zenith(0.2, 0.5), 0.7, "ambient and sun"),
        (zenith(0.1, 0.0), 0.1, "night: ambient only"),
        (torch(3.0), 0.1 + 2.0 * window / 9.0, "a point light three cells up"),
        (torch(13.0), 0.1, "a point light past its radius"),
    ] {
        let got = read(&mut tracer, &light);
        for channel in 0..3 {
            let expected = (soil[channel] * level * 255.0_f32).round() as i32;
            assert!((expected - got[channel] as i32).abs() <= 2, "{what}: channel {channel}");
        }
    }
}
