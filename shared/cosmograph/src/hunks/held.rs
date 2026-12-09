// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Holding is custody (destructible volumes brief §8): a hunk whose origin
//! tag names an item is that item's geometry. Custody's relations say who
//! holds it; `Rest::Held` is that state read geometrically, set and cleared
//! only here. A held hunk has no footprint, and its bounds, taken
//! conservatively as whole cells, join its holder's body as a rigid part at
//! the custody provider's first mount, so what it carries blocks its path.

use crate::{Result, schema::*, simulation::Simulation};
use isometer_core::hunk::{BodyKey, Rest};
use isometer_core::{Attachment, BodyDocument, Part, PartId, Yaw};
use std::borrow::Cow;

impl Simulation {
    /// The part of `carrier` that holds `item`: the first mount of the
    /// provider whose relation links them.
    fn holding_part(&self, carrier: Id, item: Id) -> Option<PartId> {
        let catalogue = self.genesis.rules.item_custody.as_ref()?;
        catalogue
            .providers
            .values()
            .find(|p| {
                self.state
                    .relations
                    .iter()
                    .any(|r| r.kind == p.relation && r.subject == carrier && r.object == item)
            })
            .and_then(|p| p.mounts.iter().next())
            .map(|m| m.parent)
    }

    /// Sets each item hunk's rest from custody: held by its carrier at the
    /// holding part, or moving once dropped, to settle where physics puts
    /// it (the hunks plan's H7).
    pub(crate) fn hold_hunks(&mut self) -> Result<()> {
        let links = self.custody_links()?;
        let mut tables = self.state.hunks.clone();
        let mut changed = false;
        for table in tables.values_mut() {
            let mut touched = false;
            for hunk in table.hunks.values_mut() {
                let Some(item) = hunk.origin else { continue };
                let want = match links.get(&item) {
                    Some(carrier) => {
                        let part = self
                            .holding_part(*carrier, item)
                            .ok_or("a held hunk's custody names no mount")?;
                        let grip = match hunk.rest {
                            Rest::Held { grip, .. } => grip,
                            _ => [0; 3],
                        };
                        Rest::Held {
                            by: (BodyKey(*carrier), part),
                            grip,
                        }
                    },
                    None if matches!(hunk.rest, Rest::Held { .. }) => Rest::Moving,
                    None => continue,
                };
                if hunk.rest != want {
                    hunk.rest = want;
                    hunk.revision += 1;
                    touched = true;
                }
            }
            if touched {
                table.revision += 1;
                changed = true;
            }
        }
        if changed {
            if let Some(j) = self.journal.as_mut() {
                j.space(&self.state);
            }
            self.state.hunks = tables;
        }
        Ok(())
    }

    /// `id`'s body as its path checks read it: with each hunk it holds as a
    /// rigid part on the holding part, its bounds rounded out to whole
    /// cells and centred on the grip.
    pub(crate) fn walking_body(&self, id: Id) -> Option<Cow<'_, BodyDocument>> {
        let body = self.state.population.get(id)?.body.as_ref()?;
        let mut held = Vec::new();
        for table in self.state.hunks.values() {
            for hunk in table.hunks.values() {
                let Rest::Held {
                    by: (BodyKey(holder), part),
                    grip,
                } = hunk.rest
                else {
                    continue;
                };
                let Some(content) = table.contents.get(&hunk.content).map(|(c, _)| c) else {
                    continue;
                };
                if holder == id {
                    held.push((part, grip, content.size, hunk.content));
                }
            }
        }
        if held.is_empty() {
            return Some(Cow::Borrowed(body));
        }
        let mut out = body.clone();
        let mut next = out.parts.iter().map(|p| p.id.0).max().map_or(0, |n| n + 1);
        for (parent, grip, size, volume) in held {
            let half = size.map(|n| n.div_ceil(2).max(1) as i32);
            out.parts.push(Part {
                id: PartId(next),
                volume,
                half_extent: half,
                pivot: half,
                attachment: Some(Attachment {
                    parent,
                    offset: grip.map(|g| i32::try_from(g).unwrap_or(0)),
                    yaw: Yaw::Zero,
                }),
                origin: Some(id),
                severed: false,
                situs: None,
                shape: String::new(),
            });
            next += 1;
        }
        Some(Cow::Owned(out))
    }
}
