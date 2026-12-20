use crate::{BrickFrameInput, BrickMap, BrickRevision, BrickTracer, Grade, TraceCamera};

use super::ground;

const SLAB_DEPTH: f32 = 16.0;
const HALF_HEIGHT: f32 = 28.0;
const PALETTE: u32 = 3;
const TILT: f32 = 20.0;
const WIDTH: u32 = 192;
const HEIGHT: u32 = 128;

fn forwards() -> [(&'static str, [f32; 3]); 2] {
    let (yaw, pitch) = (TILT.to_radians(), TILT.to_radians());
    [
        (
            "meso-oblique",
            [
                -yaw.sin() * pitch.cos(),
                -pitch.sin(),
                -yaw.cos() * pitch.cos(),
            ],
        ),
        ("paredros-default", [0.70, -0.28, 0.70]),
    ]
}

struct Probe {
    ground: isometer_core::ground::Ground,
    map: BrickMap,
    tracer: BrickTracer,
}

struct Terraces;

impl isometer_core::Terrain for Terraces {
    fn sea_level(&self, _extent: i32) -> i32 {
        0
    }

    fn surface(&self, _extent: i32, x: i32, z: i32) -> i32 {
        8 + 4 * (x.div_euclid(6) + z.div_euclid(6)).rem_euclid(3)
    }
}

impl Probe {
    fn new(reason: &str) -> Option<Self> {
        Self::over(ground(), reason)
    }

    fn over(ground: isometer_core::ground::Ground, reason: &str) -> Option<Self> {
        let map = BrickMap::from_ground(&ground).expect("atlas capacity");
        let Some(tracer) = crate::test_gpu::tracer(WIDTH, HEIGHT) else {
            eprintln!("no adapter; skipping {reason}");
            return None;
        };
        Some(Self {
            ground,
            map,
            tracer,
        })
    }

    fn camera(&self, forward: [f32; 3]) -> TraceCamera {
        let top = self.ground.surface(0, 0).unwrap_or(0) as f32;
        TraceCamera::orthographic_slab(
            [0.0, top, 0.0],
            forward,
            [0.0, 1.0, 0.0],
            HALF_HEIGHT,
            1.5,
            SLAB_DEPTH,
        )
        .expect("a slab camera")
    }

    fn render(&mut self, camera: TraceCamera, grade: &Grade) -> Vec<[u8; 3]> {
        let input = BrickFrameInput::for_camera(
            &self.map,
            BrickRevision(self.ground.revision()),
            camera,
            grade,
        );
        self.tracer
            .capture(input)
            .expect("a graded section")
            .pixels
            .chunks_exact(4)
            .map(|texel| [texel[0], texel[1], texel[2]])
            .collect()
    }
}

fn retro() -> Grade {
    Grade::retro(PALETTE)
}

fn steady() -> Grade {
    Grade {
        dither: 0.0,
        ..Grade::retro(PALETTE)
    }
}

fn ndc(x: u32, y: u32) -> [f32; 2] {
    [
        (x as f32 + 0.5) / WIDTH as f32 * 2.0 - 1.0,
        1.0 - (y as f32 + 0.5) / HEIGHT as f32 * 2.0,
    ]
}

#[derive(Clone, Copy, Debug)]
struct Classified {
    found: bool,
    t: f32,
    normal: [f32; 3],
    material: u8,
    in_wall: bool,
}

fn classify(map: &BrickMap, camera: TraceCamera, x: u32, y: u32) -> Classified {
    let (origin, direction) = camera.ray_at(ndc(x, y)).expect("a seeded ray");
    let seeded = [0, 1, 2].map(|i| origin[i] + direction[i] * 0.0001);
    let in_wall = map.material_at(seeded.map(|v: f32| v.floor() as i32)) != 0;
    match map.trace_ray(origin, direction, camera.far()) {
        Ok(Some(hit)) => Classified {
            found: true,
            t: hit.distance,
            normal: hit.normal,
            material: hit.material,
            in_wall,
        },
        _ => Classified {
            found: false,
            t: camera.far(),
            normal: [0.0, 1.0, 0.0],
            material: 0,
            in_wall,
        },
    }
}

fn material_colour(material: u8) -> [f32; 3] {
    match material {
        3 => [0.38, 0.24, 0.13],
        2 => [0.32, 0.34, 0.40],
        _ => [0.66, 0.20, 0.72],
    }
}

fn sun() -> [f32; 3] {
    let v = [0.4f32, 0.8, 0.3];
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|c| c / length)
}

fn light_for(normal: [f32; 3]) -> f32 {
    let s = sun();
    (normal[0] * s[0] + normal[1] * s[1] + normal[2] * s[2])
        .max(0.0)
        .mul_add(0.62, 0.38)
}

fn brightest(colour: [f32; 3]) -> f32 {
    colour[0].max(colour[1]).max(colour[2])
}

fn pre_floor(hit: &Classified) -> [f32; 3] {
    let light = light_for(hit.normal);
    material_colour(hit.material).map(|c| c * light)
}

const FIRST_RUNG: f32 = 0.2;
const FLOOR_GATE: f32 = 0.25;
const FLOOR_LIFT: f32 = 0.26;

const BAYER: [f32; 16] = [
    0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0,
];

const RUNGS: [u8; 6] = [0, 64, 127, 191, 255, 255];

fn fogged(colour: [f32; 3], t: f32, far: f32, grade: &Grade) -> [f32; 3] {
    let mut fog =
        ((t / far - grade.fog_start) / (1.0 - grade.fog_start).max(0.001)).clamp(0.0, 1.0);
    if grade.fog_bands > 0.5 {
        fog = (fog * grade.fog_bands).floor() / grade.fog_bands;
    }
    [0, 1, 2].map(|i| colour[i] + (grade.fog[i] - colour[i]) * fog)
}

fn graded(
    colour: [f32; 3],
    t: f32,
    far: f32,
    grade: &Grade,
    dither: f32,
    along_hue: bool,
    floor_it: bool,
) -> [u8; 3] {
    let mixed = fogged(colour, t, far, grade);
    if grade.palette_len == 0 {
        return mixed.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    let mixed = if floor_it {
        let value = brightest(mixed);
        if value > 0.0 && value < FLOOR_GATE {
            mixed.map(|c| c * (FLOOR_LIFT / value))
        } else {
            mixed
        }
    } else {
        mixed
    };
    if along_hue {
        let value = brightest(mixed);
        if value < 1.0 / 512.0 {
            return [0, 0, 0];
        }
        let stepped = ((value + dither).clamp(0.0, 1.0) * 5.0).round() / 4.0;
        return mixed.map(|c| ((c * (stepped / value)).min(1.0) * 255.0).round() as u8);
    }
    mixed.map(|c| RUNGS[(((c + dither).clamp(0.0, 1.0) * 5.0).floor() as usize).min(5)])
}

fn from_above(hit: &Classified, camera: TraceCamera, pixel: (u32, u32)) -> bool {
    let down = camera.ray_at(ndc(pixel.0, pixel.1)).expect("a seeded ray").1[1] < 0.0;
    hit.normal[1] > 0.5 && down && !hit.in_wall
}

fn before_floor_byte(
    hit: &Classified,
    camera: TraceCamera,
    grade: &Grade,
    pixel: (u32, u32),
    dither: f32,
) -> [u8; 3] {
    let hue = from_above(hit, camera, pixel);
    graded(pre_floor(hit), hit.t, camera.far(), grade, dither, hue, false)
}

fn was_black_in_some_phase(hit: &Classified, camera: TraceCamera, pixel: (u32, u32)) -> bool {
    let grade = retro();
    BAYER.iter().any(|value| {
        before_floor_byte(hit, camera, &grade, pixel, (value / 16.0 - 0.5) * grade.dither)
            == [0, 0, 0]
    })
}

fn walk(map: &BrickMap, camera: TraceCamera) -> Vec<Classified> {
    (0..HEIGHT)
        .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
        .map(|(x, y)| classify(map, camera, x, y))
        .collect()
}

#[test]
fn no_ground_pixel_grades_to_black_under_either_forward() {
    let Some(mut probe) = Probe::new("the unlit-ground receipt") else {
        return;
    };
    let mut unlit_seen = 0usize;
    for (view, forward) in forwards() {
        let camera = probe.camera(forward);
        let walked = walk(&probe.map, camera);
        let ground = walked.iter().filter(|hit| hit.found).count();
        let mut black = 0usize;
        for (label, grade) in [("dithered", retro()), ("steady", steady())] {
            let pixels = probe.render(camera, &grade);
            let dark: Vec<(u32, u32, f32, u8)> = walked
                .iter()
                .zip(&pixels)
                .enumerate()
                .filter(|(_, (hit, texel))| hit.found && **texel == [0, 0, 0])
                .map(|(i, (hit, _))| {
                    (
                        i as u32 % WIDTH,
                        i as u32 / WIDTH,
                        brightest(pre_floor(hit)),
                        hit.material,
                    )
                })
                .collect();
            println!(
                "[{view}/{label}] ground={ground} black={} e.g. {:?}",
                dark.len(),
                &dark[..dark.len().min(6)]
            );
            if label == "dithered" {
                black = dark.len();
            }
        }
        assert_eq!(black, 0, "{view}: {black} of {ground} ground pixels graded to pure black");
        unlit_seen += walked
            .iter()
            .filter(|hit| hit.found && brightest(pre_floor(hit)) < FIRST_RUNG)
            .count();
    }
    assert!(
        unlit_seen > 100,
        "only {unlit_seen} ambient-lit ground pixels across both forwards; \
         the black-pixel assertion has nothing to bite on"
    );
}

#[test]
fn an_ambient_lit_soil_or_rock_face_sits_on_the_first_rung() {
    let terraces = isometer_core::ground::Ground::grow(&Terraces, 64);
    let Some(mut probe) = Probe::over(terraces, "the first-rung receipt") else {
        return;
    };
    let grade = steady();
    let wanted = [(3u8, "soil", 0usize), (2, "rock", 2)];
    let mut seen = [0usize; 2];
    let mut sample = [[0u8; 3]; 2];
    let mut stray: [Vec<(&str, [u8; 3])>; 2] = [Vec::new(), Vec::new()];
    for (view, forward) in forwards() {
        let camera = probe.camera(forward);
        let pixels = probe.render(camera, &grade);
        let walked = walk(&probe.map, camera);
        for (hit, texel) in walked.iter().zip(&pixels) {
            if !hit.found
                || brightest(pre_floor(hit)) >= FIRST_RUNG
                || hit.t / camera.far() > grade.fog_start
            {
                continue;
            }
            for (slot, (material, _, channel)) in wanted.iter().enumerate() {
                if hit.material != *material {
                    continue;
                }
                seen[slot] += 1;
                sample[slot] = *texel;
                if texel[*channel] != RUNGS[1] {
                    stray[slot].push((view, *texel));
                }
            }
        }
    }
    for (slot, (_, name, _)) in wanted.iter().enumerate() {
        println!(
            "[first-rung] {name}: {} unfogged ambient-lit faces, landing on {:?}",
            seen[slot], sample[slot]
        );
        assert!(
            seen[slot] > 0,
            "no unfogged ambient-lit {name} face in either frame"
        );
        let off = &stray[slot];
        assert!(
            off.is_empty(),
            "{} of {} ambient-lit {name} faces are off the first rung in their \
             brightest channel, e.g. (forward, texel) {:?}",
            off.len(),
            seen[slot],
            &off[..off.len().min(4)]
        );
    }
}

#[test]
fn the_floor_changes_only_pixels_the_dither_could_black_out() {
    let Some(mut probe) = Probe::new("the floor-reach receipt") else {
        return;
    };
    let grade = steady();
    let mut changed = 0usize;
    let mut never_black = Vec::new();
    let mut outside_gate = Vec::new();
    for (view, forward) in forwards() {
        let camera = probe.camera(forward);
        let pixels = probe.render(camera, &grade);
        let walked = walk(&probe.map, camera);
        let mut here = 0usize;
        for (index, (hit, texel)) in walked.iter().zip(&pixels).enumerate() {
            let pixel = (index as u32 % WIDTH, index as u32 / WIDTH);
            if !hit.found || from_above(hit, camera, pixel) {
                continue;
            }
            let before = before_floor_byte(hit, camera, &grade, pixel, 0.0);
            if before.iter().zip(texel).all(|(&a, &b)| a == b || (a == 127 && b == 128)) {
                continue;
            }
            changed += 1;
            here += 1;
            let value = brightest(fogged(pre_floor(hit), hit.t, camera.far(), &grade));
            let report = (view, pixel, value, hit.material, before, *texel);
            if value >= FLOOR_GATE {
                outside_gate.push(report);
            } else if !was_black_in_some_phase(hit, camera, pixel) {
                never_black.push(report);
            }
        }
        println!("[{view}/floor] changed={here}");
    }
    {
        assert!(changed > 0, "the floor changed no pixel at all");
        assert!(
            outside_gate.is_empty(),
            "{} of {changed} changed pixels are outside the floor's gate, \
             e.g. (forward, pixel, brightest, material, before, after) {:?}",
            outside_gate.len(),
            &outside_gate[..outside_gate.len().min(6)]
        );
        assert!(
            never_black.is_empty(),
            "{} of {changed} changed pixels were black in no dither phase, \
             e.g. (forward, pixel, brightest, material, before, after) {:?}",
            never_black.len(),
            &never_black[..never_black.len().min(6)]
        );
    }
}
