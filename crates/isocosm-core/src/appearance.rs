use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const MOST_LAYERS: usize = 16;
pub const MOST_COLOURS: usize = 32;
pub const LAYER_NAME_LIMIT: usize = 48;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TokenAppearance {
    #[serde(default)]
    pub layers: BTreeMap<String, String>,
    #[serde(default, with = "indexed")]
    pub palette: BTreeMap<u8, [u8; 3]>,
}

mod indexed {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    type Colours = BTreeMap<u8, [u8; 3]>;

    pub(super) fn serialize<S: Serializer>(colours: &Colours, to: S) -> Result<S::Ok, S::Error> {
        to.collect_map(colours.iter().map(|(index, colour)| (index.to_string(), colour)))
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Colours, D::Error> {
        let held = BTreeMap::<String, [u8; 3]>::deserialize(from)?;
        let indexed = held.into_iter().map(|(index, colour)| Ok((index.parse::<u8>()?, colour)));
        indexed.collect::<Result<_, std::num::ParseIntError>>().map_err(D::Error::custom)
    }
}

impl TokenAppearance {
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty() && self.palette.is_empty()
    }

    pub fn check(&self) -> Result<(), String> {
        let named = |name: &str| {
            name.len() <= LAYER_NAME_LIMIT
                && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_'))
        };
        if self.layers.len() > MOST_LAYERS || self.palette.len() > MOST_COLOURS {
            return Err("that look has too many parts".into());
        }
        if self.layers.iter().any(|(slot, layer)| slot.is_empty() || !named(slot) || !named(layer)) {
            return Err("that look names a part that cannot be read".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_is_bounded_and_plainly_named() {
        let mut look = TokenAppearance::default();
        look.layers.insert("hair".into(), "hair:long".into());
        look.layers.insert("body".into(), String::new());
        look.palette.insert(0, [1, 2, 3]);
        assert_eq!(look.check(), Ok(()));
        look.layers.insert("hair".into(), "hair long".into());
        assert!(look.check().is_err());
        look.layers.insert("hair".into(), "x".repeat(LAYER_NAME_LIMIT + 1));
        assert!(look.check().is_err());
        let mut many = TokenAppearance::default();
        for index in 0..=MOST_LAYERS {
            many.layers.insert(format!("slot{index}"), String::new());
        }
        assert!(many.check().is_err());
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Wrapped {
        name: String,
        #[serde(flatten)]
        look: TokenAppearance,
    }

    #[test]
    fn a_look_reads_back_inside_a_flattened_record() {
        let mut look = TokenAppearance::default();
        look.palette.insert(7, [10, 20, 30]);
        let text = serde_json::to_string(&look).unwrap();
        assert_eq!(text, r#"{"layers":{},"palette":{"7":[10,20,30]}}"#);
        assert_eq!(serde_json::from_str::<TokenAppearance>(&text).unwrap(), look);
        let wrapped = Wrapped { name: "Ada".into(), look };
        let text = serde_json::to_string(&wrapped).unwrap();
        assert_eq!(serde_json::from_str::<Wrapped>(&text).unwrap(), wrapped);
    }
}
