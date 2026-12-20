use super::HunkTable;
use crate::edit::Edit;
use crate::store::{self, SiteStore};
use crate::{Atlas, Result, SiteId};
use isometer_core::hunk::{HunkContent, HunkId, Settings};
use std::collections::BTreeMap;

pub fn weld<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    id: HunkId,
    stores: &mut BTreeMap<SiteId, SiteStore<u8>>,
    tables: &mut BTreeMap<SiteId, HunkTable>,
    retain: usize,
) -> Result<(Edit, HunkContent)> {
    let table = tables.get(&site).ok_or("a site with no hunks")?;
    let hunk = table
        .get(a, site, id)?
        .ok_or("a hunk the site does not hold")?;
    let content = table
        .content(a, hunk.content)
        .ok_or("a hunk whose content its site does not hold")?
        .clone();
    let stamp = super::footprint(&hunk).ok_or("only a resting hunk welds")?;
    let cells = store::cells_holding(a, site, &stamp, Some(&content))?;
    store::put(a, stores, cells, retain)?;
    let table = tables.get_mut(&site).expect("read above");
    table.remove(a, site, id)?;
    Ok((stamp, content))
}

pub fn is_rubble(content: &HunkContent, settings: &Settings) -> bool {
    content.solid().count() < settings.rubble_under as usize
}

pub fn over_cap<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    table: &HunkTable,
    settings: &Settings,
) -> Result<Vec<HunkId>> {
    let mut rubble: Vec<(usize, HunkId)> = table
        .all(a, site)?
        .into_values()
        .filter_map(|h| {
            let c = table.content(a, h.content)?;
            is_rubble(c, settings).then(|| (c.solid().count(), h.id))
        })
        .collect();
    let cap = settings.rubble_cap as usize;
    if rubble.len() <= cap {
        return Ok(Vec::new());
    }
    rubble.sort_unstable();
    let over = rubble.len() - cap;
    Ok(rubble.into_iter().take(over).map(|(_, id)| id).collect())
}
