// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Resolve against native occupancy before a strike removes any cover.

use super::*;
use cosmograph::hunks::SectionGrid;
use isocosm_core::lattice::Lattice;
use isocosm_system::{
    lattice::Edition,
    world_effects::{Scale, WorldRecords},
};
use isometer_space::{Atlas, Edit, Op, Shape};

type Point = [i64; 3];

pub(super) struct Site {
    pub id: u64,
    pub records: WorldRecords,
    pub edition: Edition,
    pub lattice: Lattice,
    pub from: Point,
    pub grid: SectionGrid,
    pub scale: Scale,
    side: i64,
}

pub(super) fn cell(min: Point) -> Result<Shape, String> {
    let mut max = min;
    for axis in &mut max {
        *axis = axis.checked_add(1).ok_or("target cell overflows")?;
    }
    Ok(Shape::Box { min, max })
}

impl Site {
    pub(super) fn new(
        session: &Session,
        sections: &BTreeMap<String, Vec<u8>>,
        state: &State,
        actor: u64,
    ) -> Result<Self, String> {
        let (records, edition) = world::records(&pack_set(sections)?)?;
        if edition != Edition::Srd5e {
            return Err("this cast requires 5e".into());
        }
        let id = session
            .sim
            .state()
            .population
            .get(actor)
            .and_then(|b| b.resident_site())
            .ok_or("caster is not standing in a site")?;
        let side = i64::try_from(session.sim.atlas()?.footprint().side)
            .map_err(|_| "site is too large")?;
        let from = world::standing(session, id, frame::point(session, sections, actor)?)?;
        let lattice = world::lattice(state, session, id, edition);
        let grid = SectionGrid {
            origin: lattice.origin,
            cells_per_square: lattice.cells_per_square,
        };
        let scale = Scale {
            cells_per_square: lattice.cells_per_square,
            feet_per_square: edition.feet_per_square(),
        };
        Ok(Self {
            id,
            records,
            edition,
            lattice,
            from,
            grid,
            scale,
            side,
        })
    }

    fn inside(&self, p: Point) -> Result<(), String> {
        if !(0..self.side).contains(&p[0]) || !(0..self.side).contains(&p[2]) {
            return Err("target is outside the caster's site".into());
        }
        Ok(())
    }

    pub(super) fn creature(
        &self,
        session: &Session,
        sections: &BTreeMap<String, Vec<u8>>,
        target: u64,
    ) -> Result<Point, String> {
        if !session
            .sim
            .state()
            .population
            .get(target)
            .is_some_and(|b| b.alive && b.resident_site() == Some(self.id))
        {
            return Err("spell target must be alive and in the caster's site".into());
        }
        world::standing(session, self.id, frame::point(session, sections, target)?)
    }

    /// Use the edition's existing three-axis reach and straight section walk.
    /// A solid at the endpoint is a legal object, not its own obstruction.
    pub(super) fn check(&self, session: &Session, to: Point, feet: u32) -> Result<(), String> {
        self.inside(to)?;
        let reach = u64::from(feet) * u64::from(self.scale.cells_per_square)
            / u64::from(self.scale.feet_per_square);
        if (0..3).any(|k| self.from[k].abs_diff(to[k]) > reach) {
            return Err(format!("spell target is beyond {feet} feet"));
        }
        if !self.clear(session, self.from, to)? {
            return Err("native terrain blocks the spell".into());
        }
        Ok(())
    }

    fn clear(&self, session: &Session, from: Point, to: Point) -> Result<bool, String> {
        let grid = SectionGrid {
            origin: [0; 3],
            cells_per_square: 1,
        };
        for p in world::walk(from, to) {
            if !session
                .sim
                .sections_in(self.id, grid, &cell(p)?)?
                .is_empty()
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// A calibrated square must fit the native edit bounds. Check this
    /// before walking a user-supplied vertical distance in that scale.
    pub(super) fn check_section(
        &self,
        session: &Session,
        at: Point,
        feet: u32,
    ) -> Result<(), String> {
        world::check_grid(self.grid, self.side as u64)?;
        self.check(session, at, feet)
    }

    /// Resolve AC from the same entire section the hit will damage. Only the
    /// selected material determines ignition. Held and moving items cannot
    /// be selected through a ground cell: sections_in returns settled solids.
    pub(super) fn object(&self, session: &Session, at: Point) -> Result<(i64, bool), String> {
        self.check_section(session, at, 120)?;
        let found = session.sim.sections_in(self.id, self.grid, &cell(at)?)?;
        let [object] = found.as_slice() else {
            return Err("select one settled object section".into());
        };
        let materials = &session.sim.genesis().world.materials;
        let key = |id: u8| {
            materials
                .get(usize::from(id))
                .map(|m| m.key.clone())
                .unwrap_or_default()
        };
        let stats = self
            .records
            .sections
            .stats(object, self.scale, key)
            .ok_or("no object statistics")?;
        let hit = object
            .cells
            .iter()
            .find(|(p, _)| *p == at)
            .ok_or("no object at the selected cell")?;
        let burns = materials
            .get(usize::from(hit.1))
            .is_some_and(|m| m.burn.is_some());
        Ok((i64::from(stats.ac), burns))
    }

    /// The pack stands a sphere at a grid corner. Use the actual centre for
    /// range and cover, not merely the user's cell somewhere in its square.
    pub(super) fn centre(&self, session: &Session, shape: &Shape) -> Result<Point, String> {
        let Shape::Sphere { centre, .. } = shape else {
            return Err("Shatter requires a sphere".into());
        };
        Edit {
            op: Op::Carve,
            shape: shape.clone(),
        }
        .check(&session.sim.atlas()?)?;
        self.check(session, *centre, 60)?;
        Ok(*centre)
    }

    /// BTreeMap order fixes which save receives each die. A body outside
    /// the edition, absent from this site or unplaced has no attackable
    /// edition position. Never use the rules map's placeholder coordinates.
    pub(super) fn affected(
        &self,
        session: &Session,
        sections: &BTreeMap<String, Vec<u8>>,
        map: &MapDocument,
        shape: &Shape,
        centre: Point,
    ) -> Result<Vec<TokenId>, String> {
        let mut victims = Vec::new();
        let game = crate::native::GameBindings::decode(
            sections.get(crate::MODE).map_or(&[], Vec::as_slice),
        )?;
        for &id in map.sheets.keys() {
            let subject = u64::from(id.0);
            if !session
                .sim
                .state()
                .population
                .get(subject)
                .is_some_and(|b| b.alive && b.resident_site() == Some(self.id))
            {
                continue;
            }
            if !session.sim.state().spatial_poses.contains_key(&subject)
                && !game
                    .positions()
                    .values()
                    .any(|position| position.entity == subject)
            {
                continue;
            }
            let at = self.creature(session, sections, subject)?;
            if shape.holds(None, at) && self.clear(session, centre, at)? {
                victims.push(id);
            }
        }
        Ok(victims)
    }
}
