use crate::schema::{Entity, PartId};
use std::collections::BTreeSet;
use wing_glyphs::{ExpressionTable, GlyphId};

pub fn embodied(e: &Entity, table: &ExpressionTable) -> BTreeSet<GlyphId> {
    embodied_by(traits_of(e), table)
}

pub fn expressed_traits(e: &Entity) -> BTreeSet<String> {
    traits_by(traits_of(e))
}

pub fn bearing_parts(e: &Entity, table: &ExpressionTable, glyph: &str) -> Vec<PartId> {
    bearing_by(traits_of(e), table, glyph)
}

fn traits_of(e: &Entity) -> impl Iterator<Item = (PartId, Vec<String>)> + '_ {
    e.living()
        .map(|(id, p)| (id, p.functions.iter().cloned().collect()))
}

pub fn embodied_by<I, T>(parts: I, table: &ExpressionTable) -> BTreeSet<GlyphId>
where
    I: IntoIterator<Item = (PartId, T)>,
    T: IntoIterator<Item = String>,
{
    let mut found = BTreeSet::new();
    for id in traits_by(parts) {
        found.extend(table.glyphs_of(&id).iter().cloned());
    }
    found
}

pub fn traits_by<I, T>(parts: I) -> BTreeSet<String>
where
    I: IntoIterator<Item = (PartId, T)>,
    T: IntoIterator<Item = String>,
{
    parts.into_iter().flat_map(|(_, traits)| traits).collect()
}

pub fn bearing_by<I, T>(parts: I, table: &ExpressionTable, glyph: &str) -> Vec<PartId>
where
    I: IntoIterator<Item = (PartId, T)>,
    T: IntoIterator<Item = String>,
{
    let bears = |t: String| table.glyphs_of(&t).iter().any(|g| g == glyph);
    parts
        .into_iter()
        .filter_map(|(part, traits)| traits.into_iter().any(bears).then_some(part))
        .collect()
}
