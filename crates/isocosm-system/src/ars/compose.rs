//! Compose selected edition files before checking their cross-book references.
use isocosm_campaign::EditionPack;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use toml::{Table, Value};

pub(super) fn read<T: DeserializeOwned>(packs: &[&EditionPack], kind: &str) -> Result<T, String> {
    let mut merged = Table::new();
    let mut origins = BTreeMap::new();
    for pack in packs {
        for (file, text) in pack.record_files(kind) {
            let source = format!("{}/{file}", pack.id());
            let mut fields: Table = toml::from_str(text).map_err(|e| format!("{source}: {e}"))?;
            if fields.remove("version").and_then(|v| v.as_integer()) != Some(1) {
                return Err(format!("{source}: unsupported Ars {kind} version"));
            }
            for (field, value) in fields {
                match value {
                    Value::Array(rows) => {
                        let output = merged
                            .entry(&field)
                            .or_insert_with(|| Value::Array(Vec::new()))
                            .as_array_mut()
                            .ok_or_else(|| format!("{source}: expected {field} records"))?;
                        for row in rows {
                            let id = row
                                .get("id")
                                .and_then(Value::as_str)
                                .filter(|id| !id.trim().is_empty())
                                .ok_or_else(|| format!("{source}: {field} requires a record ID"))?;
                            claim(&mut origins, &field, id, &source)?;
                            output.push(row);
                        }
                    },
                    Value::Table(entries) if field == "step" => {
                        let output = merged
                            .entry(&field)
                            .or_insert_with(|| Value::Table(Table::new()))
                            .as_table_mut()
                            .ok_or_else(|| format!("{source}: expected step labels"))?;
                        for (key, value) in entries {
                            claim(&mut origins, &field, &key, &source)?;
                            output.insert(key, value);
                        }
                    },
                    value => {
                        claim(&mut origins, &field, "", &source)?;
                        merged.insert(field, value);
                    },
                }
            }
        }
    }
    merged.insert("version".into(), Value::Integer(1));
    Value::Table(merged)
        .try_into()
        .map_err(|e| format!("selected Ars {kind}: {e}"))
}

fn claim(
    origins: &mut BTreeMap<(String, String), String>,
    group: &str,
    id: &str,
    source: &str,
) -> Result<(), String> {
    if let Some(first) = origins.insert((group.into(), id.into()), source.into()) {
        return Err(format!(
            "conflicting Ars {group} {id} in {first} and {source}"
        ));
    }
    Ok(())
}
