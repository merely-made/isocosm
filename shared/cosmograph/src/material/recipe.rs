use crate::{
    Result,
    arrival::Arrival,
    rules::{AccountKind, Rules},
    schema::{Id, Key, Ledger, Lineage, Method},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub lineage: Key,
    pub scale: Key,
    pub stocks: Ledger,
}

impl Recipe {
    fn shape(&self) -> Result<()> {
        crate::validation::key(&self.lineage)?;
        crate::validation::key(&self.scale)?;
        if !self.scale.starts_with("scale:") {
            return Err("material output needs an authored scale key".into());
        }
        if self.stocks.is_empty() || self.stocks.values().any(|amount| *amount == 0) {
            return Err("material recipe needs exact positive source stocks".into());
        }
        for key in self.stocks.keys() {
            crate::validation::key(key)?;
        }
        Ok(())
    }

    pub fn validate(&self, rules: &Rules) -> Result<()> {
        self.shape()?;
        for key in self.stocks.keys() {
            if !matches!(rules.accounts.get(key), Some(AccountKind::Matter { .. })) {
                return Err(format!("material recipe stock {key} is not declared matter"));
            }
        }
        Ok(())
    }

    pub fn validate_lineages(&self, lineages: &BTreeMap<Key, Lineage>) -> Result<()> {
        if !lineages.contains_key(&self.lineage) {
            return Err(format!("material recipe has no output lineage {}", self.lineage));
        }
        Ok(())
    }

    pub fn arrival(&self, site: Id) -> Result<Arrival> {
        self.shape()?;
        if self.scale != "scale:meso" {
            return Err("native arrival cannot retain this material recipe scale".into());
        }
        Ok(Arrival {
            lineage: self.lineage.clone(),
            site,
            method: Method::Inert,
            accounts: self.stocks.clone(),
            traits: Default::default(),
            skills: Default::default(),
            disposition: [0; 5],
            character: None,
        })
    }
}
