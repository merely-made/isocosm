// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What an act reaches and what its preview saw, against which its
//! commit is admitted.

use super::*;

/// The cells an act reaches, by site: what its preview read and what its
/// commit is admitted against.
pub type Reach = BTreeMap<SiteId, BTreeSet<[i64; 3]>>;

/// The cells `edit`, made in `site`, reaches in each site's frame.
///
/// # Errors
///
/// An edit by content whose content is not given.
pub fn reach_edit<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    edit: &Edit,
    held: Option<&HunkContent>,
) -> Result<Reach> {
    Ok(store::cells_holding(a, site, edit, held)?
        .into_iter()
        .map(|(s, cells)| (s, cells.into_keys().collect()))
        .collect())
}

/// The cells `act` reaches: a lift's shape, a welded hunk's footprint, and
/// an arranged or spawned hunk's footprint where it is put.
///
/// # Errors
///
/// No such hunk, or its content is not held.
pub fn reach<A: Atlas + ?Sized>(
    a: &A,
    site: SiteId,
    act: &TableAct,
    tables: &BTreeMap<SiteId, HunkTable>,
) -> Result<Reach> {
    let none = HunkTable::default();
    let table = tables.get(&site).unwrap_or(&none);
    let at_rest = |content: &HunkContent, rotation: CubeRotation, at: [i64; 3]| {
        let edit = Edit {
            op: Op::Stamp,
            shape: Shape::Content {
                content: content.volume_ref(),
                at,
                rotation,
                flipped: false,
            },
        };
        reach_edit(a, site, &edit, Some(content))
    };
    match act {
        TableAct::Brush { edit, content, .. } => {
            let held = match content {
                Some(c) => Some(c.clone()),
                None => match &edit.shape {
                    Shape::Content { content, .. } => tables
                        .values()
                        .find_map(|t| t.content(a, *content))
                        .cloned(),
                    _ => None,
                },
            };
            reach_edit(a, site, edit, held.as_ref())
        },
        TableAct::Lift { shape } => {
            let held = match shape {
                Shape::Content { content, .. } => tables
                    .values()
                    .find_map(|t| t.content(a, *content))
                    .cloned(),
                _ => None,
            };
            reach_edit(
                a,
                site,
                &Edit {
                    op: Op::Carve,
                    shape: shape.clone(),
                },
                held.as_ref(),
            )
        },
        TableAct::Weld { hunk } => {
            let h = table
                .get(a, site, *hunk)?
                .ok_or("a hunk the site does not hold")?;
            let content = table
                .content(a, h.content)
                .ok_or("a hunk with no content")?;
            match hunks::footprint(&h) {
                Some(edit) => reach_edit(a, site, &edit, Some(content)),
                None => Ok(Reach::new()),
            }
        },
        TableAct::Arrange { hunk, rotation, at } => {
            let h = table
                .get(a, site, *hunk)?
                .ok_or("a hunk the site does not hold")?;
            let content = table
                .content(a, h.content)
                .ok_or("a hunk with no content")?;
            at_rest(content, *rotation, *at)
        },
        TableAct::Spawn {
            content,
            rotation,
            at,
        } => at_rest(content, *rotation, *at),
        TableAct::Remove { .. } => Ok(Reach::new()),
    }
}

/// The resting hunks of each reached site whose footprint meets `reach`,
/// with their revisions.
fn met<A: Atlas + ?Sized>(
    a: &A,
    tables: &BTreeMap<SiteId, HunkTable>,
    reach: &Reach,
) -> Result<BTreeMap<SiteId, BTreeMap<HunkId, u64>>> {
    let mut out: BTreeMap<SiteId, BTreeMap<HunkId, u64>> = BTreeMap::new();
    for (site, cells) in reach {
        let Some(table) = tables.get(site) else {
            continue;
        };
        for h in table.all(a, *site)?.into_values() {
            let Some(content) = table.content(a, h.content) else {
                continue;
            };
            if h.footprint(content)
                .is_some_and(|f| f.iter().any(|(c, _)| cells.contains(c)))
            {
                out.entry(*site).or_default().insert(h.id, h.revision);
            }
        }
    }
    Ok(out)
}

impl Seen {
    /// What a preview over these stores and tables reads for an act that
    /// reaches `reach` and whose dry run gave `receipt`: each site's store
    /// revision, and the revision of each hunk it changes or takes and of
    /// each resting hunk it meets.
    ///
    /// # Errors
    ///
    /// The atlas cannot answer a site's hunks.
    pub fn of<A: Atlas + ?Sized>(
        a: &A,
        stores: &BTreeMap<SiteId, SiteStore<u8>>,
        tables: &BTreeMap<SiteId, HunkTable>,
        receipt: &Receipt,
        reach: &Reach,
    ) -> Result<Self> {
        let mut out = Self {
            stores: stores.iter().map(|(s, st)| (*s, st.revision())).collect(),
            hunks: met(a, tables, reach)?,
        };
        for (site, hunks) in &receipt.hunks {
            for (id, c) in hunks {
                if let Some((h, _)) = &c.before {
                    out.hunks.entry(*site).or_default().insert(*id, h.revision);
                }
            }
        }
        Ok(out)
    }

    /// Refuses, as stale, a commit reaching `reach` whose dry run over these
    /// stores and tables gave `receipt`, when a brick or hunk it reaches
    /// changed since this preview: a brick it reaches or writes changed
    /// after the seen store revision (or the log no longer says), a hunk it
    /// changes, takes or meets is not at the seen revision or was not seen,
    /// or a hunk the preview saw is gone or moved.
    ///
    /// # Errors
    ///
    /// The commit is stale, with what changed; or the atlas cannot answer.
    pub fn admit<A: Atlas + ?Sized>(
        &self,
        a: &A,
        stores: &BTreeMap<SiteId, SiteStore<u8>>,
        tables: &BTreeMap<SiteId, HunkTable>,
        receipt: &Receipt,
        reach: &Reach,
    ) -> Result<()> {
        let mut bricks: BTreeMap<SiteId, BTreeSet<[i64; 3]>> = reach
            .iter()
            .map(|(s, cells)| {
                (
                    *s,
                    cells
                        .iter()
                        .map(|c| c.map(|v| v.div_euclid(store::EDGE)))
                        .collect(),
                )
            })
            .collect();
        for (site, patches) in &receipt.patches {
            bricks
                .entry(*site)
                .or_default()
                .extend(patches.iter().map(|(c, _)| *c));
        }
        for (site, chunks) in &bricks {
            let Some(store) = stores.get(site) else {
                continue;
            };
            let since = self.stores.get(site).copied().unwrap_or(0);
            let changed = store
                .changes_since(since)
                .map_err(|_| "stale: the store moved past what the preview saw")?;
            if chunks.iter().any(|c| changed.contains(c)) {
                return Err("stale: a brick it touches changed since the preview".into());
            }
        }
        let mut now = met(a, tables, reach)?;
        for (site, hunks) in &receipt.hunks {
            for (id, c) in hunks {
                if let Some((h, _)) = &c.before {
                    now.entry(*site).or_default().insert(*id, h.revision);
                }
            }
        }
        for (site, hunks) in &now {
            for (id, revision) in hunks {
                if self.hunks.get(site).and_then(|s| s.get(id)) != Some(revision) {
                    return Err("stale: a hunk it touches changed since the preview".into());
                }
            }
        }
        let none = HunkTable::default();
        for (site, seen) in &self.hunks {
            let table = tables.get(site).unwrap_or(&none);
            for (id, revision) in seen {
                if table.get(a, *site, *id)?.map(|h| h.revision) != Some(*revision) {
                    return Err("stale: a hunk the preview saw is gone or moved".into());
                }
            }
        }
        Ok(())
    }
}
