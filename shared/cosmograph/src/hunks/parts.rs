use crate::{Result, schema::*, simulation::Simulation, spatial::embodiment::Box3, terrain::View};
use isometer_core::form::FormPart;
use isometer_core::hunk::{
    self as h, Anchor, CubeRotation, Hunk, HunkId, Joint, JointKind, MOTION_SCALE,
};
use isometer_core::hunk::{Orientation, Placement, Rest};
use isometer_space::hunks::HunkTable;
use std::collections::BTreeMap;

pub type Parts = BTreeMap<Id, BTreeMap<HunkId, (Id, PartId)>>;

pub const TISSUES: [&str; 3] = ["dead:litter", "dead:wood", "dead:carrion"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Laid {
    pub site: Id,
    pub parts: Vec<LaidPart>,
    pub joints: Vec<(PartId, PartId, [i64; 3])>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LaidPart {
    pub id: PartId,
    pub bounds: Box3,
    pub material: u8,
    pub form: FormPart,
    pub half: [i32; 3],
    pub turn: CubeRotation,
}

impl LaidPart {
    pub(crate) fn content(&self) -> h::HunkContent {
        let material = self.material;
        isometer_core::form::content(&self.form, self.half, &move |_, _| material)
    }

    pub(crate) fn centre(&self) -> [i64; 3] {
        let [lo, hi] = self.bounds;
        let turned = self.turn.apply(self.half.map(i64::from)).map(i64::abs);
        [0, 1, 2].map(|k| (lo[k] + hi[k] - 2 * turned[k]).div_euclid(2) + turned[k])
    }
}

fn class(e: &Entity, id: PartId) -> &'static str {
    match (e.kingdom.as_str(), crate::ecology::tough(e, id)) {
        ("kingdom:flora", true) => TISSUES[1],
        ("kingdom:flora", false) => TISSUES[0],
        _ => TISSUES[2],
    }
}

fn lies(sim: &Simulation, (fragment, part): (Id, PartId)) -> bool {
    let Some(e) = sim.state.population.get(fragment) else {
        return false;
    };
    let held = e
        .parts
        .get(&part)
        .is_some_and(|p| p.matter.values().any(|n| *n > 0));
    held && !(e.alive && sim.state.spatial_poses.contains_key(&fragment))
}

impl Simulation {
    pub(crate) fn laid(&self, entity: Id, e: &Entity, part: PartId) -> Option<Laid> {
        let tissues = &self.genesis.world.tissues;
        if tissues.is_empty() {
            return None;
        }
        let site = e.resident_site()?;
        let at = self
            .state
            .spatial_poses
            .get(&entity)
            .filter(|r| r.site == site)?;
        let doc = e.body.as_ref()?;
        let boxes = crate::spatial::embodiment::part_boxes(doc, &at.pose).ok()?;
        let subtree = doc.descendants(part);
        let ids: BTreeMap<PartId, PartId> = subtree
            .iter()
            .enumerate()
            .map(|(i, id)| (*id, PartId(i as u32)))
            .collect();
        let cap = i64::from(self.genesis.world.hunks.size_cap);
        let mut laid = Laid {
            site,
            parts: Vec::new(),
            joints: Vec::new(),
        };
        for old in &subtree {
            let Some([lo, hi]) = boxes.get(old).copied() else {
                continue;
            };
            let Some(material) = tissues.get(class(e, *old)) else {
                continue;
            };
            let (Some(form), Some(yaw)) = (self.part_form(e, *old), doc.world_yaw(*old)) else {
                continue;
            };
            if (0..3)
                .any(|k| 2 * i64::from(form.half[k]) > cap || form.half[k] <= 0 || hi[k] <= lo[k])
            {
                continue;
            }
            laid.parts.push(LaidPart {
                id: ids[old],
                bounds: [lo, hi],
                material: *material,
                form: form.express(),
                half: form.half,
                turn: CubeRotation::from_yaw(at.pose.yaw.compose(yaw)),
            });
        }
        for old in subtree.iter().filter(|id| **id != part) {
            let Some(parent) = doc
                .part(*old)
                .and_then(|p| p.attachment.as_ref())
                .map(|a| a.parent)
            else {
                continue;
            };
            let Some(pivot) = doc.world_pivot(*old) else {
                continue;
            };
            let Ok(turned) = crate::spatial::rotate_offset(at.pose.yaw, pivot.map(i64::from))
            else {
                continue;
            };
            let point = [0, 1, 2].map(|k| (at.pose.at[k] + turned[k]) * MOTION_SCALE);
            laid.joints.push((ids[&parent], ids[old], point));
        }
        Some(laid)
    }

    pub(crate) fn lay(&mut self, fragment: Id, laid: &Laid) -> Result<()> {
        if laid.parts.is_empty() {
            return Ok(());
        }
        let materials = &self.genesis.world.materials;
        let weight = |m: u8| {
            materials
                .get(usize::from(m))
                .and_then(|x| x.density)
                .unwrap_or(1)
        };
        let mut tables = self.state.hunks.clone();
        let mut links = self.state.parts.clone();
        {
            let a = View::over(&self.genesis, &self.state.sites)?;
            let table: &mut HunkTable = tables.entry(laid.site).or_default();
            let mut put: BTreeMap<PartId, (HunkId, [i64; 3], &LaidPart)> = BTreeMap::new();
            for part in &laid.parts {
                let content = part.content();
                if content.solid().next().is_none() {
                    continue;
                }
                let pivot = isometer_space::hunks::centroid(&content, &weight);
                let centre = part.centre().map(|c| c * MOTION_SCALE);
                let own = part.half.map(|v| i64::from(v) * MOTION_SCALE);
                let off = part.turn.apply([0, 1, 2].map(|k| pivot[k] - own[k]));
                let id = table.allocate()?;
                let hunk = Hunk {
                    id,
                    content: content.volume_ref(),
                    pivot,
                    placement: Placement {
                        at: [0, 1, 2].map(|k| centre[k] + off[k]),
                        orientation: Orientation::Cube(part.turn),
                    },
                    rest: Rest::Moving,
                    cause: None,
                    origin: Some(fragment),
                    revision: 0,
                };
                table.put(&a, laid.site, hunk, content)?;
                links
                    .entry(laid.site)
                    .or_default()
                    .insert(id, (fragment, part.id));
                put.insert(part.id, (id, centre, part));
            }
            for (parent, child, point) in &laid.joints {
                let (Some(p), Some(c)) = (put.get(parent), put.get(child)) else {
                    continue;
                };
                let local = |(id, centre, part): &(HunkId, [i64; 3], &LaidPart)| {
                    let own = part.half.map(|v| i64::from(v) * MOTION_SCALE);
                    let back = part
                        .turn
                        .inverse()
                        .apply([0, 1, 2].map(|k| point[k] - centre[k]));
                    Anchor::Hunk(
                        *id,
                        [0, 1, 2].map(|k| (own[k] + back[k]).clamp(0, 2 * own[k])),
                    )
                };
                table.joints.push(Joint {
                    a: local(p),
                    b: local(c),
                    kind: JointKind::Ball,
                });
            }
        }
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        self.state.hunks = tables;
        self.state.parts = links;
        Ok(())
    }

    pub(crate) fn unlay_parts(&mut self) -> Result<()> {
        let gone: Vec<(Id, HunkId)> = self
            .state
            .parts
            .iter()
            .flat_map(|(site, links)| links.iter().map(move |(id, link)| (*site, *id, *link)))
            .filter(|(_, _, link)| !lies(self, *link))
            .map(|(site, id, _)| (site, id))
            .collect();
        if gone.is_empty() {
            return Ok(());
        }
        let mut tables = self.state.hunks.clone();
        let mut links = self.state.parts.clone();
        {
            let a = View::over(&self.genesis, &self.state.sites)?;
            for (site, id) in &gone {
                let table = tables
                    .get_mut(site)
                    .ok_or("a severed part's site holds no hunks")?;
                if table.get(&a, *site, *id)?.is_some() {
                    table.remove(&a, *site, *id)?;
                }
                let held = links.get_mut(site).expect("listed above");
                held.remove(id);
                if held.is_empty() {
                    links.remove(site);
                }
            }
        }
        if let Some(j) = self.journal.as_mut() {
            j.space(&self.state);
        }
        tables.retain(|_, t| !(t.is_bare() && t.next == 0));
        self.state.hunks = tables;
        self.state.parts = links;
        Ok(())
    }
}

pub(crate) fn ledger(state: &crate::simulation::State, (fragment, part): (Id, PartId)) -> Ledger {
    state
        .population
        .get(fragment)
        .and_then(|e| e.parts.get(&part))
        .map(|p| p.matter.clone())
        .unwrap_or_default()
}
