use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub key: String,
    pub name: String,
    pub category: String,
    pub cost: String,
    pub weight: String,
    pub detail: String,
    pub desc: String,
}

pub fn srd_items() -> Vec<Item> {
    srd_records("items")
}

pub(crate) fn srd_records<T: serde::de::DeserializeOwned>(kind: &str) -> Vec<T> {
    let texts = isocosm_campaign::bundled_records("5e-srd", kind).unwrap_or_default();
    let parsed = texts.first().and_then(|text| {
        let mut table: toml::Table = toml::from_str(text).ok()?;
        table.remove(kind)?.try_into().ok()
    });
    parsed.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_load_and_read() {
        let items = srd_items();
        assert!(
            items.len() > 50,
            "vendored equipment should be the full SRD set"
        );
        let sword = items.iter().find(|i| i.key == "longsword").unwrap();
        assert_eq!(sword.category, "Weapon");
        assert!(sword.detail.contains("1d8"));
    }
}
