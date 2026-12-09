// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! What the world's materials, fields and settings make of the cell grain:
//! the reference passes' rules, and what the sim reads beside them (each
//! material's burn and account, the conversions, the settings).

use crate::{Result, schema::*, simulation::Genesis};
use isometer_space::cells::CellRules;
use std::collections::BTreeMap;

/// How a material burns, by ids: the mass a tick, the mass it spends as
/// smoke before it is ash, and what it leaves and gives off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Burns {
    pub rate: u64,
    pub share: u64,
    pub ash: Option<u8>,
    pub smoke: Option<u8>,
}

/// The cell grain's rules for one world.
#[derive(Clone, Debug)]
pub(crate) struct Physics {
    pub cells: CellRules,
    /// The emitter channel that adds heat: the field naming `HEAT`.
    pub heat: Option<Key>,
    pub burns: Vec<Option<Burns>>,
    /// A material's account, where it has a density.
    pub accounts: Vec<Option<Key>>,
    /// What a full fluid cell meeting a material makes: (fluid, meets).
    pub meets: BTreeMap<(u8, u8), u8>,
    pub air: u8,
    /// Baseline water flows: held cells are the site's level (case 1316).
    pub held: bool,
    pub settle: u32,
    pub cap: u32,
    pub ceiling: i64,
}

fn id(materials: &[Material], key: &str) -> Result<u8> {
    materials
        .iter()
        .position(|m| m.key == key)
        .and_then(|i| u8::try_from(i).ok())
        .ok_or_else(|| format!("no material {key}").into())
}

impl Physics {
    /// The world's cell grain, or none when nothing flows or burns.
    pub(crate) fn of(g: &Genesis) -> Result<Option<Self>> {
        let materials = &g.world.materials;
        if !materials
            .iter()
            .any(|m| m.flow.is_some() || m.burn.is_some())
        {
            return Ok(None);
        }
        let water = id(materials, "world:water")?;
        let settings = &g.world.hunks;
        let mut cells = CellRules::inert(water);
        cells.cooling = settings.cooling;
        let mut burns = vec![None; 256];
        for (i, m) in materials.iter().enumerate() {
            if let (Some(flow), Some(d)) = (m.flow, m.density) {
                cells.full[i] = u32::try_from(d).map_err(|_| "a fluid denser than a cell holds")?;
                cells.gas[i] = flow.gas;
            }
            if let (Some(b), Some(d)) = (&m.burn, m.density) {
                cells.ignition[i] = Some(b.ignition);
                cells.burn_heat[i] = b.heat;
                let ash = b.ash.as_deref().map(|k| id(materials, k)).transpose()?;
                let left = ash
                    .and_then(|a| materials[usize::from(a)].density)
                    .unwrap_or(0);
                burns[i] = Some(Burns {
                    rate: b.rate,
                    share: d.saturating_sub(left),
                    ash,
                    smoke: b.smoke.as_deref().map(|k| id(materials, k)).transpose()?,
                });
            }
        }
        let mut meets = BTreeMap::new();
        for c in &g.world.conversions {
            meets.insert(
                (id(materials, &c.fluid)?, id(materials, &c.meets)?),
                id(materials, &c.makes)?,
            );
        }
        Ok(Some(Self {
            heat: g.world.fields.condition(HEAT).map(|c| c.key.clone()),
            held: cells.full[usize::from(water)] > 0,
            cells,
            burns,
            accounts: materials
                .iter()
                .map(|m| m.density.and(m.account.clone()))
                .collect(),
            meets,
            air: id(materials, "world:air")?,
            settle: settings.settle_ticks,
            cap: settings.active_cells,
            ceiling: i64::from(settings.fluid_ceiling),
        }))
    }

    /// A flowing material's full amount, zero for any other.
    pub(crate) fn full(&self, m: u8) -> u32 {
        self.cells.full[usize::from(m)]
    }

    /// A material's account, if it has one.
    pub(crate) fn account(&self, m: u8) -> Option<&Key> {
        self.accounts.get(usize::from(m)).and_then(Option::as_ref)
    }
}
