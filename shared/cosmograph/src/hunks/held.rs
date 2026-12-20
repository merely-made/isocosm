use crate::{Result, schema::*, simulation::Simulation};
use isometer_core::hunk::{BodyKey, Rest};
use isometer_core::{Attachment, BodyDocument, Part, PartId, Yaw};
use std::borrow::Cow;

impl Simulation {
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
