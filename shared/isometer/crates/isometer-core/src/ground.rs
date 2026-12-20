use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const BRICK: i32 = 8;
pub const SURFACE_BAND: i32 = 24;

pub const AIR: u8 = 0;
pub const ROCK: u8 = 2;
pub const SOIL: u8 = 3;

pub const MAX_MATERIAL: u8 = 63;

pub fn soil_over_rock(_x: i32, _z: i32, depth: i32) -> u8 {
    if depth < 2 { SOIL } else { ROCK }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ground {
    extent: i32,
    pub sea_level: i32,
    bricks: BTreeMap<[i16; 3], Brick>,
    revision: u64,
    #[serde(skip)]
    dirty: BTreeSet<[i16; 3]>,
}

impl PartialEq for Ground {
    fn eq(&self, other: &Self) -> bool {
        self.extent == other.extent
            && self.sea_level == other.sea_level
            && self.bricks == other.bricks
            && self.revision == other.revision
    }
}

impl Eq for Ground {}

fn brick_of(at: [i32; 3]) -> [i16; 3] {
    [
        at[0].div_euclid(BRICK) as i16,
        at[1].div_euclid(BRICK) as i16,
        at[2].div_euclid(BRICK) as i16,
    ]
}

fn local_of(at: [i32; 3]) -> [i32; 3] {
    [
        at[0].rem_euclid(BRICK),
        at[1].rem_euclid(BRICK),
        at[2].rem_euclid(BRICK),
    ]
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cavity {
    pub rooms: Vec<([i32; 3], i32)>,
    pub route: Vec<[i32; 3]>,
}

pub trait Terrain {
    fn sea_level(&self, extent: i32) -> i32;

    fn surface(&self, extent: i32, x: i32, z: i32) -> i32;

    fn cavities(&self, extent: i32) -> Vec<Cavity> {
        let _ = extent;
        Vec::new()
    }
}

impl Ground {
    pub fn empty(extent: i32, sea_level: i32) -> Self {
        Self { extent, sea_level, ..Self::default() }
    }
    pub fn grow<T: Terrain + ?Sized>(terrain: &T, extent: i32) -> Self {
        Self::grow_with(terrain, extent, soil_over_rock)
    }

    pub fn grow_with<T: Terrain + ?Sized>(
        terrain: &T,
        extent: i32,
        material: impl Fn(i32, i32, i32) -> u8,
    ) -> Self {
        let mut ground = Self {
            extent,
            sea_level: terrain.sea_level(extent),
            bricks: BTreeMap::new(),
            revision: 0,
            dirty: BTreeSet::new(),
        };

        ground.fill_columns(terrain, &material);

        for cavity in terrain.cavities(extent) {
            for (centre, radius) in &cavity.rooms {
                ground.hollow(*centre, *radius);
            }
            ground.carve_route(&cavity.route);
        }

        ground.dirty.clear();
        ground.revision = 0;
        ground
    }

    fn place(&mut self, at: [i32; 3], material: u8) {
        let key = brick_of(at);
        self.bricks
            .entry(key)
            .or_insert_with(Brick::empty)
            .set(local_of(at), material);
        self.dirty.insert(key);
    }

    fn make_stance(&mut self, at: [i32; 3]) {
        let floor = [at[0], at[1] - 1, at[2]];
        if !self.solid(floor) {
            self.place(floor, SOIL);
        }
        for dy in 0..2 {
            let air = [at[0], at[1] + dy, at[2]];
            if self.solid(air) {
                self.place(air, AIR);
            }
        }
    }

    pub fn author_walker_stance(
        &mut self,
        at: [i32; 3],
        radius: i32,
        height: i32,
        support_offset: [i32; 2],
    ) {
        let radius = radius.max(0);
        debug_assert!(support_offset[0].abs() <= radius);
        debug_assert!(support_offset[1].abs() <= radius);
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                for dy in 0..height.max(1) {
                    let air = [at[0] + dx, at[1] + dy, at[2] + dz];
                    if self.solid(air) {
                        self.place(air, AIR);
                    }
                }
            }
        }
        self.place(
            [
                at[0] + support_offset[0],
                at[1] - 1,
                at[2] + support_offset[1],
            ],
            SOIL,
        );
    }

    fn carve_route(&mut self, route: &[[i32; 3]]) {
        if route.is_empty() {
            return;
        }
        for at in route {
            self.make_stance(*at);
        }
        let inside = *route.last().expect("a non-empty route has an end");
        let roof = [inside[0], inside[1] + 2, inside[2]];
        if !self.solid(roof) {
            self.place(roof, ROCK);
        }
    }

    fn hollow(&mut self, centre: [i32; 3], radius: i32) {
        for dy in -radius..=radius {
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    let at = [centre[0] + dx, centre[1] + dy, centre[2] + dz];
                    if at[1] < 1 {
                        continue;
                    }
                    if self.solid(at) {
                        self.place(at, AIR);
                    }
                }
            }
        }
    }

    pub fn extent(&self) -> i32 {
        self.extent
    }

    pub fn solid(&self, at: [i32; 3]) -> bool {
        if at[1] < 0 {
            return true;
        }
        self.bricks
            .get(&brick_of(at))
            .map(|brick| brick.get(local_of(at)) != AIR)
            .unwrap_or(false)
    }

    pub fn stands(&self, at: [i32; 3], height: i32) -> bool {
        self.solid([at[0], at[1] - 1, at[2]])
            && (0..height.max(1)).all(|dy| !self.solid([at[0], at[1] + dy, at[2]]))
    }

    pub fn sees(&self, from: [i32; 3], to: [i32; 3]) -> bool {
        let delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let strides = 2 * delta.iter().map(|d| d.abs()).max().unwrap_or(0);
        let mut last = from;
        for stride in 1..strides {
            let at = [
                from[0] + (delta[0] * stride).div_euclid(strides.max(1)),
                from[1] + (delta[1] * stride).div_euclid(strides.max(1)),
                from[2] + (delta[2] * stride).div_euclid(strides.max(1)),
            ];
            if at == last || at == to {
                continue;
            }
            last = at;
            if self.solid(at) {
                return false;
            }
        }
        true
    }

    pub fn carve(&mut self, at: [i32; 3], radius: i32) -> u32 {
        let before = self.dirty.clone();
        let mut removed = 0;
        for dy in -radius..=radius {
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    let voxel = [at[0] + dx, at[1] + dy, at[2] + dz];
                    if voxel[1] >= 1 && self.solid(voxel) {
                        self.place(voxel, AIR);
                        removed += 1;
                    }
                }
            }
        }
        if removed > 0 {
            self.revision += 1;
        } else {
            self.dirty = before;
        }
        removed
    }

    pub fn material(&self, at: [i32; 3]) -> Option<u8> {
        if at[1] < 0 {
            return None;
        }
        let brick = self.bricks.get(&brick_of(at));
        Some(brick.map_or(AIR, |b| b.get(local_of(at))))
    }

    pub fn write(&mut self, voxels: impl IntoIterator<Item = ([i32; 3], u8)>) -> Result<u32, [i32; 3]> {
        let voxels: Vec<_> = voxels.into_iter().collect();
        if let Some((at, _)) = voxels.iter().find(|(at, _)| at[1] < 0) {
            return Err(*at);
        }
        let mut changed = 0;
        for (at, material) in voxels {
            debug_assert!(material <= MAX_MATERIAL, "material {material} past the palette bound");
            let material = material.min(MAX_MATERIAL);
            if self.material(at) != Some(material) {
                self.place(at, material);
                changed += 1;
            }
        }
        if changed > 0 {
            self.revision += 1;
        }
        Ok(changed)
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn drain_dirty(&mut self) -> Vec<[i16; 3]> {
        std::mem::take(&mut self.dirty).into_iter().collect()
    }

    pub fn brick_count(&self) -> usize {
        self.bricks.len()
    }

    pub fn brick_materials(&self, key: [i16; 3]) -> Option<(&Brick, [i32; 3])> {
        self.bricks.get(&key).map(|brick| {
            (
                brick,
                [
                    key[0] as i32 * BRICK,
                    key[1] as i32 * BRICK,
                    key[2] as i32 * BRICK,
                ],
            )
        })
    }

    pub fn keys(&self) -> impl Iterator<Item = [i16; 3]> + '_ {
        self.bricks.keys().copied()
    }

    pub fn surface(&self, x: i32, z: i32) -> Option<i32> {
        let bx = i16::try_from(x.div_euclid(BRICK)).ok()?;
        let bz = i16::try_from(z.div_euclid(BRICK)).ok()?;
        let lx = x.rem_euclid(BRICK);
        let lz = z.rem_euclid(BRICK);
        self.bricks
            .range([bx, 0, i16::MIN]..=[bx, i16::MAX, i16::MAX])
            .rev()
            .filter(|(key, _)| key[2] == bz)
            .find_map(|(key, brick)| {
                (0..BRICK)
                    .rev()
                    .find(|y| brick.get([lx, *y, lz]) != AIR)
                    .map(|y| i32::from(key[1]) * BRICK + y)
            })
    }
}

mod brick;
mod columns;
mod fill;

pub use brick::Brick;

#[cfg(test)]
mod material_tests;

#[cfg(test)]
mod surface_tests;

#[cfg(test)]
mod tests {
    use super::*;

    struct Flat {
        height: i32,
        cavity: Option<Cavity>,
    }

    impl Terrain for Flat {
        fn sea_level(&self, _extent: i32) -> i32 {
            1
        }

        fn surface(&self, _extent: i32, _x: i32, _z: i32) -> i32 {
            self.height
        }

        fn cavities(&self, _extent: i32) -> Vec<Cavity> {
            self.cavity.clone().into_iter().collect()
        }
    }

    fn plain() -> Ground {
        Ground::grow(
            &Flat {
                height: 6,
                cavity: None,
            },
            8,
        )
    }

    #[test]
    fn a_grown_plain_is_solid_to_its_surface_and_air_above() {
        let ground = plain();
        assert_eq!(ground.extent(), 8);
        assert_eq!(ground.sea_level, 1);
        assert!(ground.solid([0, 6, 0]));
        assert!(!ground.solid([0, 7, 0]));
        assert_eq!(ground.surface(0, 0), Some(6));
        assert!(ground.stands([0, 7, 0], 2));
    }

    #[test]
    fn growth_is_a_starting_fact_rather_than_an_edit() {
        let mut ground = plain();
        assert_eq!(ground.revision(), 0);
        assert!(ground.drain_dirty().is_empty());
    }

    #[test]
    fn a_cavity_is_hollowed_then_roofed_at_the_inner_end() {
        let ground = Ground::grow(
            &Flat {
                height: 6,
                cavity: Some(Cavity {
                    rooms: vec![([5, 3, 0], 1)],
                    route: vec![[0, 7, 0], [1, 6, 0], [2, 5, 0], [3, 4, 0]],
                }),
            },
            8,
        );
        assert!(!ground.solid([5, 3, 0]), "the room is a void");
        assert!(ground.solid([3, 6, 0]), "and it is roofed");
        for at in [[0, 7, 0], [1, 6, 0], [2, 5, 0], [3, 4, 0]] {
            assert!(ground.stands(at, 2), "the route at {at:?} is walkable");
        }
    }

    #[test]
    fn a_carve_is_a_revision_and_a_dirty_brick() {
        let mut ground = plain();
        let removed = ground.carve([0, 6, 0], 1);
        assert!(removed > 0);
        assert_eq!(ground.revision(), 1);
        assert!(!ground.drain_dirty().is_empty());
        assert_eq!(ground.carve([0, 40, 0], 1), 0);
        assert_eq!(ground.revision(), 1);
    }

    #[test]
    fn draining_projection_dirt_does_not_change_the_bytes() {
        let mut ground = plain();
        ground.carve([0, 6, 0], 1);
        let before = crate::snapshot::encode(&ground).unwrap();
        ground.drain_dirty();
        assert_eq!(crate::snapshot::encode(&ground).unwrap(), before);
    }

    #[test]
    fn the_same_terrain_raises_the_same_ground() {
        let a = crate::snapshot::encode(&plain()).unwrap();
        assert_eq!(crate::snapshot::encode(&plain()).unwrap(), a);
        assert_eq!(
            crate::snapshot::decode::<Ground>(&a).unwrap().brick_count(),
            plain().brick_count()
        );
    }
}
