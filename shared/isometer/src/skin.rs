use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

pub use isometer_core::PartSkin;
use isometer_core::form::{self, MATERIAL_BODY, MATERIAL_EDGE};
use isometer_core::{BodyDocument, PartId, classify};
use isometer_mesh::Volume;
use isometer_render::PartMaterial;

use crate::bodies::{PaletteColour, SubjectKey};
use crate::volumes::DeclaredExtentVolumes;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkinRules {
    pub matter: BTreeMap<String, [u8; 3]>,
    pub bounds: ([u8; 3], [u8; 3]),
    pub empty: [u8; 3],
    pub jitter: u8,
}

impl Default for SkinRules {
    fn default() -> Self {
        Self {
            matter: BTreeMap::new(),
            bounds: ([70, 60, 50], [200, 185, 160]),
            empty: [128, 120, 110],
            jitter: 10,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SkinBody<'a> {
    pub subject: SubjectKey,
    pub document: &'a BodyDocument,
    pub parts: &'a [PartSkin],
    pub seed: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Skin {
    pub documents: BTreeMap<SubjectKey, BodyDocument>,
    pub volumes: DeclaredExtentVolumes,
    pub palettes: BTreeMap<SubjectKey, Vec<PaletteColour>>,
    pub marks: BTreeMap<SubjectKey, Vec<PartMaterial>>,
    pub patterns: BTreeMap<SubjectKey, u32>,
    pub motions: BTreeMap<SubjectKey, u64>,
}

/// Resolution of presentation documents, relative to an anatomy cell.
/// Apply its inverse exactly once at placement, not to the simulated pose.
pub const SKIN_GRAIN:i32=3;

const RAMP_LEN: usize = (MATERIAL_EDGE - MATERIAL_BODY + 1) as usize;

pub fn skin<'a>(
    bodies: impl IntoIterator<Item = SkinBody<'a>>,
    rules: &SkinRules,
) -> Result<Skin, String> {
    let mut out = Skin::default();
    for body in bodies {
        let mut document = body.document.clone();
        let mut palette: Vec<PaletteColour> = vec![[0, 0, 0]];
        let mut ramps: Vec<([u8; 3], u8)> = Vec::new();
        let skins: BTreeMap<PartId, &PartSkin> = body.parts.iter().map(|p| (p.part, p)).collect();
        let mut lineage_pattern = 0u64;
        let mut lineage_motion = 0u64;
        for part in document.parts.iter_mut().filter(|part| !part.severed) {
            let pskin = skins.get(&part.id).copied();
            if let Some(ps) = pskin {
                if ps.pattern_seed != 0 {
                    lineage_pattern = ps.pattern_seed;
                }
                if ps.motion_seed != 0 {
                    lineage_motion = ps.motion_seed;
                }
            }
            let color_seed = body.seed ^ pskin.map_or(0, |s| s.color_seed);
            let base_colour = shift(part_colour(pskin, rules), color_seed, rules.jitter);
            let ramp_base = match ramps.iter().find(|(c, _)| *c == base_colour) {
                Some((_, slot)) => *slot,
                None if palette.len() + RAMP_LEN <= 240 => {
                    let start = palette.len() as u8;
                    palette.extend(anatomical_ramp(base_colour));
                    ramps.push((base_colour, start));
                    start
                }
                None => ramps.first().map_or(1, |(_, slot)| *slot),
            };
            let shape_name = if !part.shape.is_empty() {
                part.shape.as_str()
            } else {
                pskin.map_or("", |s| s.shape.as_str())
            };
            let genes = pskin.map_or(&[][..], |s| s.form_genes.as_slice());
            let form_seed = pskin.map_or(0, |s| s.form_seed);
            let half=part.half_extent;
            let scale=|v:[i32;3]|->Result<[i32;3],String>{
                if v.iter().any(|n|n.checked_mul(SKIN_GRAIN).is_none()){return Err("part outside the drawing grid".into())}
                Ok(v.map(|n|n*SKIN_GRAIN))
            };
            part.half_extent=scale(half)?;
            part.pivot=scale(part.pivot)?;
            if let Some(link)=&mut part.attachment {link.offset=scale(link.offset)?;}
            let volume = form_v2(half, shape_name, genes, form_seed, ramp_base);
            let reference = volume.content_ref();
            out.volumes.insert(reference, volume);
            part.volume = reference;
        }
        let pattern_u32 = derive_pattern_seed(body.seed, lineage_pattern);
        if pattern_u32 != 0 {
            out.patterns.insert(body.subject, pattern_u32);
        }
        let motion_seed = if lineage_motion != 0 {
            lineage_motion ^ body.seed.wrapping_mul(0x9e37_79b9_7f4a_7c15)
        } else {
            body.seed
        };
        if motion_seed != 0 {
            out.motions.insert(body.subject, motion_seed);
        }
        out.marks.insert(body.subject, function_marks(body.parts));
        out.palettes.insert(body.subject, palette);
        out.documents.insert(body.subject, document);
    }
    Ok(out)
}

fn anatomical_ramp(base: [u8; 3]) -> [[u8; 3]; RAMP_LEN] {
    let scale = |c: [u8; 3], num: u16, den: u16, add: i16| -> [u8; 3] {
        c.map(|v| ((i32::from(v) * i32::from(num) / i32::from(den)) + i32::from(add)).clamp(0, 255) as u8)
    };
    let lum = (u16::from(base[0]) + u16::from(base[1]) * 2 + u16::from(base[2])) / 4;
    let sensor = if lum > 110 {
        scale(base, 36, 100, -8)
    } else {
        scale(base, 145, 100, 42)
    };
    [
        base,                         // MATERIAL_BODY (exact base colour)
        scale(base, 88, 100, -2),     // MATERIAL_LIMB
        scale(base, 112, 100, 10),    // MATERIAL_PLATE
        sensor,                       // MATERIAL_SENSOR
        scale(base, 68, 100, -4),     // MATERIAL_JOINT
        scale(base, 122, 100, 18),    // MATERIAL_EDGE
    ]
}

pub fn derive_pattern_seed(member_seed: u64, lineage_pattern: u64) -> u32 {
    if member_seed == 0 && lineage_pattern == 0 {
        return 0;
    }
    // Keep the lowest 2 bits from lineage_pattern (when present) so members of one
    // lineage share a species pattern motif (bands, rosettes, saddle, scale fleck)
    // while member_seed shifts phase and individual markings!
    let mut h = (lineage_pattern ^ member_seed.wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 30;
    let raw = (h as u32) | 4u32;
    if lineage_pattern != 0 {
        (raw & !3u32) | ((lineage_pattern as u32) & 3u32)
    } else {
        raw
    }
}

fn form_v2(
    half: [i32; 3],
    shape_name: &str,
    genes: &[(String, i32)],
    form_seed: u64,
    ramp_base: u8,
) -> Volume {
    let role=classify(half);
    let half=half.map(|v|v*SKIN_GRAIN);
    let extent = half.map(|h| (h.max(0) as u32) * 2);
    if extent.contains(&0) {
        return Volume::empty(extent);
    }
    let expressed = form::express(role, shape_name, half, genes, form_seed);
    let mut volume = Volume::empty(extent);
    for (v, slot, _) in form::solid(&expressed, half) {
        let offset = slot.saturating_sub(MATERIAL_BODY).min((RAMP_LEN - 1) as u8);
        volume.set(v[0], v[1], v[2], ramp_base.saturating_add(offset));
    }
    volume
}

fn part_colour(part: Option<&PartSkin>, rules: &SkinRules) -> [u8; 3] {
    let Some(part) = part else {
        return rules.empty;
    };
    let total: u128 = part.matter.values().map(|amount| u128::from(*amount)).sum();
    if total == 0 {
        return rules.empty;
    }
    let mut sum = [0u128; 3];
    for (key, amount) in &part.matter {
        let colour = rules.matter.get(key).copied().unwrap_or_else(|| drawn(key, rules));
        for channel in 0..3 {
            sum[channel] += u128::from(colour[channel]) * u128::from(*amount);
        }
    }
    sum.map(|channel| (channel / total) as u8)
}

fn drawn(key: &str, rules: &SkinRules) -> [u8; 3] {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut hasher);
    let bits = hasher.finish();
    let (low, high) = rules.bounds;
    [0, 1, 2].map(|channel| {
        let span = u64::from(high[channel].saturating_sub(low[channel])) + 1;
        low[channel] + ((bits >> (channel * 16)) % span) as u8
    })
}

fn shift(colour: [u8; 3], seed: u64, jitter: u8) -> [u8; 3] {
    if jitter == 0 {
        return colour;
    }
    let span = 2 * u64::from(jitter) + 1;
    let mut out = colour;
    for channel in 0..3 {
        let offset = ((seed >> (channel * 8 + 8)) % span) as i16 - i16::from(jitter);
        out[channel] = (i16::from(colour[channel]) + offset).clamp(0, 255) as u8;
    }
    out
}

pub fn function_marks(parts: &[PartSkin]) -> Vec<PartMaterial> {
    let mut out = Vec::new();
    for part in parts {
        if part.capacity == 0 {
            continue;
        }
        let mut counts = [0u64; 5];
        for (function, &cells) in &part.functions {
            let channel = match function.as_str() {
                "function:contract" | "function:support" | "function:grip" | "function:adhesion" => 0,
                "function:intake" | "function:excrete" => 1,
                "function:sense" | "function:conduct" | "function:gate" | "function:circulate" => 2,
                "function:fix" | "function:respire" => 3,
                "function:store" | "function:reproduce" | "function:secrete" => 4,
                _ => continue,
            };
            counts[channel] += u64::from(cells);
        }
        for (channel, count) in counts.into_iter().enumerate().filter(|(_, n)| *n > 0) {
            out.push(PartMaterial {
                part: part.part,
                material: channel as u8,
                fraction: count as f32 / part.capacity as f32,
            });
        }
    }
    out
}

#[cfg(test)]
#[path = "skin_tests.rs"]
mod tests;
