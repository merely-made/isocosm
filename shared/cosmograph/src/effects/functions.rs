use crate::schema::{Entity, PartId};
use std::collections::BTreeSet;
pub use wing_functions::PartRef;
use wing_functions::generation::{BodyTract, GenerationBatch, GeneratorSettings, generate};

pub fn refs(subject: u64, parts: impl IntoIterator<Item = PartId>) -> BTreeSet<PartRef> {
    parts
        .into_iter()
        .map(|part| PartRef {
            subject,
            part: part.0,
        })
        .collect()
}

pub fn live_parts(subject: u64, e: &Entity) -> BTreeSet<PartRef> {
    refs(subject, e.living().map(|(id, _)| id))
}

pub fn generate_among(
    live: &BTreeSet<PartRef>,
    seed: u64,
    settings: &GeneratorSettings,
    tracts: &[BodyTract],
) -> Result<GenerationBatch, PartRef> {
    if let Some(tract) = tracts.iter().find(|tract| !live.contains(&tract.part)) {
        return Err(tract.part);
    }
    Ok(generate(seed, settings, tracts))
}

pub fn generate_for_body(
    subject: u64,
    e: &Entity,
    seed: u64,
    settings: &GeneratorSettings,
    tracts: &[BodyTract],
) -> Result<GenerationBatch, PartRef> {
    generate_among(&live_parts(subject, e), seed, settings, tracts)
}
