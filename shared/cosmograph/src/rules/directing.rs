use super::Learning;
use crate::schema::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Inheritance {
    Fresh,
    #[default]
    Seeded,
    Lineage,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MovementTies {
    #[default]
    Identity,
    Seeded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceMemory {
    pub span: Tick,
    pub meal: u16,
    pub hurt: u16,
}

impl Default for PlaceMemory {
    fn default() -> Self {
        Self { span: 60, meal: 100, hurt: 600 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Directing {
    pub inheritance: Inheritance,
    pub fresh: i64,
    pub seed: i64,
    pub most: i64,
    pub step: i64,
    pub span: Tick,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub travel_through_decision: bool,
    #[serde(default = "one_hop", skip_serializing_if = "is_one_hop")]
    pub near_hops: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_memory: Option<PlaceMemory>,
    pub sway: i64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<Key, u128>,
    #[serde(default = "four")]
    pub variants: u32,
    #[serde(default, skip_serializing_if = "is_identity_movement_ties")]
    pub movement_ties: MovementTies,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub movement: Option<crate::directing::movement::Settings>,
    #[serde(default, skip_serializing_if = "PolicyVariation::is_none")]
    pub policy: PolicyVariation,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drift: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft: Option<Draft>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sheet: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regard: Option<Regard>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub learning: Option<Learning>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regard {
    pub gain: i64,
    pub loss: i64,
    pub per: u64,
    pub heritable: u32,
}

impl Default for Regard {
    fn default() -> Self {
        Self { gain: 1, loss: 2, per: 10, heritable: 500 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub share: [u32; 2],
}

impl Default for Draft {
    fn default() -> Self {
        Self { share: [1, 2] }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyVariation {
    pub founding: i16,
    pub expression: i16,
    pub candidates: u32,
}

impl PolicyVariation {
    fn is_none(&self) -> bool {
        *self == Self::default()
    }
}

fn is_identity_movement_ties(value: &MovementTies) -> bool {
    *value == MovementTies::Identity
}

fn four() -> u32 {
    4
}

fn one_hop() -> u32 { 1 }
fn is_one_hop(radius: &u32) -> bool { *radius == one_hop() }

impl Default for Directing {
    fn default() -> Self {
        Self {
            movement_ties: MovementTies::Identity,
            movement: None,
            inheritance: Inheritance::Seeded,
            fresh: 250,
            seed: 500,
            most: 1000,
            step: 50,
            span: 60,
            travel_through_decision: false,
            near_hops: one_hop(),
            place_memory: None,
            sway: 1000,
            slots: BTreeMap::new(),
            variants: four(),
            policy: PolicyVariation::default(),
            drift: false,
            draft: None,
            sheet: false,
            regard: None,
            learning: None,
        }
    }
}

impl Directing {
    pub fn inherit(&self, forebear: Option<i64>) -> i64 {
        let start = match (self.inheritance, forebear) {
            (_, None) | (Inheritance::Fresh, _) => self.fresh,
            (Inheritance::Seeded, Some(b)) => self.fresh + (b - self.fresh) * self.seed / 1000,
            (Inheritance::Lineage, Some(b)) => b,
        };
        start.clamp(0, self.most)
    }

    pub fn validate(&self) -> crate::Result<()> {
        let fits = |v: i64| (0..=self.most).contains(&v);
        if self.most <= 0 || !fits(self.fresh) || !(0..=1000).contains(&self.seed) {
            return Err("a bond's weights lie between nought and the most".into());
        }
        if !fits(self.step) || self.span == 0 || self.sway < 0 {
            return Err("invalid directing step, span or sway".into());
        }
        if self.place_memory.is_some_and(|memory| memory.span == 0) {
            return Err("place memory needs a positive span".into());
        }
        for level in self.slots.keys() {
            crate::validation::key(level)?;
        }
        if self.draft.is_some_and(|d| d.share[1] == 0) {
            return Err("the draft's share has a denominator of nought".into());
        }
        if self.regard.is_some_and(|r| r.per == 0 || r.heritable > 1000 || r.gain < 0 || r.loss < 0) {
            return Err("regard needs a per above nought, a heritable of at most 1000 and no negative gain or loss".into());
        }
        if let Some(movement) = &self.movement { movement.validate()?; }
        if let Some(learning) = &self.learning {
            learning.validate()?;
            if self.policy.is_none() {
                return Err("learning needs the policy gate set: a policy variation above nought".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inheritance_has_three_settings_and_seeds_by_default() {
        let mut d = Directing::default();
        assert_eq!(d.inheritance, Inheritance::Seeded);
        assert_eq!(d.inherit(None), 250);
        assert_eq!(d.inherit(Some(850)), 550);
        d.inheritance = Inheritance::Fresh;
        assert_eq!(d.inherit(Some(850)), 250);
        d.inheritance = Inheritance::Lineage;
        assert_eq!(d.inherit(Some(850)), 850);
        assert!(d.validate().is_ok());
        d.fresh = 2000;
        assert!(d.validate().is_err());
    }
}
