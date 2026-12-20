use super::Glyph;
use crate::schema::PartId;
use serde::{Deserialize, Serialize};
use wing_glyphs::{
    BehaviourKind, Canon, CostShape, CostUnit, EffectDeclaration, EffectPackSpec, ReceiverClass,
    SCHEMA_VERSION,
};

pub const DEFAULT_EFFECT: &str = "mesocosm:reshape-reference";
pub const VOXEL_UNIT: &str = "mesocosm:voxel";
pub const MASS_UNIT: &str = "mesocosm:mass_mg";

pub const BASE_LIFETIME_TICKS: u16 = 8;
pub const SUSTAINED_LIFETIME_SPAN: u16 = 8;
pub const VOXEL_CAP: u64 = 64;
pub const MASS_CAP_MG: u64 = 32;
pub const BASE_SCALE_PERMILLE: u16 = 1000;
pub const SCALE_SPAN_PERMILLE: u16 = 1000;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bearer {
    Embodied,
    Journeyed,
    Held,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarkForm {
    SurfaceInscription,
    SustainedEmission,
    PathTrail,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackRule {
    pub effect: String,
    pub borne_by: Bearer,
    pub form: MarkForm,
    pub stroke: Glyph,
    pub color: [u8; 4],
    pub cost: CostShape,
    pub citation: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Amount {
    Voxels(u32),
    MealMass(u64),
    UptakeMass(u64),
    None,
}

impl Amount {
    pub fn magnitude(self) -> u64 {
        match self {
            Self::Voxels(v) => u64::from(v),
            Self::MealMass(m) | Self::UptakeMass(m) => m,
            Self::None => 0,
        }
    }
    pub fn cap(self) -> u64 {
        match self {
            Self::Voxels(_) => VOXEL_CAP,
            Self::MealMass(_) | Self::UptakeMass(_) => MASS_CAP_MG,
            Self::None => 1,
        }
    }
    pub fn unit(self) -> &'static str {
        match self {
            Self::Voxels(_) => VOXEL_UNIT,
            Self::MealMass(_) | Self::UptakeMass(_) => MASS_UNIT,
            Self::None => "",
        }
    }
    pub fn scale_permille(self) -> u16 {
        let cap = self.cap();
        let magnitude = self.magnitude().min(cap);
        let span = u64::from(SCALE_SPAN_PERMILLE);
        BASE_SCALE_PERMILLE + (magnitude * span / cap) as u16
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MarkRequest {
    pub form: MarkForm,
    pub stroke: Glyph,
    pub color: [u8; 4],
    pub at: [i32; 3],
    pub to: Option<[i32; 3]>,
    pub anchor: Option<PartId>,
    pub scale_permille: u16,
    pub lifetime_ticks: u16,
    pub explanation: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    NotAcquired { effect: String },
    NoRule { effect: String },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectPackTable {
    rules: Vec<PackRule>,
}

fn unit(id: &str, label: &str) -> CostUnit {
    CostUnit {
        id: id.into(),
        label: label.into(),
    }
}

impl EffectPackTable {
    pub fn new(rules: Vec<PackRule>) -> Result<Self, String> {
        let table = Self { rules };
        table.validate()?;
        Ok(table)
    }

    pub fn default_pack() -> Self {
        Self {
            rules: vec![
                PackRule {
                    effect: DEFAULT_EFFECT.into(),
                    borne_by: Bearer::Embodied,
                    form: MarkForm::SurfaceInscription,
                    stroke: Glyph::Slashes,
                    color: [255, 115, 51, 255],
                    cost: CostShape::PerUse {
                        unit: unit(VOXEL_UNIT, "removed voxels"),
                    },
                    citation: "the living part expressing it, read off the phenotype                         against the expression table at this canon revision"
                        .into(),
                },
                PackRule {
                    effect: DEFAULT_EFFECT.into(),
                    borne_by: Bearer::Journeyed,
                    form: MarkForm::SustainedEmission,
                    stroke: Glyph::Quotes,
                    color: [255, 191, 77, 255],
                    cost: CostShape::WhileSustained {
                        unit: unit(MASS_UNIT, "milligrams"),
                    },
                    citation: "the journey's first acquisition                         mesocosm.trial/{baseline}/{post}/history/{sequence} and its canon revision"
                        .into(),
                },
            ],
        }
    }

    pub fn default_declarations() -> EffectPackSpec {
        EffectPackSpec {
            version: SCHEMA_VERSION,
            id: "mesocosm:default-effect-pack".into(),
            revision: 1,
            declarations: vec![EffectDeclaration {
                effect: DEFAULT_EFFECT.into(),
                display: "#".into(),
                behaviour: BehaviourKind::Inscribe,
                receiver: ReceiverClass::Terrain,
                cost: CostShape::PerUse {
                    unit: unit(VOXEL_UNIT, "removed voxels"),
                },
                explanation: "{actor} returns {effect} on {receiver} for {amount} {unit}".into(),
            }],
            limits: Default::default(),
        }
    }

    pub fn rules(&self) -> &[PackRule] {
        &self.rules
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.rules.is_empty() {
            return Err("effect pack table requires at least one rule".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for rule in &self.rules {
            if rule.effect.is_empty() || rule.citation.is_empty() {
                return Err("pack rule requires an effect ID and a citation".into());
            }
            if !seen.insert((rule.effect.as_str(), rule.borne_by)) {
                return Err(format!(
                    "duplicate pack rule for {} borne by {:?}",
                    rule.effect, rule.borne_by
                ));
            }
        }
        Ok(())
    }

    pub fn validate_against(&self, pack: &wing_glyphs::EffectPack) -> Result<(), String> {
        self.validate()?;
        for rule in &self.rules {
            if pack.declaration(&rule.effect).is_none() {
                return Err(format!("effect pack declares no {}", rule.effect));
            }
        }
        Ok(())
    }

    pub fn rule(&self, effect: &str, borne_by: Bearer) -> Option<&PackRule> {
        self.rules
            .iter()
            .find(|r| r.effect == effect && r.borne_by == borne_by)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn resolve(
        &self,
        effect: &str,
        owned: bool,
        borne_by: Bearer,
        at: [i32; 3],
        to: Option<[i32; 3]>,
        anchor: Option<PartId>,
        amount: Amount,
    ) -> Result<MarkRequest, Refusal> {
        if !owned {
            return Err(Refusal::NotAcquired {
                effect: effect.to_owned(),
            });
        }
        let rule = self.rule(effect, borne_by).ok_or(Refusal::NoRule {
            effect: effect.to_owned(),
        })?;
        let scale_permille = amount.scale_permille();
        let lifetime_ticks = match rule.cost {
            CostShape::Free | CostShape::PerUse { .. } => BASE_LIFETIME_TICKS,
            CostShape::WhileSustained { .. } => {
                BASE_LIFETIME_TICKS
                    + ((scale_permille - BASE_SCALE_PERMILLE) * SUSTAINED_LIFETIME_SPAN
                        / SCALE_SPAN_PERMILLE)
            },
        };
        let explanation = format!(
            "{:?} borne by {:?} returns as {:?}; cited to {}. {} {} sets scale {}‰ over {} ticks.",
            rule.stroke,
            borne_by,
            rule.form,
            rule.citation,
            amount.magnitude(),
            if amount.unit().is_empty() {
                "(no metered amount)"
            } else {
                amount.unit()
            },
            scale_permille,
            lifetime_ticks
        );
        Ok(MarkRequest {
            form: rule.form,
            stroke: rule.stroke,
            color: rule.color,
            at,
            to: if rule.form == MarkForm::PathTrail {
                to
            } else {
                None
            },
            anchor: (rule.borne_by == Bearer::Embodied)
                .then_some(anchor)
                .flatten(),
            scale_permille,
            lifetime_ticks,
            explanation,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn resolve_for_glyph(
        &self,
        canon: &Canon,
        glyph: &str,
        owned: bool,
        borne_by: Bearer,
        at: [i32; 3],
        to: Option<[i32; 3]>,
        anchor: Option<PartId>,
        amount: Amount,
    ) -> Result<MarkRequest, Refusal> {
        let effect = canon.effect(glyph).ok_or(Refusal::NoRule {
            effect: glyph.to_owned(),
        })?;
        self.resolve(effect, owned, borne_by, at, to, anchor, amount)
    }
}

impl Default for EffectPackTable {
    fn default() -> Self {
        Self::default_pack()
    }
}

#[cfg(test)]
mod tests;
