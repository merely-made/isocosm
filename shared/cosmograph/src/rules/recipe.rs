use crate::schema::Key;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Facing {
    Front,
    Back,
    Left,
    Right,
    Above,
    Below,
}

impl Facing {
    pub const ALL: [Facing; 6] = [
        Facing::Front,
        Facing::Back,
        Facing::Left,
        Facing::Right,
        Facing::Above,
        Facing::Below,
    ];

    pub fn axis(self) -> (usize, i32) {
        match self {
            Facing::Right => (0, 1),
            Facing::Left => (0, -1),
            Facing::Above => (1, 1),
            Facing::Below => (1, -1),
            Facing::Back => (2, 1),
            Facing::Front => (2, -1),
        }
    }

    pub fn mirrored(self) -> Facing {
        match self {
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
            other => other,
        }
    }

    pub fn lateral(self) -> bool {
        matches!(self, Facing::Left | Facing::Right)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Template {
    pub half_extent: [i32; 3],
    pub cells: BTreeMap<Key, u32>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub shape: Key,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<crate::process::IntakePort>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Anchor {
    Base,
    Middle,
    #[default]
    Tip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChainFacing {
    Outward,
    Inward,
    Above,
    Below,
    Front,
    Back,
}

impl ChainFacing {
    pub fn facing(self, socket: Facing) -> Facing {
        match self {
            Self::Outward => socket,
            Self::Inward => match socket {
                Facing::Right => Facing::Left,
                Facing::Left => Facing::Right,
                Facing::Above => Facing::Below,
                Facing::Below => Facing::Above,
                Facing::Front => Facing::Back,
                Facing::Back => Facing::Front,
            },
            Self::Above => Facing::Above,
            Self::Below => Facing::Below,
            Self::Front => Facing::Front,
            Self::Back => Facing::Back,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainLink {
    pub kind: Key,
    pub facing: ChainFacing,
    #[serde(default, skip_serializing_if = "is_false")]
    pub distal: bool,
}
fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tagma {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chain: Vec<ChainLink>,
    pub segments: u8,
    pub segment: Key,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bears: Option<Key>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub per_segment: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<u8>,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default = "back")]
    pub facing: Facing,
    #[serde(default = "right")]
    pub socket: Facing,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variance: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symmetry: Option<Symmetry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub harden: Option<Hardened>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot: Option<Slot>,
}

pub const PARTNER_SLOT: u8 = 255;

pub const PARTNER_FACING: Facing = Facing::Above;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<Key>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hardened {
    pub oldest: u8,
    pub kind: Key,
}

impl Tagma {
    pub fn kind_at(&self, s: u8, slot: u8) -> Option<Key> {
        match slot {
            0 => Some(self.segment_kind(s).clone()),
            PARTNER_SLOT => self.slot.as_ref()?.kept.clone(),
            _ => self.bears.clone(),
        }
    }

    pub fn segment_kind(&self, s: u8) -> &Key {
        match &self.harden {
            Some(h) if s < h.oldest => &h.kind,
            _ => &self.segment,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Symmetry {
    Bilateral,
    Radial { arms: u8 },
    None,
}

const RING: [Facing; 4] = [Facing::Right, Facing::Back, Facing::Left, Facing::Front];

impl Facing {
    pub fn turned(self, places: usize) -> Facing {
        match RING.iter().position(|f| *f == self) {
            Some(at) => RING[(at + places) % RING.len()],
            None => self,
        }
    }

    pub fn horizontal(self) -> bool {
        RING.contains(&self)
    }
}

impl Symmetry {
    pub fn sockets(symmetry: Option<Self>, policy: &Policy, socket: Facing, run: usize) -> Vec<Facing> {
        match symmetry {
            None if policy.mirrors(socket) => vec![socket, socket.mirrored()],
            Some(Self::Bilateral) if socket.lateral() => vec![socket, socket.mirrored()],
            Some(Self::Radial { arms }) => match RING.iter().position(|f| *f == socket) {
                None => vec![socket],
                Some(at) => (0..RING.len())
                    .map(|i| RING[(at + i) % RING.len()])
                    .filter(|f| f.axis().0 != run)
                    .take(usize::from(arms))
                    .collect(),
            },
            _ => vec![socket],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipe {
    pub tagmata: Vec<Tagma>,
    #[serde(default)]
    pub variance: u8,
    #[serde(default = "never")]
    pub absence: [u32; 2],
    #[serde(default = "never", skip_serializing_if = "is_never")]
    pub riff: [u32; 2],
    #[serde(default = "never", skip_serializing_if = "is_never")]
    pub vary: [u32; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy {
    pub bilateral: bool,
    pub preferences: BTreeMap<Key, Facing>,
    pub tolerance: u8,
}

impl Default for Policy {
    fn default() -> Self {
        let preferences = [
            ("part-shape:lump", Facing::Below),
            ("part-shape:rod", Facing::Right),
            ("part-shape:sheet", Facing::Above),
            ("part-shape:point", Facing::Front),
        ];
        Self {
            bilateral: true,
            preferences: preferences.map(|(k, f)| (k.to_string(), f)).into(),
            tolerance: 2,
        }
    }
}

impl Policy {
    pub fn candidates(&self, name: &str) -> Vec<Facing> {
        let first = self.preferences.get(name).copied().unwrap_or(Facing::Front);
        let mut out = vec![first];
        if self.mirrors(first) {
            out.push(first.mirrored());
        }
        for f in Facing::ALL {
            if out.len() > usize::from(self.tolerance) {
                break;
            }
            if !out.contains(&f) {
                out.push(f);
            }
        }
        out
    }

    pub fn mirrors(&self, f: Facing) -> bool {
        self.bilateral && f.lateral()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Verdict {
    Native,
    Adapter,
    Refused,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Affinity {
    pub domains: u16,
    pub favoured: BTreeSet<(u16, u16)>,
}

impl Default for Affinity {
    fn default() -> Self {
        let domains = 3;
        let favoured = (0..domains).map(|d| (d, (d + 1) % domains)).collect();
        Self { domains, favoured }
    }
}

impl Affinity {
    pub fn verdict(&self, from: u16, into: u16) -> Verdict {
        if from >= self.domains || into >= self.domains {
            Verdict::Refused
        } else if from == into {
            Verdict::Native
        } else if self.favoured.contains(&(from, into)) {
            Verdict::Adapter
        } else {
            Verdict::Refused
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Development {
    pub recipe: Recipe,
    #[serde(default)]
    pub policy: Policy,
    #[serde(default)]
    pub domain: u16,
    pub lexicon: BTreeSet<Key>,
    #[serde(default = "one")]
    pub clutch: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub anamorphic: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tracts: Vec<Declared>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub systems: BTreeMap<Key, super::System>,
    #[serde(default, skip_serializing_if = "is_nought")]
    pub comfort: i16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grammar: Option<super::Grammar>,
}

fn is_nought(degrees: &i16) -> bool {
    *degrees == 0
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Declared {
    pub shape: Key,
    pub function: Key,
    pub cells: u32,
}

impl Recipe {
    pub fn kinds(&self) -> BTreeSet<Key> {
        let segments = self.tagmata.iter().map(|t| t.segment.clone());
        let kept = self.tagmata.iter().filter_map(|t| t.slot.as_ref()?.kept.clone());
        let hardened = self.tagmata.iter().filter_map(|t| t.harden.as_ref().map(|h| h.kind.clone()));
        let borne = self.tagmata.iter().filter_map(|t| t.bears.clone());
        segments.chain(hardened).chain(kept).chain(borne).chain(
                self.tagmata
                    .iter()
                    .flat_map(|t| t.chain.iter().map(|l| l.kind.clone())),
            )
            .collect()
    }
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

fn back() -> Facing {
    Facing::Back
}

fn right() -> Facing {
    Facing::Right
}

fn never() -> [u32; 2] {
    [0, 1]
}

fn is_never(odds: &[u32; 2]) -> bool {
    odds[0] == 0
}

fn one() -> u32 {
    1
}
