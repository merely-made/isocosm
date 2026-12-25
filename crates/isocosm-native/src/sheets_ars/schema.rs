use serde_json::{Map, Value, json};

pub(super) type Property = (&'static str, Value);

pub(super) fn object(properties: Vec<Property>, required: &[&str]) -> String {
    let order: Vec<&str> = properties.iter().map(|(key, _)| *key).collect();
    let order = json!(order);
    let properties: Map<String, Value> = properties.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
    json!({"type": "object", "x-order": order, "required": required, "properties": properties}).to_string()
}

pub(super) fn choice(title: &str, options: impl IntoIterator<Item = (String, String)>) -> Value {
    let (ids, labels): (Vec<String>, Vec<String>) = options.into_iter().unzip();
    json!({"type": "string", "title": title, "enum": ids, "x-labels": labels})
}

pub(super) fn number(title: &str, least: i64, most: i64, default: i64) -> Value {
    json!({"type": "integer", "title": title, "minimum": least, "maximum": most, "default": default})
}

pub(super) fn flag(title: &str) -> Value {
    json!({"type": "boolean", "title": title, "default": false})
}

pub(super) fn words(title: &str) -> Value {
    json!({"type": "string", "title": title})
}
