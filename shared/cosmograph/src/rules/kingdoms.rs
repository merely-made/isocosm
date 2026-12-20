use super::Rules;
use crate::schema::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kingdoms {
    pub weights: BTreeMap<Key, BTreeMap<Key, [u32; 2]>>,
}

impl Default for Kingdoms {
    fn default() -> Self {
        let line = |kingdom: &str, weights: &[(&str, [u32; 2])]| {
            let named = weights.iter().map(|(f, w)| (format!("function:{f}"), *w));
            (kingdom.to_string(), named.collect())
        };
        Kingdoms {
            weights: BTreeMap::from([
                line("kingdom:flora", &[("fix", [1, 2]), ("store", [1, 2]), ("contract", [2, 1])]),
                line("kingdom:fauna", &[("contract", [1, 2]), ("sense", [1, 2]), ("fix", [2, 1])]),
                line("kingdom:myco", &[("secrete", [1, 2]), ("conduct", [1, 2])]),
            ]),
        }
    }
}

impl Kingdoms {
    pub fn validate(&self, rules: &Rules) -> crate::Result<()> {
        for (kingdom, named) in &self.weights {
            for (function, [_, of]) in named {
                if *of == 0 {
                    return Err(format!("{kingdom} weighs {function} over nought"));
                }
                if !rules.functions.contains_key(function) {
                    return Err(format!("{kingdom} weighs {function}, outside the catalogue"));
                }
            }
        }
        Ok(())
    }
}

const SCALE: u128 = 1 << 16;

pub fn weighed(rules: &Rules, kingdom: &str, part: &Part, price: u128) -> u128 {
    let Some(named) = rules.kingdoms.as_ref().and_then(|k| k.weights.get(kingdom)) else {
        return price;
    };
    let cells: u128 = part.cells.values().map(|n| u128::from(*n)).sum();
    if cells == 0 {
        return price;
    }
    let scaled: u128 = part
        .cells
        .iter()
        .map(|(f, n)| {
            let [top, of] = named.get(f).copied().unwrap_or([1, 1]);
            u128::from(*n) * u128::from(top) * SCALE / u128::from(of.max(1))
        })
        .sum();
    let (top, of) = (price.saturating_mul(scaled), cells * SCALE);
    top.saturating_mul(2).saturating_add(of - 1) / (2 * of)
}

#[cfg(test)]
mod tests;
