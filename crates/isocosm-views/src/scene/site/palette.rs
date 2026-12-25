use isocosm_core::MapDocument;
use isometer::lens::{MAX_TERRAIN_MATERIALS, TerrainPalette};

use super::super::overlay::Tint;
use super::SiteCells;
use crate::theme::{MARK_CHOSEN, MARK_TURN, hex_rgb, material_colour, shrouded, tile_kind_colour};

const SHADES: [f32; 3] = [1.0, 0.94, 1.05];
const MARKS: [&str; 2] = [MARK_CHOSEN, MARK_TURN];
const TURF: &str = "grass";

#[derive(Clone, Debug, PartialEq)]
pub struct SitePalette {
    shades: usize,
    materials: usize,
    soil: Option<u8>,
    painted: Vec<u8>,
    tints: usize,
    plain: usize,
    shrouded: bool,
    colours: Vec<[f32; 3]>,
}

impl SitePalette {
    pub fn of(cells: &SiteCells, map: &MapDocument) -> Self {
        let kinds: Vec<&str> = cells.kinds().collect();
        let soil = kinds.iter().position(|kind| *kind == TURF);
        let mut colours: Vec<[f32; 3]> = cells.board.materials.iter().skip(1).map(|key| material_colour(key)).collect();
        let turf = tile_kind_colour(TURF).unwrap_or([0.3, 0.5, 0.2]);
        colours.push(turf);
        let materials = colours.len();
        let mut extra: Vec<[f32; 3]> = Vec::new();
        let mut painted: Vec<Option<usize>> = Vec::new();
        for (index, kind) in map.tile_kinds.iter().enumerate() {
            let laid = kinds.iter().position(|held| held == kind).filter(|at| *at > 0);
            painted.push(match laid {
                _ if index == 0 => None,
                Some(at) if Some(at) == soil => Some(materials - 1),
                Some(at) => Some(at - 1),
                None => {
                    extra.push(tile_kind_colour(kind).unwrap_or([0.0; 3]));
                    Some(materials + extra.len() - 1)
                },
            });
        }
        let extras = extra.len();
        let plain = |shades: usize| materials * shades + extras + Tint::ALL.len() + MARKS.len();
        let room = |shades: &usize| 2 * plain(*shades) < MAX_TERRAIN_MATERIALS;
        let fits = [3, 2, 1].into_iter().find(room);
        let shades = fits.unwrap_or(1);
        let slot = |at: usize| {
            let slot = if at < materials { at * shades } else { materials * shades + at - materials };
            (slot + 1).min(MAX_TERRAIN_MATERIALS - 1) as u8
        };
        let mut out = vec![[0.0; 3]];
        for colour in &colours {
            out.extend(SHADES[..shades].iter().map(|shade| colour.map(|c| (c * shade).min(1.0))));
        }
        let tints = materials * shades + extras + 1;
        out.extend(extra);
        out.extend(Tint::ALL.iter().map(|tint| tint.colour()));
        out.extend(MARKS.map(hex_rgb));
        if fits.is_some() {
            let lit = out[1..].to_vec();
            out.extend(lit.into_iter().map(shrouded));
        } else {
            out.truncate(MAX_TERRAIN_MATERIALS - 1);
            out.push(shrouded([0.0; 3]));
        }
        Self { shades, materials, soil: soil.map(|at| at as u8),
            painted: painted.into_iter().map(|at| at.map_or(0, slot)).collect(),
            tints, plain: plain(shades), shrouded: fits.is_some(), colours: out }
    }

    pub fn terrain(&self) -> TerrainPalette { TerrainPalette::new(self.colours.clone()) }

    pub fn painted(&self, kind: u16) -> u8 { self.painted.get(usize::from(kind)).copied().unwrap_or(0) }

    pub fn tint(&self, tint: Tint) -> u8 {
        let at = Tint::ALL.iter().position(|held| *held == tint).unwrap_or(0);
        (self.tints + at).min(MAX_TERRAIN_MATERIALS - 1) as u8
    }

    pub fn chosen(&self) -> u8 { self.mark(0) }
    pub fn turn(&self) -> u8 { self.mark(1) }
    fn mark(&self, at: usize) -> u8 { (self.tints + Tint::ALL.len() + at).min(MAX_TERRAIN_MATERIALS - 1) as u8 }

    pub fn cell(&self, material: u8, surface: bool, at: [i32; 3]) -> u8 {
        if material == 0 { return 0; }
        let base = if surface && Some(material) == self.soil { self.materials - 1 }
            else { (usize::from(material) - 1).min(self.materials - 1) };
        (base * self.shades + grain(at) % self.shades + 1) as u8
    }

    pub fn grained(&self, slot: u8, at: [i32; 3]) -> u8 {
        let index = usize::from(slot.saturating_sub(1));
        if slot == 0 || index >= self.materials * self.shades { return slot; }
        slot + (grain(at) % self.shades) as u8
    }

    pub fn shroud(&self, slot: u8) -> u8 {
        if slot == 0 { 0 } else if self.shrouded { slot + self.plain as u8 } else { self.colours.len() as u8 - 1 }
    }
}

fn grain(at: [i32; 3]) -> usize {
    let mut hash = 0x9e37_79b9_u32;
    for axis in at {
        hash = (hash ^ axis as u32).wrapping_mul(0x0100_0193);
        hash ^= hash >> 15;
    }
    (hash >> 8) as usize
}
