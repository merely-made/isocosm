use crate::{Result, schema::*};
use isometer_core::{Attachment, BodyDocument, VolumeRef, Yaw};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub parent: Option<PartId>,
    pub half_extent: [i32; 3],
    pub offset: [i32; 3],
    pub situs: Option<[u8; 3]>,
    pub shape: Key,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Body {
    pub doc: BodyDocument,
    pub parts: BTreeMap<PartId, Part>,
}

impl Body {
    pub fn of(parts: impl IntoIterator<Item = (Frame, Part)>) -> Result<Body> {
        let (frames, parts): (Vec<Frame>, Vec<Part>) = parts.into_iter().unzip();
        let doc = assemble(&frames)?;
        let parts = parts
            .into_iter()
            .zip(&frames)
            .enumerate()
            .map(|(i, (mut p, f))| {
                crate::mosaic::sync(&mut p, f.half_extent);
                (PartId(i as u32), p)
            })
            .collect();
        Ok(Body { doc, parts })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sketch {
    pub parent: Option<u32>,
    pub half_extent: [i32; 3],
    pub offset: [i32; 3],
    pub situs: Option<[u8; 3]>,
    pub shape: Key,
    pub severed: bool,
    pub part: Part,
}

impl Body {
    pub fn sketch(parts: impl IntoIterator<Item = (u32, Sketch)>) -> Body {
        let parts: BTreeMap<u32, Sketch> = parts.into_iter().collect();
        let len = parts.keys().next_back().map_or(0, |n| n + 1);
        let root = parts
            .iter()
            .find(|(_, s)| s.parent.is_none())
            .map_or(0, |(n, _)| *n);
        let mut doc = document(&Frame::default());
        doc.root = PartId(root);
        doc.parts.clear();
        let mut kept = BTreeMap::new();
        for n in 0..len {
            let s = parts.get(&n).cloned().unwrap_or(Sketch {
                severed: true,
                ..Default::default()
            });
            let at = s.parent.map(|p| Attachment {
                parent: PartId(p),
                offset: s.offset,
                yaw: Yaw::Zero,
            });
            doc.parts.push(isometer_core::Part {
                id: PartId(n),
                volume: UNDRAWN,
                half_extent: s.half_extent,
                pivot: s.half_extent,
                attachment: at,
                origin: None,
                severed: s.severed,
                situs: s.situs,
                shape: s.shape.clone(),
            });
            if parts.contains_key(&n) {
                let mut part = s.part;
                crate::mosaic::sync(&mut part, s.half_extent);
                kept.insert(PartId(n), part);
            }
        }
        Body { doc, parts: kept }
    }
}

const UNDRAWN: VolumeRef = VolumeRef([0; 32]);

pub fn document(root: &Frame) -> BodyDocument {
    let mut d = BodyDocument::new(UNDRAWN, root.half_extent);
    let part = &mut d.parts[0];
    part.situs = root.situs;
    part.shape = root.shape.clone();
    d
}

pub fn attach(d: &mut BodyDocument, f: &Frame) -> Result<PartId> {
    let parent = f.parent.ok_or("a second root")?;
    let at = Attachment {
        parent,
        offset: f.offset,
        yaw: Yaw::Zero,
    };
    let id = d
        .attach(UNDRAWN, f.half_extent, at, None)
        .map_err(|e| format!("{e:?}"))?;
    let part = &mut d.parts[id.0 as usize];
    part.situs = f.situs;
    part.shape = f.shape.clone();
    Ok(id)
}

pub fn assemble(frames: &[Frame]) -> Result<BodyDocument> {
    let (root, rest) = frames.split_first().ok_or("a body of no parts")?;
    let mut d = document(root);
    for f in rest {
        attach(&mut d, f)?;
    }
    Ok(d)
}

impl Entity {
    pub fn embody(&mut self, b: Body) {
        self.body = Some(b.doc);
        self.parts = b.parts.into_iter().map(|(id, p)| (id, p.into())).collect();
        crate::mosaic::ports::seed(self);
    }

    pub fn lay_out(&mut self) {
        let halves: Vec<(PartId, [i32; 3])> =
            self.parts.keys().map(|id| (*id, self.extent(*id))).collect();
        for (id, half) in halves {
            if let Some(p) = self.part_mut(&id) {
                crate::mosaic::sync(p, half);
            }
        }
    }

    pub fn geo(&self, id: PartId) -> Option<&isometer_core::Part> {
        self.body.as_ref()?.part(id)
    }

    pub fn extent(&self, id: PartId) -> [i32; 3] {
        self.geo(id).map_or([0; 3], |g| g.half_extent)
    }

    pub fn parent_of(&self, id: PartId) -> Option<PartId> {
        self.geo(id)?.attachment.map(|a| a.parent)
    }

    pub fn situs(&self, id: PartId) -> Option<[u8; 3]> {
        self.geo(id)?.situs
    }

    pub fn declared(&self, id: PartId) -> &str {
        self.geo(id).map_or("", |g| g.shape.as_str())
    }

    pub fn lives(&self, id: PartId) -> bool {
        match &self.body {
            Some(b) => b.is_living(id) && self.parts.contains_key(&id),
            None => self.parts.contains_key(&id),
        }
    }

    pub fn bodied(&self, id: PartId) -> bool {
        self.extent(id) != [0; 3]
    }

    pub fn living(&self) -> impl Iterator<Item = (PartId, &Part)> {
        self.parts
            .iter()
            .filter(|(id, _)| self.lives(**id))
            .map(|(id, p)| (*id, &**p))
    }

    pub fn sized(&self) -> Vec<(crate::anatomy::Half, Part)> {
        let dead = |id: PartId, p: &Part| {
            self.bodied(id) && p.functions.is_empty() && p.cells.values().all(|n| *n == 0)
        };
        let living = self.living().filter(|(id, p)| !dead(*id, p));
        living.map(|(id, p)| (self.extent(id), p.clone())).collect()
    }

    pub fn children_of(&self, id: PartId) -> Vec<PartId> {
        self.body
            .as_ref()
            .map(|b| {
                b.children(id)
                    .filter(|c| self.parts.contains_key(c))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn frame(&self, id: PartId) -> Frame {
        Frame {
            parent: self.parent_of(id),
            half_extent: self.extent(id),
            offset: self
                .geo(id)
                .and_then(|g| g.attachment)
                .map_or([0; 3], |a| a.offset),
            situs: self.situs(id),
            shape: self.declared(id).to_string(),
        }
    }

    pub fn add_part(&mut self, f: &Frame, mut p: Part) -> Result<PartId> {
        crate::mosaic::sync(&mut p, f.half_extent);
        let id = match (&mut self.body, f.parent) {
            (Some(d), _) => attach(d, f)?,
            (None, None) if self.parts.is_empty() => {
                self.body = Some(document(f));
                PartId(0)
            },
            (None, _) => return Err("a part with geometry on a body without".into()),
        };
        self.parts.insert(id, p.into());
        Ok(id)
    }

    pub fn take_part(&mut self, id: PartId) -> Option<(Frame, Part)> {
        let frame = self.frame(id);
        let part = std::sync::Arc::unwrap_or_clone(self.parts.remove(&id)?);
        if let Some(g) = self
            .body
            .as_mut()
            .and_then(|d| d.parts.get_mut(id.0 as usize))
        {
            g.severed = true;
            g.situs = None;
        }
        Some((frame, part))
    }
}
