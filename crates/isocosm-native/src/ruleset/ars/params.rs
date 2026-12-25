use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum Param {
    Flag(bool),
    Number(i64),
    Words(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Params(BTreeMap<String, Param>);

impl Params {
    pub(crate) fn read(payload: &[u8]) -> Result<Self, String> {
        if payload.is_empty() {
            return Ok(Self::default());
        }
        chirograph::wire::decode(payload).map_err(|_| "fill in the form first".to_owned())
    }

    pub(super) fn flag(&self, key: &str) -> bool {
        matches!(self.0.get(key), Some(Param::Flag(true)))
    }

    pub(super) fn number(&self, key: &str, otherwise: i64, least: i64, most: i64) -> i64 {
        match self.0.get(key) {
            Some(Param::Number(n)) => (*n).clamp(least, most),
            _ => otherwise,
        }
    }

    pub(crate) fn words(&self, key: &str) -> &str {
        match self.0.get(key) {
            Some(Param::Words(w)) => w.trim(),
            _ => "",
        }
    }

    pub(super) fn required(&self, key: &str, what: &str) -> Result<&str, String> {
        let words = self.words(key);
        if words.is_empty() { Err(format!("choose {what}")) } else { Ok(words) }
    }
}
