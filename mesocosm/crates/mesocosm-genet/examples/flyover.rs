use isometer::lens::{Flight, Grade, Lens};
use mesocosm_genet::maps;

fn write_png(path: &std::path::Path, width: u32, height: u32, pixels: &[u8]) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let file = std::fs::File::create(path).expect("capture file");
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .expect("png header")
        .write_image_data(pixels)
        .expect("png data");
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "captures".into());
    let out = std::path::Path::new(&out);

    let (width, height) = (1280, 720);
    let Some(mut lens) = Lens::headless(width, height) else {
        eprintln!("no adapter; the probe needs a GPU");
        std::process::exit(1);
    };
    let world = maps::synthesize(4_242, 1024);

    let terrain_at = |x: f32, z: f32| -> f32 {
        let i = (z as u32 % world.side) * world.side + (x as u32 % world.side);
        world.height[i as usize] as f32
    };

    for (name, look) in [
        ("retro", Grade::retro(world.palette.len() as u32)),
        ("clay", Grade::clay()),
    ] {
        for frame in 0..3 {
            let t = frame as f32;
            let (x, z) = (430.0 + t * 8.0, 350.0 + t * 5.0);
            let flight = Flight {
                eye: [x, terrain_at(x, z) + 90.0, z],
                yaw: 0.85 + t * 0.03,
                pitch: -0.26,
                fov: 1.15,
                far: 800.0,
            };
            let pixels = lens.render(&world, &flight, &look);
            let path = out.join(format!("16_lens_{name}_{frame}.png"));
            write_png(&path, width, height, &pixels);
            println!("captured {}", path.display());
        }

        let vista = Flight {
            eye: [430.0, 330.0, 350.0],
            yaw: 0.85,
            pitch: -0.42,
            fov: 1.2,
            far: 900.0,
        };
        let pixels = lens.render(&world, &vista, &look);
        let path = out.join(format!("16_lens_{name}_vista.png"));
        write_png(&path, width, height, &pixels);
        println!("captured {}", path.display());
    }
}
