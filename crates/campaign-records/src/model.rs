use serde::{Deserialize, Serialize};
use serde_json::Value;

const MOST_BETWEEN: usize = 4_096;
const LONGEST_NAME: usize = 512;

/// A place in a campaign's history: how many records led there, and the
/// digest that names them all.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub sequence: u64,
    pub digest: String,
}

/// Bytes kept in the domain's media.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub reference: Value,
    pub sha256: String,
    pub bytes: u64,
}

/// Which device took the campaign to a point, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Played {
    pub device: String,
    pub at_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    pub name: String,
    pub away: bool,
    pub set_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    pub at: Point,
    pub played: Played,
    pub body: Body,
}

/// Accepted records from one point to another. `between` lists the points a
/// device may stand at inside it. The body goes once a later start covers it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub after: Point,
    pub to: Point,
    pub between: Vec<Point>,
    pub played: Played,
    pub body: Option<Body>,
}

/// The end of a branch the person did not go on with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aside {
    pub end: Point,
    pub set_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Open {
    pub name: String,
    pub at: Point,
    pub since_ms: u64,
}

pub(crate) fn hex(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn named(name: &str) -> Result<(), &'static str> {
    match name.trim().is_empty() || name.len() > LONGEST_NAME {
        true => Err("a name is empty or too long"),
        false => Ok(()),
    }
}

impl Point {
    fn check(&self) -> Result<(), &'static str> {
        match hex(&self.digest, 64) {
            true => Ok(()),
            false => Err("a digest is malformed"),
        }
    }
}

impl Body {
    fn check(&self) -> Result<(), &'static str> {
        match !self.reference.is_null() && hex(&self.sha256, 64) && self.bytes > 0 {
            true => Ok(()),
            false => Err("a body is not named"),
        }
    }
}

impl Campaign {
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        named(&self.name)
    }
}

impl Start {
    pub(crate) fn check(&self) -> Result<&Self, &'static str> {
        named(&self.played.device)?;
        self.at.check().and(self.body.check()).map(|()| self)
    }
}

impl Part {
    pub(crate) fn check(&self) -> Result<&Self, &'static str> {
        named(&self.played.device)?;
        self.body.as_ref().map_or(Ok(()), Body::check)?;
        if self.between.len() > MOST_BETWEEN {
            return Err("a part lists too many points");
        }
        let mut last = &self.after;
        last.check()?;
        for point in self.between.iter().chain([&self.to]) {
            point.check()?;
            if point.sequence <= last.sequence {
                return Err("a part does not move forward");
            }
            last = point;
        }
        Ok(self)
    }
}

impl Aside {
    pub(crate) fn check(&self) -> Result<&Self, &'static str> {
        self.end.check().map(|()| self)
    }
}

impl Open {
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        named(&self.name).and(self.at.check())
    }
}
