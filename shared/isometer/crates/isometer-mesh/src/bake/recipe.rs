use serde::{Deserialize, Serialize};

use crate::voxel::{Rgb, Voxels};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Palette(pub Vec<Rgb>);

impl Palette {
    pub fn new(colors: Vec<Rgb>) -> Self {
        Palette(colors)
    }

    pub fn color(&self, i: u8) -> Rgb {
        self.0.get(i as usize).copied().unwrap_or([255, 0, 255])
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Clip {
    pub name: String,
    pub frames: Vec<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Appearance {
    pub layers: Vec<String>,
    pub palette: Palette,
    pub clips: Vec<Clip>,
}

pub fn compose(layers: &[&Voxels]) -> Voxels {
    let dx = layers.iter().map(|l| l.dx).max().unwrap_or(1);
    let dy = layers.iter().map(|l| l.dy).max().unwrap_or(1);
    let dz = layers.iter().map(|l| l.dz).max().unwrap_or(1);
    let mut out = Voxels::new(dx, dy, dz);
    for layer in layers {
        out.blit(layer, 0, 0, 0);
    }
    out
}
