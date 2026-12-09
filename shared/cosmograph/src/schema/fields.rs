// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A world's declared fields and what its materials do at the cell grain
//! (field substrate brief §4 to §6; destructible volumes brief §11.5).
//! Channels bind a plane to a native key, so a field never invents a
//! quantity; materials declare how they flow and burn, and the world the
//! conversions where they meet. All of it is admitted with the world.

use super::{Key, Material, WorldTraits};
use crate::{Result, rules::Rules};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The condition a cell's heat channel names.
pub const HEAT: &str = "cell:heat";
/// The condition a cell's burning channel names.
pub const BURNING: &str = "cell:burning";

/// The world's declared fields. Admission order is plane order. Empty, the
/// world runs no field, and serializes and hashes as before.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldSchema {
    pub channels: Vec<Channel>,
}

impl FieldSchema {
    pub fn is_empty(&self) -> bool {
        self.channels.is_empty()
    }

    /// The cell-grain channel naming condition `condition`.
    pub fn condition(&self, condition: &str) -> Option<&Channel> {
        self.channels.iter().find(|c| {
            c.grain == Grain::Cells
                && matches!(&c.meaning, Meaning::Condition { condition: k } if k == condition)
        })
    }

    /// Whether a cell-grain channel holds `account`.
    pub fn holds_account(&self, account: &str) -> bool {
        self.channels.iter().any(|c| {
            c.grain == Grain::Cells
                && matches!(&c.meaning, Meaning::Account { account: k } if k == account)
        })
    }
}

/// One channel: its key, what it means, its grain and its class.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    pub key: Key,
    pub meaning: Meaning,
    pub grain: Grain,
    pub class: Class,
}

/// The native key a channel binds. The field brief's other meanings
/// (members, biomass, readings, pressures, forecasts) belong to grains
/// not yet built.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Meaning {
    /// Matter in a ledger account.
    Account { account: Key },
    /// A stored condition of the environment (case 1311).
    Condition { condition: Key },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Grain {
    Columns,
    Sites,
    Regions,
    Cells,
}

/// Who may read a channel and how its values reach state; `Stored` is case
/// 1311's fourth class, named by case 1315.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Class {
    Conserved,
    Pure,
    Advisory,
    Stored,
}

/// How a material flows as cell amounts: a liquid falls, a gas rises, and
/// both level sideways. Its amounts are its account's own unit, full at its
/// density.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flow {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gas: bool,
}

/// How a solid material burns. A burning cell spends its density, less its
/// ash's, as `smoke` at `rate` a tick, then becomes its ash, or air.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Burn {
    /// The heat at which it may catch.
    pub ignition: u8,
    /// Mass a burning cell spends a tick, in its account's unit.
    pub rate: u64,
    /// Heat a burning cell adds to itself a tick.
    pub heat: u8,
    /// The solid a burnt-out cell leaves; none leaves air.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ash: Option<Key>,
    /// The gas what burns becomes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smoke: Option<Key>,
}

/// Where a full cell of `fluid` meets a cell of `meets`, the `meets` cell
/// becomes `makes` and the fluid cell empties (Processes 15): water on lava
/// makes stone. Checked: the masses balance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversion {
    pub fluid: Key,
    pub meets: Key,
    pub makes: Key,
}

fn find<'a>(materials: &'a [Material], key: &str) -> Result<(u8, &'a Material)> {
    materials
        .iter()
        .enumerate()
        .find(|(_, m)| m.key == key)
        .map(|(i, m)| (u8::try_from(i).unwrap_or(u8::MAX), m))
        .ok_or_else(|| format!("no material {key}"))
}

fn mass(m: &Material) -> Result<u64> {
    match (m.density, &m.account) {
        (Some(d), Some(_)) => Ok(d),
        _ => Err(format!("{} has no density and account", m.key)),
    }
}

/// Admits the world's fields, flows, burns and conversions: the field
/// brief's rules 1, 5 and 6 (the other grains refused as unbuilt), a flow
/// or burn only on a material with a density and account, each flowing
/// account its fluid's alone, ash and smoke of the right kinds, masses
/// that balance, and the channels the declared physics reads.
pub(crate) fn validate(world: &WorldTraits, rules: &Rules) -> Result<()> {
    let materials = &world.materials;
    let mut flowing = BTreeSet::new();
    for m in materials.iter().filter(|m| m.flow.is_some()) {
        let d = mass(m)?;
        if m.key == "world:air" || u32::try_from(d).is_err() || m.burn.is_some() {
            return Err(format!("{} cannot flow", m.key).into());
        }
        let account = m.account.as_ref().expect("checked by mass");
        let shared = materials
            .iter()
            .any(|o| o.key != m.key && o.account.as_ref() == Some(account));
        if shared || !world.fields.holds_account(account) {
            return Err(format!("{}'s account is not its cells' alone", m.key).into());
        }
        flowing.insert(account.clone());
    }
    for m in materials {
        let Some(b) = &m.burn else { continue };
        let d = mass(m)?;
        let ash = match &b.ash {
            Some(k) => {
                let (_, a) = find(materials, k)?;
                if a.flow.is_some() || a.key == "world:air" || mass(a)? > d {
                    return Err(format!("{}'s ash is no lighter solid", m.key).into());
                }
                mass(a)?
            },
            None => 0,
        };
        if let Some(k) = &b.smoke
            && !find(materials, k)?.1.flow.is_some_and(|f| f.gas)
        {
            return Err(format!("{}'s smoke is no gas", m.key).into());
        }
        if b.rate == 0 || (d > ash && b.smoke.is_none()) {
            return Err(format!("{} burns to nothing it declares", m.key).into());
        }
        if world.fields.condition(HEAT).is_none() || world.fields.condition(BURNING).is_none() {
            return Err("a material burns in a world with no heat and burning channels".into());
        }
    }
    let mut pairs = BTreeSet::new();
    for c in &world.conversions {
        let (_, fluid) = find(materials, &c.fluid)?;
        let (_, meets) = find(materials, &c.meets)?;
        let (_, makes) = find(materials, &c.makes)?;
        if fluid.flow.is_none() || makes.flow.is_some() || meets.key == "world:air" {
            return Err("a conversion of no fluid, or making one".into());
        }
        let total = mass(fluid)?.checked_add(mass(meets)?);
        if total != Some(mass(makes)?) || !pairs.insert((&c.fluid, &c.meets)) {
            return Err(format!(
                "the conversion of {} on {} does not balance",
                c.fluid, c.meets
            )
            .into());
        }
    }
    channels(world, rules, &flowing)
}

fn channels(world: &WorldTraits, rules: &Rules, flowing: &BTreeSet<Key>) -> Result<()> {
    let mut keys = BTreeSet::new();
    for c in &world.fields.channels {
        if c.key.is_empty() || !keys.insert(&c.key) {
            return Err("a field channel keyed twice or not at all".into());
        }
        if c.grain != Grain::Cells {
            return Err(format!("{}: only the cell grain is built", c.key).into());
        }
        match (&c.class, &c.meaning) {
            (Class::Conserved, Meaning::Account { account }) => {
                let matter = matches!(
                    rules.accounts.get(account),
                    Some(crate::rules::AccountKind::Matter { .. })
                );
                if !matter || !flowing.contains(account) {
                    return Err(format!("{}: no flowing matter account", c.key).into());
                }
            },
            (Class::Stored, Meaning::Condition { condition }) => {
                if !rules.conditions.contains(condition)
                    || ![HEAT, BURNING].contains(&condition.as_str())
                {
                    return Err(format!("{}: no condition the cell grain keeps", c.key).into());
                }
            },
            _ => return Err(format!("{}: a meaning its class does not admit", c.key).into()),
        }
    }
    Ok(())
}
