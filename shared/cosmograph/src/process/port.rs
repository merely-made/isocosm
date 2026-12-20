use super::ProcessRef;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum NisKind {
    Producer,
    Consumer,
    Decomposer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightResponse {
    pub open: u8,
    pub covered: u8,
}

impl LightResponse {
    pub const ORDINARY: Self = Self { open: 4, covered: 0 };
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct IntakePort {
    kinds: u8,
    deadstock: bool,
    #[serde(default)]
    support: Option<ProcessRef>,
    #[serde(default, skip_serializing_if = "is_none_tolerated")]
    tolerance: u8,
    #[serde(default, skip_serializing_if = "is_none_tolerated")]
    classes: u8,
    #[serde(default, skip_serializing_if = "Strength::is_none")]
    strength: Strength,
    #[serde(default, skip_serializing_if = "is_none_tolerated")]
    trade: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    resprouting: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    light_response: Option<LightResponse>,
    #[serde(default, skip_serializing_if = "is_no_good")]
    emits: u16,
    #[serde(default, skip_serializing_if = "is_no_good")]
    admits: u16,
}

fn is_no_good(bits: &u16) -> bool {
    *bits == 0
}

pub const MOST_GOODS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Carried {
    Tissue,
    Ground,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Good {
    pub key: String,
    pub carried: Carried,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Trade {
    Gives,
    Takes,
    Draws,
}

impl Trade {
    const fn bit(self) -> u8 {
        match self {
            Self::Gives => 1,
            Self::Takes => 2,
            Self::Draws => 4,
        }
    }
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Strength {
    pub crush: u8,
    pub pierce: u8,
    pub spine: u8,
    pub toxin: u8,
}

impl Strength {
    pub const NONE: Self = Self { crush: 0, pierce: 0, spine: 0, toxin: 0 };

    #[must_use]
    pub const fn is_none(&self) -> bool {
        self.crush == 0 && self.pierce == 0 && self.spine == 0 && self.toxin == 0
    }

    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self {
            crush: self.crush.max(other.crush),
            pierce: self.pierce.max(other.pierce),
            spine: self.spine.max(other.spine),
            toxin: self.toxin.max(other.toxin),
        }
    }
}

fn is_none_tolerated(bits: &u8) -> bool {
    *bits == 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tolerance {
    AgedFlesh,
    ToxicFlesh,
    DecomposerFlesh,
    ToughPlant,
    Spines,
    Toxin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DeadClass {
    Litter,
    Wood,
    Carrion,
    Dung,
}

impl DeadClass {
    pub const ALL: [Self; 3] = [Self::Litter, Self::Wood, Self::Carrion];

    const fn bit(self) -> u8 {
        match self {
            Self::Litter => 1,
            Self::Wood => 2,
            Self::Carrion => 4,
            Self::Dung => 8,
        }
    }
}

impl Tolerance {
    const fn bit(self) -> u8 {
        match self {
            Self::AgedFlesh => 1,
            Self::ToxicFlesh => 2,
            Self::DecomposerFlesh => 4,
            Self::ToughPlant => 8,
            Self::Spines => 16,
            Self::Toxin => 32,
        }
    }
}

impl IntakePort {
    const PRODUCER: u8 = 1;
    const CONSUMER: u8 = 2;
    const DECOMPOSER: u8 = 4;

    pub const fn none() -> Self {
        Self {
            kinds: 0,
            deadstock: false,
            support: None,
            tolerance: 0,
            classes: 0,
            strength: Strength::NONE,
            trade: 0,
            resprouting: false,
            light_response: None,
            emits: 0,
            admits: 0,
        }
    }

    pub const fn light_response(self) -> Option<LightResponse> { self.light_response }

    pub(crate) const fn with_light_response(mut self, response: LightResponse) -> Self {
        self.light_response = Some(response);
        self
    }

    pub(crate) const fn with_resprouting(mut self) -> Self {
        self.resprouting = true;
        self
    }

    pub const fn resprouts(self) -> bool {
        self.resprouting
    }

    pub const fn live(kind: NisKind) -> Self {
        Self::none().with_live(kind)
    }

    pub const fn deadstock() -> Self {
        Self {
            kinds: 0,
            deadstock: true,
            support: None,
            tolerance: 0,
            classes: 0,
            strength: Strength::NONE,
            trade: 0,
            resprouting: false,
            light_response: None,
            emits: 0,
            admits: 0,
        }
    }

    pub const fn with_live(mut self, kind: NisKind) -> Self {
        self.kinds |= match kind {
            NisKind::Producer => Self::PRODUCER,
            NisKind::Consumer => Self::CONSUMER,
            NisKind::Decomposer => Self::DECOMPOSER,
        };
        self
    }

    pub const fn with_deadstock(mut self) -> Self {
        self.deadstock = true;
        self
    }

    pub const fn tolerating(mut self, what: Tolerance) -> Self {
        self.tolerance |= what.bit();
        self
    }

    pub const fn tolerates(self, what: Tolerance) -> bool {
        self.tolerance & what.bit() != 0
    }

    pub const fn tolerance_bits(self) -> u8 {
        self.tolerance
    }

    pub const fn with_tolerance_bits(mut self, bits: u8) -> Self {
        self.tolerance |= bits & 63;
        self
    }

    pub const fn with_strength(mut self, strength: Strength) -> Self {
        self.strength = strength;
        self
    }

    pub const fn strength(self) -> Strength {
        self.strength
    }

    pub const fn trading(mut self, what: Trade) -> Self {
        self.trade |= what.bit();
        self
    }

    pub const fn trades(self, what: Trade) -> bool {
        self.trade & what.bit() != 0
    }

    pub const fn trade_bits(self) -> u8 {
        self.trade
    }

    pub const fn with_trade_bits(mut self, bits: u8) -> Self {
        self.trade |= bits & 7;
        self
    }

    pub const fn emitting(mut self, index: usize) -> Self {
        self.emits |= 1 << index;
        self
    }

    pub const fn admitting(mut self, index: usize) -> Self {
        self.admits |= 1 << index;
        self
    }

    pub const fn emitted(self) -> u16 {
        self.emits
    }

    pub const fn admitted(self) -> u16 {
        self.admits
    }

    pub const fn is_mouth(self) -> bool {
        self.kinds != 0 || self.deadstock
    }

    pub const fn taking(mut self, class: DeadClass) -> Self {
        self.classes |= class.bit();
        self
    }

    pub const fn takes(self, class: DeadClass) -> bool {
        self.classes == 0 || self.classes & class.bit() != 0
    }

    pub const fn class_bits(self) -> u8 {
        self.classes
    }

    pub const fn with_class_bits(mut self, bits: u8) -> Self {
        self.classes |= bits & 15;
        self
    }

    pub const fn supported_by(mut self, process: ProcessRef) -> Self {
        self.support = Some(process);
        self
    }

    pub const fn support(self) -> Option<ProcessRef> {
        self.support
    }

    pub const fn admits_live(self, kind: NisKind) -> bool {
        self.kinds
            & match kind {
                NisKind::Producer => Self::PRODUCER,
                NisKind::Consumer => Self::CONSUMER,
                NisKind::Decomposer => Self::DECOMPOSER,
            }
            != 0
    }

    pub const fn admits_deadstock(self) -> bool {
        self.deadstock
    }

    pub const fn has_live(self) -> bool {
        self.kinds != 0
    }
}

