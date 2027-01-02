use crate::{Result, schema::Key};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::OnceLock};

pub const SHARED: usize = 8;
pub const LEVELS: usize = 16;

const DRAWN: u32 = 0x80_0000;
const NUMBER: u32 = 0xff_ffff;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ChemId(pub u32);

impl ChemId {
    pub(crate) fn drawn(kind: u8, draw: u64) -> Self {
        Self(u32::from(kind) << 24 | DRAWN | (draw as u32 & (DRAWN - 1)))
    }

    pub(crate) fn kind(self) -> u8 {
        (self.0 >> 24) as u8
    }

    fn number(self) -> u32 {
        self.0 & NUMBER
    }

    fn mixed(self) -> u64 {
        crate::draw(u64::from(self.0), "chemical", &[])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reads {
    Fuel,
    Water,
    Nutrient,
    Scarce,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Fuel,
    Hurt,
    Growth,
}

fn zero(n: &u8) -> bool {
    *n == 0
}

fn none(n: &i8) -> bool {
    *n == 0
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shared {
    pub name: Key,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reads: Option<Reads>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,
    #[serde(default, skip_serializing_if = "zero")]
    pub fade: u8,
    #[serde(default)]
    pub smell: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    pub name: Key,
    #[serde(default, skip_serializing_if = "zero")]
    pub pass: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub absorbs: bool,
    #[serde(default, skip_serializing_if = "zero")]
    pub clear: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onto: Option<Key>,
    #[serde(default, skip_serializing_if = "none")]
    pub gain: i8,
    #[serde(default, skip_serializing_if = "zero")]
    pub outside: u8,
    #[serde(default, skip_serializing_if = "zero")]
    pub taken: u8,
    #[serde(default, skip_serializing_if = "zero")]
    pub bits: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    pub name: Key,
    pub kind: Key,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sheet {
    shared: Vec<Shared>,
    kind: Vec<Kind>,
    world: Vec<World>,
    names: BTreeMap<Key, Key>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Genetics {
    pub step: crate::schema::Tick,
    pub quick: crate::schema::Tick,
    pub day: crate::schema::Tick,
    pub gut: u8,
    pub carried: u8,
    pub memories: u8,
    pub rows: u16,
    pub bound: i16,
    pub passes: [u8; 2],
    pub mutation: u16,
    pub copying: u32,
    pub outlet: u8,
    pub pull: u8,
    pub wound: u32,
    pub unit: u32,
    pub room: u32,
    pub half: u8,
    pub sway: u8,
    pub slips: u8,
    pub tough: u8,
    pub spoiled: u8,
    pub carrion: u8,
    pub learns_by_the_day: bool,
    pub shared: Vec<Shared>,
    pub kinds: Vec<Kind>,
    pub world: Vec<World>,
    pub names: BTreeMap<Key, Key>,
}

impl Default for Genetics {
    fn default() -> Self {
        static SHEET: OnceLock<Genetics> = OnceLock::new();
        SHEET
            .get_or_init(|| {
                let sheet: Sheet = toml::from_str(include_str!("../../datasheets/genome/chemicals.toml"))
                    .expect("the chemical table parses");
                Self {
                    step: 10,
                    quick: 1,
                    day: 1440,
                    gut: 8,
                    carried: 4,
                    memories: 8,
                    rows: 96,
                    bound: 960,
                    passes: [1, 3],
                    mutation: 20,
                    copying: 2,
                    outlet: 255,
                    pull: 16,
                    wound: 1,
                    unit: 256,
                    room: 16,
                    half: 10,
                    sway: 2,
                    slips: 128,
                    tough: 96,
                    spoiled: 48,
                    carrion: 8,
                    learns_by_the_day: true,
                    shared: sheet.shared,
                    kinds: sheet.kind,
                    world: sheet.world,
                    names: sheet.names,
                }
            })
            .clone()
    }
}

impl Genetics {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.shared.len() != SHARED {
            return Err(format!("a genome's world has {SHARED} shared chemicals"));
        }
        for role in [Role::Fuel, Role::Hurt, Role::Growth] {
            if self.shared.iter().filter(|s| s.role == Some(role)).count() != 1 {
                return Err(format!("exactly one shared chemical must be {role:?}"));
            }
        }
        if self.step == 0 || self.quick == 0 || self.day < self.step.max(self.quick) || self.unit == 0 || self.room == 0 {
            return Err("a genome's steps, day, unit and room must be above nought".into());
        }
        if self.passes[1] == 0 || self.passes[0] > self.passes[1] || self.bound <= 0 || self.mutation > 1000 {
            return Err("a genome's inherited share, memory bound or mutation rate is out of range".into());
        }
        if self.gut == 0 || self.carried == 0 || self.memories == 0 || self.rows == 0 || self.wound == 0 || self.outlet == 0 || self.pull == 0 {
            return Err("a genome's gut, carried doses, memories, rows, wound, outlet and pull must be above nought".into());
        }
        if self.kinds.is_empty() || self.kinds.len() > 255 {
            return Err("a genome's world has one to 255 kinds of chemical".into());
        }
        let mut names = std::collections::BTreeSet::new();
        for name in self.shared.iter().map(|s| &s.name).chain(self.world.iter().map(|w| &w.name)) {
            if !names.insert(name) {
                return Err(format!("the chemical {name} is named twice"));
            }
        }
        for kind in &self.kinds {
            if kind.onto.as_ref().is_some_and(|onto| self.level(onto).is_none_or(|l| self.shared[l as usize].reads.is_some())) {
                return Err(format!("the kind {} moves no shared level of its own", kind.name));
            }
        }
        for kind in self.world.iter().map(|w| &w.kind).chain(self.names.values()) {
            if self.kind_named(kind).is_none() {
                return Err(format!("unknown kind of chemical {kind}"));
            }
        }
        Ok(())
    }

    pub(crate) fn level(&self, name: &str) -> Option<u8> {
        self.shared.iter().position(|s| s.name == name).map(|i| i as u8)
    }

    pub(crate) fn role(&self, role: Role) -> usize {
        self.shared.iter().position(|s| s.role == Some(role)).unwrap_or(0)
    }

    pub(crate) fn kind_named(&self, name: &str) -> Option<u8> {
        self.kinds.iter().position(|k| k.name == name).map(|i| i as u8)
    }

    pub(crate) fn kind_of(&self, id: ChemId) -> &Kind {
        &self.kinds[usize::from(id.kind()).min(self.kinds.len() - 1)]
    }

    pub(crate) fn onto(&self, kind: &Kind) -> Option<usize> {
        kind.onto.as_ref().and_then(|name| self.level(name)).map(usize::from)
    }

    pub(crate) fn world_id(&self, name: &str) -> Option<ChemId> {
        let (i, world) = self.world.iter().enumerate().find(|(_, w)| w.name == name)?;
        Some(ChemId(u32::from(self.kind_named(&world.kind)?) << 24 | i as u32))
    }

    pub(crate) fn smell(&self, id: ChemId) -> u16 {
        let bits = u32::from(self.kind_of(id).bits).min(16);
        let mut draw = id.mixed();
        let mut smell = 0u16;
        while smell.count_ones() < bits {
            smell |= 1 << (draw % 16);
            draw = draw.rotate_right(7).wrapping_mul(0x9e37_79b9_7f4a_7c15).wrapping_add(1);
        }
        smell
    }

    pub(crate) fn potency(&self, id: ChemId) -> i32 {
        if id.number() & DRAWN == 0 { 128 } else { 64 + (id.mixed() >> 40) as i32 % 129 }
    }

    #[must_use]
    pub fn describe(&self, id: ChemId) -> String {
        if id.number() & DRAWN == 0
            && let Some(world) = self.world.get(id.number() as usize)
        {
            return world.name.clone();
        }
        format!("{} {:04x}", self.kind_of(id).name, id.number() & 0xffff)
    }
}
