// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! Splitting a hunk's remaining voxels into children (destructible volumes
//! brief §7.3 to §7.9): components by union-find under the world's
//! connectivity, the id-keeping rule, children cropped to their bounding
//! bricks with every voxel's world position kept, and a child over the size
//! cap divided on brick-aligned planes into pieces joined `Fixed`.
//!
//! Every answer is a function of the voxels alone: the order bricks are
//! visited in changes nothing, and new ids are taken from the site counter
//! in the canonical order of the components.

use super::HunkTable;
use crate::Result;
use isometer_core::guarded::div_round;
use isometer_core::hunk::{
    ActId, Anchor, Hunk, HunkContent, Joint, JointKind, MOTION_SCALE, Placement, Rest, Settings,
};
use std::collections::{BTreeMap, BTreeSet};

/// Cells a side of a content brick.
const SIDE: u32 = isometer_core::ground::BRICK as u32;

/// The offsets a split joins voxels across: faces (6), with edges (18), with
/// corners (26). Any other count reads as faces.
pub fn neighbours(connectivity: u8) -> Vec<[i64; 3]> {
    let mut out = Vec::new();
    for dy in -1..=1i64 {
        for dz in -1..=1i64 {
            for dx in -1..=1i64 {
                let n = dx.abs() + dy.abs() + dz.abs();
                let wanted = match connectivity {
                    26 => n >= 1,
                    18 => (1..=2).contains(&n),
                    _ => n == 1,
                };
                if wanted {
                    out.push([dx, dy, dz]);
                }
            }
        }
    }
    out
}

/// A voxel's place in house order: by `y`, then `z`, then `x`.
pub(crate) fn house(v: [u32; 3]) -> [u32; 3] {
    [v[1], v[2], v[0]]
}

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// The components of `content`'s solid voxels, union-find visiting its
/// bricks in `order` (indices into its brick grid). Each component's voxels
/// are in house order, and the components run by voxel count, largest
/// first, then by their first voxel in house order; neither depends on
/// `order`.
pub(crate) fn components_visiting(
    content: &HunkContent,
    connectivity: u8,
    order: &[usize],
) -> Vec<Vec<[u32; 3]>> {
    let g = content.grid();
    let mut voxels: Vec<[u32; 3]> = Vec::new();
    for &b in order {
        let (bx, rest) = (b as u32 % g[0], b as u32 / g[0]);
        let (bz, by) = (rest % g[2], rest / g[2]);
        for ly in 0..SIDE {
            for lz in 0..SIDE {
                for lx in 0..SIDE {
                    let v = [bx * SIDE + lx, by * SIDE + ly, bz * SIDE + lz];
                    if content.get(v) != isometer_core::ground::AIR {
                        voxels.push(v);
                    }
                }
            }
        }
    }
    let index: BTreeMap<[u32; 3], usize> =
        voxels.iter().enumerate().map(|(i, v)| (*v, i)).collect();
    let mut parent: Vec<usize> = (0..voxels.len()).collect();
    let steps = neighbours(connectivity);
    for (i, v) in voxels.iter().enumerate() {
        for d in &steps {
            let n = [0, 1, 2].map(|k| i64::from(v[k]) + d[k]);
            if n.iter().any(|c| *c < 0) {
                continue;
            }
            if let Some(&j) = index.get(&n.map(|c| c as u32)) {
                let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                if a != b {
                    parent[a.max(b)] = a.min(b);
                }
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<[u32; 3]>> = BTreeMap::new();
    for i in 0..voxels.len() {
        let root = find(&mut parent, i);
        groups.entry(root).or_default().push(voxels[i]);
    }
    let mut out: Vec<Vec<[u32; 3]>> = groups
        .into_values()
        .map(|mut c| {
            c.sort_unstable_by_key(|v| house(*v));
            c
        })
        .collect();
    out.sort_by(|a, b| {
        b.len()
            .cmp(&a.len())
            .then_with(|| house(a[0]).cmp(&house(b[0])))
    });
    out
}

/// [`components_visiting`] in the content's own brick order.
pub fn components(content: &HunkContent, connectivity: u8) -> Vec<Vec<[u32; 3]>> {
    let g = content.grid();
    let order: Vec<usize> = (0..(g[0] * g[1] * g[2]) as usize).collect();
    components_visiting(content, connectivity, &order)
}

/// `voxels` of `content` cropped to their bounding bricks: new content
/// holding only them, and its offset in `content`'s cells.
pub(crate) fn crop(content: &HunkContent, voxels: &[[u32; 3]]) -> (HunkContent, [u32; 3]) {
    let lo = [0, 1, 2].map(|k| voxels.iter().map(|v| v[k]).min().unwrap_or(0) / SIDE * SIDE);
    let hi = [0, 1, 2].map(|k| voxels.iter().map(|v| v[k] + 1).max().unwrap_or(1));
    let held: BTreeSet<[u32; 3]> = voxels.iter().copied().collect();
    let size = [0, 1, 2].map(|k| hi[k] - lo[k]);
    let cropped = HunkContent::from_fn(size, |v| {
        let at = [0, 1, 2].map(|k| v[k] + lo[k]);
        if held.contains(&at) {
            content.get(at)
        } else {
            isometer_core::ground::AIR
        }
    });
    (cropped, lo)
}

/// The mass-weighted centroid of `content`, local, at 1/`MOTION_SCALE` of a
/// voxel: each voxel's centre weighted by its material's `weight`, rounded
/// half away from zero. Content of no weight takes its voxel centroid.
pub fn centroid(content: &HunkContent, weight: &dyn Fn(u8) -> u64) -> [i64; 3] {
    let s = i128::from(MOTION_SCALE);
    let mut sum = [0i128; 3];
    let mut total: i128 = 0;
    let mut plain = [0i128; 3];
    let mut count: i128 = 0;
    for (v, m) in content.solid() {
        let w = i128::from(weight(m));
        for k in 0..3 {
            let c = i128::from(v[k]) * s + s / 2;
            sum[k] += w * c;
            plain[k] += c;
        }
        total += w;
        count += 1;
    }
    if total == 0 {
        if count == 0 {
            return [0; 3];
        }
        return plain.map(|c| div_round(c, count) as i64);
    }
    sum.map(|c| div_round(c, total) as i64)
}

/// A child's placement, keeping every voxel's world position:
/// `at' = at + R · (offset · S + pivot' − pivot)`. `None` past the range the
/// rotation keeps exact to a unit.
fn placed(parent: &Hunk, offset: [u32; 3], pivot: [i64; 3]) -> Option<Placement> {
    let local = [0, 1, 2].map(|k| i64::from(offset[k]) * MOTION_SCALE + pivot[k] - parent.pivot[k]);
    let turned = parent.placement.orientation.rotate(local)?;
    Some(Placement {
        at: [0, 1, 2].map(|k| parent.placement.at[k] + turned[k]),
        orientation: parent.placement.orientation,
    })
}

/// A hunk cut from another, with the offset of its content in the
/// other's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Child {
    pub hunk: Hunk,
    pub content: HunkContent,
    pub offset: [u32; 3],
}

/// What a split leaves: the children, the one keeping the parent's id
/// first when one does, and the joints that now hold them, the parent's
/// moved to their children and the size cap's new `Fixed` ones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub children: Vec<Child>,
    pub joints: Vec<Joint>,
}

/// Divides `remaining`, what is left of `parent`'s content, into children.
///
/// The component holding a voxel of `anchors` (the parent's joint anchors)
/// or `support` (the voxels resting on what holds it up) keeps the id;
/// else the largest, ties to the smallest first voxel in house order.
/// Others take ids from `table`'s counter in canonical order. The child
/// keeping the id keeps a resting state when it holds a support voxel, and
/// a held one when it holds the grip; every other child moves.
/// Children inherit the parent's cause, or take `act` when the parent
/// rested. Joints on the parent follow their anchor voxel; one whose voxel
/// is gone goes. A child over the size cap divides into pieces joined
/// `Fixed`. Content of no voxels leaves no child: the parent is tombstoned.
///
/// # Errors
///
/// The site counter has run out, or a child's placement leaves the range.
pub fn split(
    table: &mut HunkTable,
    parent: &Hunk,
    remaining: &HunkContent,
    anchors: &BTreeSet<[u32; 3]>,
    support: &BTreeSet<[u32; 3]>,
    settings: &Settings,
    weight: &dyn Fn(u8) -> u64,
    act: Option<ActId>,
) -> Result<Split> {
    let mut parts = components(remaining, settings.connectivity);
    let grip = match parent.rest {
        Rest::Held { grip, .. } => voxel(grip),
        _ => None,
    };
    let holds = |v: &[u32; 3]| anchors.contains(v) || support.contains(v) || grip == Some(*v);
    if let Some(i) = parts.iter().position(|c| c.iter().any(holds)) {
        let kept = parts.remove(i);
        parts.insert(0, kept);
    }
    let rested = matches!(parent.rest, Rest::Resting { .. });
    let cause = if rested {
        act.or(parent.cause)
    } else {
        parent.cause
    };
    let mut out = Split {
        children: Vec::new(),
        joints: Vec::new(),
    };
    for (i, voxels) in parts.iter().enumerate() {
        let id = if i == 0 { parent.id } else { table.allocate()? };
        let (content, offset) = crop(remaining, voxels);
        let pivot = centroid(&content, weight);
        let placement = placed(parent, offset, pivot).ok_or("a child placed past the range")?;
        let holds_rest = i == 0
            && voxels
                .iter()
                .any(|v| support.contains(v) || grip == Some(*v));
        let rest = match parent.rest {
            Rest::Held { by, grip } if holds_rest => Rest::Held {
                by,
                grip: [0, 1, 2].map(|k| grip[k] - i64::from(offset[k]) * MOTION_SCALE),
            },
            Rest::Resting { on } if holds_rest => Rest::Resting { on },
            _ => Rest::Moving,
        };
        let hunk = Hunk {
            id,
            content: content.volume_ref(),
            pivot,
            placement,
            rest,
            cause: if holds_rest { parent.cause } else { cause },
            origin: parent.origin,
            revision: if i == 0 { parent.revision + 1 } else { 0 },
        };
        out.children.push(Child {
            hunk,
            content,
            offset,
        });
    }
    for joint in table.joints.iter().filter(|j| j.touches(parent.id)) {
        if let Some(moved) = follow(joint, parent, &parts, &out.children) {
            out.joints.push(moved);
        }
    }
    let mut divided = Split {
        children: Vec::new(),
        joints: out.joints,
    };
    for child in out.children {
        let pieces = divide(table, child, settings, weight)?;
        divided.children.extend(pieces.children);
        divided.joints.extend(pieces.joints);
    }
    Ok(divided)
}

/// The voxel a local point at 1/`MOTION_SCALE` lies in.
pub(crate) fn voxel(p: [i64; 3]) -> Option<[u32; 3]> {
    let v = p.map(|c| c.div_euclid(MOTION_SCALE));
    v.iter()
        .all(|c| (0..i64::from(u32::MAX)).contains(c))
        .then(|| v.map(|c| c as u32))
}

/// A joint on `parent` moved to the child holding its anchor voxel, its
/// anchor shifted by the child's offset; `None` when that voxel is gone.
fn follow(
    joint: &Joint,
    parent: &Hunk,
    parts: &[Vec<[u32; 3]>],
    children: &[Child],
) -> Option<Joint> {
    let end = |a: Anchor| -> Option<Anchor> {
        match a {
            Anchor::Hunk(id, p) if id == parent.id => {
                let v = voxel(p)?;
                let i = parts
                    .iter()
                    .position(|c| c.binary_search_by_key(&house(v), |w| house(*w)).is_ok())?;
                let child = &children[i];
                let shift = child.offset.map(|o| i64::from(o) * MOTION_SCALE);
                Some(Anchor::Hunk(
                    child.hunk.id,
                    [0, 1, 2].map(|k| p[k] - shift[k]),
                ))
            },
            other => Some(other),
        }
    };
    Some(Joint {
        a: end(joint.a)?,
        b: end(joint.b)?,
        kind: joint.kind,
    })
}

/// `child` divided on brick-aligned planes into pieces within the size cap,
/// each piece's components a hunk, face-adjacent hunks across a plane
/// joined `Fixed` at the first touching voxel pair in house order. A child
/// within the cap is returned whole.
///
/// # Errors
///
/// The site counter has run out, or a piece's placement leaves the range.
pub fn divide(
    table: &mut HunkTable,
    child: Child,
    settings: &Settings,
    weight: &dyn Fn(u8) -> u64,
) -> Result<Split> {
    let cap = settings.size_cap.max(1);
    if child.content.size.iter().all(|s| *s <= cap) {
        return Ok(Split {
            children: vec![child],
            joints: Vec::new(),
        });
    }
    let piece = if cap >= SIDE { cap / SIDE * SIDE } else { cap };
    let cell = |v: [u32; 3]| v.map(|c| c / piece);
    let mut by_piece: BTreeMap<[u32; 3], Vec<[u32; 3]>> = BTreeMap::new();
    for (v, _) in child.content.solid() {
        by_piece.entry(house(cell(v))).or_default().push(v);
    }
    let base = child.hunk.clone();
    let mut pieces: Vec<(Vec<[u32; 3]>, Child)> = Vec::new();
    let mut first = true;
    for voxels in by_piece.into_values() {
        let (part, _) = crop(&child.content, &voxels);
        let offset0 =
            [0, 1, 2].map(|k| voxels.iter().map(|v| v[k]).min().unwrap_or(0) / SIDE * SIDE);
        for comp in components(&part, settings.connectivity) {
            let comp: Vec<[u32; 3]> = comp
                .iter()
                .map(|v| [0, 1, 2].map(|k| v[k] + offset0[k]))
                .collect();
            let (content, offset) = crop(&child.content, &comp);
            let pivot = centroid(&content, weight);
            let placement = placed(&base, offset, pivot).ok_or("a piece placed past the range")?;
            let id = if first { base.id } else { table.allocate()? };
            let hunk = Hunk {
                id,
                content: content.volume_ref(),
                pivot,
                placement,
                rest: match base.rest {
                    Rest::Held { .. } if !first => Rest::Moving,
                    rest => rest,
                },
                cause: base.cause,
                origin: base.origin,
                revision: if first { base.revision } else { 0 },
            };
            first = false;
            let offset = [0, 1, 2].map(|k| offset[k] + child.offset[k]);
            pieces.push((
                comp,
                Child {
                    hunk,
                    content,
                    offset,
                },
            ));
        }
    }
    let owner: BTreeMap<[u32; 3], usize> = pieces
        .iter()
        .enumerate()
        .flat_map(|(i, (voxels, _))| voxels.iter().map(move |v| (house(*v), i)))
        .collect();
    let mut joints = Vec::new();
    let mut joined = BTreeSet::new();
    for (key, &i) in &owner {
        let v = [key[2], key[0], key[1]];
        for k in 0..3 {
            let mut n = v;
            n[k] += 1;
            if let Some(&j) = owner.get(&house(n))
                && j != i
                && cell(v) != cell(n)
                && joined.insert((i.min(j), i.max(j)))
            {
                // A voxel's centre in a piece's own frame: its cell in the
                // child less the piece's offset in the child.
                let local = |c: &Child, at: [u32; 3]| {
                    [0, 1, 2].map(|k| {
                        let cell = i64::from(at[k]) - i64::from(c.offset[k] - child.offset[k]);
                        cell * MOTION_SCALE + MOTION_SCALE / 2
                    })
                };
                joints.push(Joint {
                    a: Anchor::Hunk(pieces[i].1.hunk.id, local(&pieces[i].1, v)),
                    b: Anchor::Hunk(pieces[j].1.hunk.id, local(&pieces[j].1, n)),
                    kind: JointKind::Fixed,
                });
            }
        }
    }
    Ok(Split {
        children: pieces.into_iter().map(|(_, c)| c).collect(),
        joints,
    })
}
