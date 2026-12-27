use super::*;

fn one_young() -> u32 { 1 }
fn single(brood: &u32) -> bool { *brood == 1 }

mod kind;
pub use kind::EffectKind;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Transfer {
        from: Binding,
        to: Binding,
        account: Key,
        amount: Amount,
    },
    Transform {
        who: Binding,
        take: Ledger,
        give: Ledger,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        conversion: Option<Conversion>,
    },
    Sunlight {
        who: Binding,
        account: Key,
        full: u64,
    },
    Condition {
        key: Key,
        delta: i64,
    },
    Relate {
        kind: Key,
        present: bool,
    },
    Trait {
        who: Binding,
        key: Key,
        present: bool,
    },
    Practice {
        key: Key,
        amount: Amount,
    },
    Move {
        destination: Id,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        via: Option<u8>,
    },
    Note {
        kind: Key,
        text: String,
        lifetime: Option<Tick>,
    },
    Birth {
        #[serde(default = "one_young", skip_serializing_if = "single")]
        brood: u32,
        provision: Ledger,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scatter: Option<Key>,
    },
    Bear {
        clutch: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        young: Option<Key>,
    },
    Bud {
        mark: Key,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        once: bool,
    },
    Death,
    Wound {
        who: Binding,
        cells: Amount,
        slot: u8,
    },
    Rot {
        who: Binding,
        amount: Amount,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        into: Option<Key>,
    },
    Tell {
        event: Key,
    },
    FoundPolity {
        governance: Key,
        focus: BTreeSet<Key>,
        support: Key,
    },
    Record {
        axis: Key,
        account: Key,
    },
    Ease {
        who: Binding,
        key: Key,
        amount: Amount,
    },
    Eat {
        from: Binding,
        amount: Amount,
        into: Key,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        of: Vec<Key>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        whole: bool,
    },
    When {
        guard: Expr,
        then: Vec<Effect>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        otherwise: Vec<Effect>,
    },
    Spend {
        from: Vec<Key>,
        to: Binding,
        amount: Amount,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        into: Option<Key>,
    },
    Grow {
        from: Key,
        into: Key,
        conversion: Conversion,
    },
    Convert {
        who: Binding,
        from: Vec<Key>,
        to: Key,
        amount: Amount,
        conversion: Conversion,
    },
    Keep {
        name: Key,
        value: Expr,
    },
    Allocate {
        from: Option<Key>,
        to: Key,
        cells: Amount,
    },
    Carry {
        who: Binding,
        function: Key,
        role: Role,
        ask: Amount,
        lands: Vec<Key>,
    },
    Heal {
        into: Key,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        rest: bool,
    },
    Terrain {
        change: crate::operations::Change,
        cells: Amount,
        reach: u64,
    },
    ReserveProject {
        definition: Key,
        from: Binding,
        authority: Binding,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        lots: Vec<Key>,
    },
    WorkProject,
    Step {
        profile: Key,
    },
    ProjectDecision,
    MovePaced {
        destination: Id,
        profile: Key,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        via: Option<u8>,
    },
    InstitutionDecision,
    Graft {
        reserve: Key,
        soil: Key,
    },
    Institution {
        producer: Key,
    },
    DirectOverflow {
        from: Id,
        destinations: std::collections::BTreeSet<Id>,
    },
    Regrow {
        account: Key,
        amount: Amount,
    },
    Extend { tissue: Key },
    Cross { side: u8 },
}

impl Effect {
    pub fn passage(&self, site: &crate::schema::Site) -> Option<(Id, Option<u8>)> {
        match self {
            Self::Move { destination, via } | Self::MovePaced { destination, via, .. } =>
                Some((*destination, *via)),
            Self::Cross { side } => site.routes.iter()
                .find(|r| r.border.is_some_and(|b| b.side == *side))
                .map(|r| (r.to, Some(*side))),
            _ => None,
        }
    }

    pub fn travels(&self) -> bool {
        matches!(self, Self::Move { .. } | Self::MovePaced { .. } | Self::Cross { .. })
    }

    pub fn amounts(&self) -> Vec<&Amount> {
        match self {
            Self::Transfer { amount, .. }
            | Self::Practice { amount, .. }
            | Self::Ease { amount, .. }
            | Self::Eat { amount, .. }
            | Self::Spend { amount, .. }
            | Self::Rot { amount, .. }
            | Self::Convert { amount, .. } => vec![amount],
            Self::Regrow { amount, .. } => vec![amount],
            Self::Allocate { cells, .. }
            | Self::Wound { cells, .. }
            | Self::Terrain { cells, .. } => vec![cells],
            Self::Carry { ask, .. } => vec![ask],
            Self::When { .. } => self.branches().flat_map(Effect::amounts).collect(),
            _ => vec![],
        }
    }
    pub fn branches(&self) -> impl Iterator<Item = &Effect> {
        let (then, otherwise): (&[Effect], &[Effect]) = match self {
            Self::When {
                then, otherwise, ..
            } => (then, otherwise),
            _ => (&[], &[]),
        };
        then.iter().chain(otherwise)
    }
    pub fn draws(&self) -> bool {
        matches!(self, Self::Wound { .. })
            || matches!(self, Self::When { guard: x, .. } | Self::Keep { value: x, .. } if x.draws())
            || self.amounts().iter().any(|a| a.draws())
    }
    pub fn computed(&self) -> Option<&Expr> {
        match self {
            Self::When { guard: x, .. } | Self::Keep { value: x, .. } => Some(x),
            _ => None,
        }
    }
    pub fn branch(
        &self,
        read: &mut Read,
        draw: &mut Draw,
        parts: &mut PartsOf,
    ) -> crate::Result<Option<&[Effect]>> {
        let Self::When {
            guard,
            then,
            otherwise,
        } = self
        else {
            return Ok(None);
        };
        Ok(Some(match guard.eval_in(read, draw, parts)? {
            0 => otherwise,
            _ => then,
        }))
    }
    pub fn computes(&self) -> bool {
        matches!(self, Self::When { .. } | Self::Keep { .. })
            || self
                .amounts()
                .iter()
                .any(|a| matches!(a, Amount::Computed(_)))
    }
    pub fn resolve(
        &self,
        read: &mut Read,
        draw: &mut Draw,
        parts: &mut PartsOf,
    ) -> crate::Result<Effect> {
        let mut e = self.clone();
        match &mut e {
            Self::Transfer { amount, .. }
            | Self::Practice { amount, .. }
            | Self::Ease { amount, .. }
            | Self::Eat { amount, .. }
            | Self::Spend { amount, .. }
            | Self::Rot { amount, .. }
            | Self::Convert { amount, .. } => *amount = amount.resolve(read, draw, parts)?,
            Self::Regrow { amount, .. } => *amount = amount.resolve(read, draw, parts)?,
            Self::Allocate { cells, .. }
            | Self::Wound { cells, .. }
            | Self::Terrain { cells, .. } => *cells = cells.resolve(read, draw, parts)?,
            Self::Carry { ask, .. } => *ask = ask.resolve(read, draw, parts)?,
            Self::When { .. } => return Err("a guarded effect is applied by its branch".into()),
            _ => {},
        }
        Ok(e)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Conversion {
    Synthesis,
    Digestion,
    Mineralization,
}
