use isocosm_core::table_map::MATERIAL_COLOURS as COLOURS;
use isometer_lens::{Surface, TerrainPalette};

pub(super) const LARGEST: u8 = 30;
pub(super) const TURF: u8 = 31;
pub(super) fn index(material: u16) -> u8 {
    match material {
        0 => 0,
        held => (1 + (held - 1) % u16::from(LARGEST)) as u8,
    }
}

pub(super) fn colour(key: &str) -> [u8; 3] {
    match key {
        "world:water" => [49, 143, 158],
        "world:rock" => [158, 147, 126],
        "world:soil" => [125, 87, 60],
        "world:timber" => [167, 109, 66],
        "world:leaf" => [103, 144, 72],
        "world:willow" => [157, 169, 70],
        "world:terracotta" => [185, 83, 53],
        "world:reed" => [203, 157, 81],
        "build:grass" => [142, 172, 83],
        _ => isocosm_core::table_map::material_colour(key),
    }
}

fn surface(key: &str) -> Surface {
    match key {
        "world:water" => Surface::Water,
        "world:rock" | "build:stone-block" | "build:cobble" => Surface::Stone,
        "world:leaf" | "world:willow" | "build:leaves" => Surface::Foliage,
        "world:timber" | "world:wood" | "build:log" | "build:plank" => Surface::Timber,
        "build:grass" => Surface::Meadow,
        "build:tile" | "world:terracotta" => Surface::Tile,
        "build:thatch" | "world:reed" => Surface::Timber,
        "build:brick" => Surface::Brick,
        "world:soil" | "world:sand" | "build:clay" | "build:sand" | "build:gravel" => Surface::Earth,
        _ => Surface::Plain,
    }
}

pub(super) fn drawn(materials: &[String], origin: [i64; 3], spacing:u32) -> TerrainPalette {
    let mut colours = vec![[0.; 3]; usize::from(TURF) + 1];
    let mut surfaces = vec![Surface::Plain; colours.len()];
    let held = materials.iter().enumerate().skip(1).take(usize::from(LARGEST));
    let held = held.map(|(slot, key)| (slot, key.as_str()));
    for (slot, key) in held.chain([(usize::from(TURF), "build:grass")]) {
        let light = linear(colour(key));
        colours[slot] = light;
        surfaces[slot] = surface(key);
    }
    TerrainPalette::new(colours).with_surfaces(origin, surfaces).with_grid(origin,spacing)
}

pub(super) fn label(key: &str) -> String {
    if let Some((_, label, _)) = COLOURS.iter().find(|(held, ..)| *held == key) {
        return (*label).into();
    }
    let plain = key.rsplit(':').next().unwrap_or(key).replace('-', " ");
    let mut letters = plain.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => key.into(),
    }
}

pub(super) fn linear(colour: [u8; 3]) -> [f32; 3] {
    colour.map(|channel| {
        let v = f32::from(channel) / 255.;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    })
}
