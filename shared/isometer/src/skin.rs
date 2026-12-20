use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

pub use isometer_core::PartSkin;
use isometer_core::{BodyDocument, PartId, classify};
use isometer_mesh::{ContentEntry, ContentError, Volume};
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
}

pub fn skin<'a>(
    bodies: impl IntoIterator<Item = SkinBody<'a>>,
    rules: &SkinRules,
) -> Result<Skin, ContentError> {
    let mut out = Skin::default();
    for body in bodies {
        let mut document = body.document.clone();
        let mut palette: Vec<PaletteColour> = vec![[0, 0, 0]];
        let skins: BTreeMap<PartId, &PartSkin> = body.parts.iter().map(|p| (p.part, p)).collect();
        for part in document.parts.iter_mut().filter(|part| !part.severed) {
            let colour = shift(part_colour(skins.get(&part.id).copied(), rules), body.seed, rules.jitter);
            let slot = match palette.iter().position(|held| *held == colour) {
                Some(slot) => slot,
                None => {
                    palette.push(colour);
                    palette.len() - 1
                },
            };
            let slot = u8::try_from(slot).unwrap_or(u8::MAX);
            let volume = form(part.half_extent, slot)?;
            let reference = volume.content_ref();
            out.volumes.insert(reference, volume);
            part.volume = reference;
        }
        out.marks.insert(body.subject, function_marks(body.parts));
        out.palettes.insert(body.subject, palette);
        out.documents.insert(body.subject, document);
    }
    Ok(out)
}

fn form(half: [i32; 3], slot: u8) -> Result<Volume, ContentError> {
    let extent = half.map(|h| (h.max(0) as u32) * 2);
    if extent.contains(&0) {
        return Ok(Volume::empty(extent));
    }
    let mut volume = ContentEntry::generate(classify(half), 0, half)?.volume;
    let [dx, dy, dz] = volume.size;
    for z in 0..dz {
        for y in 0..dy {
            for x in 0..dx {
                if volume.get(x, y, z) != 0 {
                    volume.set(x, y, z, slot);
                }
            }
        }
    }
    Ok(volume)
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
