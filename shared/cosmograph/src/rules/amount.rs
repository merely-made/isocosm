use super::{Binding, BodyRules, Role};
use crate::{
    Result, anatomy,
    anatomy::Half,
    schema::{Key, Part},
};
use serde::{Deserialize, Serialize};

pub type Read<'a> = dyn FnMut(&Reading) -> Result<i64> + 'a;
pub type Draw<'a> = dyn FnMut(u64, u8) -> Result<u64> + 'a;
pub type PartsOf<'a> = dyn FnMut(Binding) -> Result<(Vec<(Half, Part)>, BodyRules)> + 'a;

pub const MAX_NODES: usize = 128;
pub const MAX_DRAW: u64 = 64;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Amount {
    Fixed(u64),
    Computed(Expr),
}

impl From<u64> for Amount {
    fn from(value: u64) -> Self {
        Self::Fixed(value)
    }
}

impl Amount {
    pub fn resolved(&self) -> Result<u64> {
        match self {
            Self::Fixed(value) => Ok(*value),
            Self::Computed(_) => Err("an amount was left unresolved".into()),
        }
    }
    pub fn draws(&self) -> bool {
        matches!(self, Self::Computed(e) if e.draws())
    }
    pub fn bulk_safe(&self) -> bool {
        match self {
            Self::Fixed(_) => true,
            Self::Computed(e) => {
                !e.draws()
                    && e.reads()
                        .iter()
                        .all(|u| matches!(u.body(), Binding::Actor | Binding::Part))
            },
        }
    }
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Fixed(_) => Ok(()),
            Self::Computed(e) => e.validate(),
        }
    }
    pub fn resolve(&self, read: &mut Read, draw: &mut Draw, parts: &mut PartsOf) -> Result<Amount> {
        Ok(match self {
            Self::Fixed(value) => Self::Fixed(*value),
            Self::Computed(e) => Self::Fixed(e.eval_in(read, draw, parts)?.max(0) as u64),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Expr {
    Const(i64),
    Read(Reading),
    Add(Vec<Expr>),
    Mul(Vec<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Min(Vec<Expr>),
    Max(Vec<Expr>),
    Clamp {
        value: Box<Expr>,
        lo: i64,
        hi: i64,
    },
    Draw {
        below: u64,
        slot: u8,
    },
    Sqrt(Box<Expr>),
    AtLeast(Box<Expr>, Box<Expr>),
    Parts {
        who: Binding,
        each: Box<Expr>,
    },
    Carried {
        reading: Reading,
        ask: Box<Expr>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Use<'e> {
    pub reading: &'e Reading,
    pub folded: Option<Binding>,
}

impl Use<'_> {
    pub fn body(&self) -> Binding {
        self.folded.unwrap_or(self.reading.who())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reading {
    Account {
        who: Binding,
        key: Key,
    },
    Span {
        who: Binding,
        function: Key,
    },
    Voxels {
        who: Binding,
    },
    Cells {
        who: Binding,
        function: Key,
    },
    LivingCells {
        who: Binding,
    },
    LostCells {
        who: Binding,
    },
    CellMass {
        who: Binding,
        function: Key,
    },
    CellWeight {
        who: Binding,
    },
    Measured {
        who: Binding,
        function: Key,
        measure: Measure,
    },
    Kept {
        name: Key,
    },
    Lacking {
        who: Binding,
    },
    Carried {
        who: Binding,
        function: Key,
        role: Role,
        ask: u64,
        lands: Vec<Key>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        joined: Option<(Key, Role)>,
    },
    Room {
        who: Binding,
        key: Key,
    },
    Healing {
        who: Binding,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        rest: bool,
    },
    Strain {
        who: Binding,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Measure {
    Length,
    Area,
    CrossSection,
    Volume,
}

impl Reading {
    pub fn of_part(&self, h: Half, p: &Part, b: BodyRules) -> u128 {
        let cells = |f: &str| u128::from(p.cells.get(f).copied().unwrap_or(0));
        let extent = h.iter().map(|h| h.unsigned_abs());
        match self {
            Self::Account { key, .. } => u128::from(p.matter.get(key).copied().unwrap_or(0)),
            Self::Span { function, .. } if p.functions.contains(function) => {
                u128::from(extent.max().unwrap_or(0))
            },
            Self::Span { .. } => 0,
            Self::Voxels { .. } => extent.map(|h| 2 * u128::from(h) + 1).product(),
            Self::Cells { function, .. } => cells(function),
            Self::LivingCells { .. } => u128::from(anatomy::living_cells(h, p)),
            Self::LostCells { .. } => p.lost.len() as u128,
            Self::CellMass { function, .. } => {
                cells(function) * u128::from(anatomy::cell_mass(h, b))
            },
            Self::CellWeight { .. } => u128::from(anatomy::cell_mass(h, b)),
            Self::Measured {
                function, measure, ..
            } => anatomy::share_of(h, p, function, *measure),
            Self::Kept { .. }
            | Self::Lacking { .. }
            | Self::Carried { .. }
            | Self::Room { .. }
            | Self::Strain { .. }
            | Self::Healing { .. } => 0,
        }
    }

    pub fn who(&self) -> Binding {
        match self {
            Self::Account { who, .. }
            | Self::Span { who, .. }
            | Self::Voxels { who }
            | Self::Cells { who, .. }
            | Self::LivingCells { who }
            | Self::LostCells { who }
            | Self::CellMass { who, .. }
            | Self::CellWeight { who }
            | Self::Lacking { who }
            | Self::Measured { who, .. }
            | Self::Carried { who, .. }
            | Self::Room { who, .. }
            | Self::Strain { who }
            | Self::Healing { who, .. } => *who,
            Self::Kept { .. } => Binding::Actor,
        }
    }
}

impl Expr {
    pub fn linear(base: i64, rate: i64, reading: Reading, lo: i64, hi: i64) -> Self {
        Self::Clamp {
            value: Box::new(Self::Add(vec![
                Self::Const(base),
                Self::Mul(vec![Self::Const(rate), Self::Read(reading)]),
            ])),
            lo,
            hi,
        }
    }
    pub fn linear_drawn(
        base: i64,
        rate: i64,
        reading: Reading,
        below: u64,
        lo: i64,
        hi: i64,
    ) -> Self {
        Self::Clamp {
            value: Box::new(Self::Add(vec![
                Self::Const(base),
                Self::Mul(vec![Self::Const(rate), Self::Read(reading)]),
                Self::Draw { below, slot: 0 },
            ])),
            lo,
            hi,
        }
    }

    pub fn children(&self) -> Vec<&Expr> {
        match self {
            Self::Const(_) | Self::Read(_) | Self::Draw { .. } => vec![],
            Self::Add(v) | Self::Mul(v) | Self::Min(v) | Self::Max(v) => v.iter().collect(),
            Self::Div(a, b) | Self::AtLeast(a, b) => vec![a, b],
            Self::Clamp { value, .. }
            | Self::Sqrt(value)
            | Self::Parts { each: value, .. }
            | Self::Carried { ask: value, .. } => vec![value],
        }
    }
    pub fn nodes(&self) -> usize {
        1 + self.children().iter().map(|c| c.nodes()).sum::<usize>()
    }
    pub fn draws(&self) -> bool {
        matches!(self, Self::Draw { .. }) || self.children().iter().any(|c| c.draws())
    }
    pub fn reads(&self) -> Vec<Use<'_>> {
        match self {
            Self::Read(reading) => vec![Use {
                reading,
                folded: None,
            }],
            Self::Carried { reading, ask } => {
                let mut uses = vec![Use {
                    reading,
                    folded: None,
                }];
                uses.extend(ask.reads());
                uses
            },
            Self::Parts { who, each } => {
                let mut uses = each.reads();
                for u in uses.iter_mut().filter(|u| u.reading.who() == Binding::Part) {
                    u.folded = Some(*who);
                }
                uses
            },
            _ => self.children().into_iter().flat_map(Expr::reads).collect(),
        }
    }
    pub fn validate(&self) -> Result<()> {
        if self.nodes() > MAX_NODES {
            return Err(format!("an amount holds more than {MAX_NODES} nodes"));
        }
        self.check()
    }
    fn check(&self) -> Result<()> {
        match self {
            Self::Add(v) | Self::Mul(v) | Self::Min(v) | Self::Max(v) if v.is_empty() => {
                Err("an amount's operation has no operands".into())
            },
            Self::Clamp { lo, hi, .. } if lo > hi => Err("an amount clamps below its floor".into()),
            Self::Draw { below, .. } if *below == 0 || *below > MAX_DRAW => {
                Err(format!("an amount draws outside 1..={MAX_DRAW}"))
            },
            Self::Parts { who, each } => {
                if !matches!(who, Binding::Actor | Binding::Target) {
                    return Err(format!(
                        "an amount sums the parts of {who:?}, which has none"
                    ));
                }
                if each.folds() {
                    return Err("an amount sums parts within a sum over parts".into());
                }
                each.check()
            },
            Self::Carried { reading, ask } => match reading {
                Reading::Carried {
                    who: Binding::Actor | Binding::Target,
                    ..
                } => ask.check(),
                _ => Err("an amount carries only through a body's systems".into()),
            },
            _ => self.children().iter().try_for_each(|c| c.check()),
        }
    }
    fn folds(&self) -> bool {
        matches!(self, Self::Parts { .. }) || self.children().iter().any(|c| c.folds())
    }
    pub fn eval(&self, read: &mut Read, draw: &mut Draw) -> Result<i64> {
        self.eval_in(read, draw, &mut |_| Err("no parts to sum over".into()))
    }
    pub fn eval_in(&self, read: &mut Read, draw: &mut Draw, parts: &mut PartsOf) -> Result<i64> {
        let mut eval = |e: &Expr| e.eval_in(read, draw, parts);
        Ok(match self {
            Self::Const(c) => *c,
            Self::Read(r) => read(r)?,
            Self::Add(v) => all(v, &mut eval)?.into_iter().fold(0, i64::saturating_add),
            Self::Mul(v) => all(v, &mut eval)?.into_iter().fold(1, i64::saturating_mul),
            Self::Div(a, b) => {
                let a = eval(a)?;
                floor_div(a, eval(b)?)
            },
            Self::Min(v) => all(v, &mut eval)?.into_iter().min().unwrap_or(0),
            Self::Max(v) => all(v, &mut eval)?.into_iter().max().unwrap_or(0),
            Self::Clamp { value, lo, hi } => eval(value)?.max(*lo).min(*hi),
            Self::Draw { below, slot } => {
                i64::try_from(draw(*below, *slot)?).map_err(|e| e.to_string())?
            },
            Self::Sqrt(value) => eval(value)?.max(0).unsigned_abs().isqrt() as i64,
            Self::AtLeast(a, b) => {
                let a = eval(a)?;
                i64::from(a >= eval(b)?)
            },
            Self::Carried { reading, ask } => {
                let mut r = reading.clone();
                if let Reading::Carried { ask: slot, .. } = &mut r {
                    *slot = eval(ask)?.max(0).unsigned_abs();
                }
                read(&r)?
            },
            Self::Parts { who, each } => {
                let mut total = 0i64;
                let (list, b) = parts(*who)?;
                for (half, part) in list {
                    let mut one = |r: &Reading| match r.who() {
                        Binding::Part => {
                            Ok(i64::try_from(r.of_part(half, &part, b)).unwrap_or(i64::MAX))
                        },
                        _ => read(r),
                    };
                    total = total.saturating_add(each.eval(&mut one, draw)?);
                }
                total
            },
        })
    }
}

fn floor_div(a: i64, b: i64) -> i64 {
    if b == 0 {
        return 0;
    }
    match a.checked_div(b) {
        None => i64::MAX,
        Some(q) if a % b != 0 && (a < 0) != (b < 0) => q - 1,
        Some(q) => q,
    }
}

fn all(v: &[Expr], eval: &mut impl FnMut(&Expr) -> Result<i64>) -> Result<Vec<i64>> {
    v.iter().map(eval).collect()
}
