#![forbid(unsafe_code)]

mod chain;
mod model;

use mere::session::SessionGraph;
use mere_records::changes::{ByRecord, Fault, Look, check_all};
use mere_records::keyed::{Merging, Records, Sides, Vocabulary};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub use chain::{Chain, End, Route, Standing};
pub use model::{Aside, Body, Campaign, Open, Part, Played, Point, Start};

pub const DOMAIN: &str = "worlds";
pub const VOCABULARY: Vocabulary = Vocabulary {
    prefix: "mere://worlds/isocosm/",
    class: "https://mere.computer/ns/worlds#CampaignRecord",
    body: "https://mere.computer/ns/worlds#record",
};

const CAMPAIGN: &str = "campaign";
const START: &str = "start";
const PART: &str = "part";
const ASIDE: &str = "aside";
const OPEN: &str = "open";

/// The rules both the application and Djinn's guest hold campaigns to.
#[derive(Clone, Copy, Debug, Default)]
pub struct Campaigns;

impl Merging for Campaigns {
    fn validate(&self, records: &Records) -> Result<(), String> {
        validate(records)
    }

    fn by_record(&self) -> Option<&dyn ByRecord> {
        Some(self)
    }

    fn both_changed(&self, key: &str, sides: Sides<'_>) -> Option<Option<Value>> {
        let number = |name: &'static str| move |body: &Value| body.get(name)?.as_u64();
        match key.split('/').next()? {
            CAMPAIGN | ASIDE => Some(sides.latest(number("set_ms"))),
            OPEN => Some(sides.latest(number("since_ms"))),
            START => Some(sides.latest(|_| None)),
            // The part that reaches back furthest covers the others; of two
            // alike, the one that still has its body.
            PART => Some(sides.latest(|body| {
                let after = body.get("after")?.get("sequence")?.as_u64()?;
                let kept = body.get("body").is_some_and(|body| !body.is_null());
                Some((u64::MAX / 2).saturating_sub(after) * 2 + u64::from(kept))
            })),
            _ => None,
        }
    }
}

pub fn validate(records: &Records) -> Result<(), String> {
    check_all(&Campaigns, records)
}

impl ByRecord for Campaigns {
    fn check(
        &self,
        key: &str,
        _was: Option<&Value>,
        is: Option<&Value>,
        look: &Look<'_>,
    ) -> Result<(), Fault> {
        let mut names = key.split('/');
        let (kind, session, last, more) = (names.next(), names.next(), names.next(), names.next());
        let session = session.unwrap_or_default();
        let Some(body) = is else {
            if kind == Some(CAMPAIGN) {
                let kinds = [START, PART, ASIDE, OPEN].map(|kind| format!("{kind}/{session}/"));
                let left = look.part([], &kinds.each_ref().map(String::as_str))?;
                if let Some(left) = left.0.keys().next() {
                    return Err(unlisted(left).into());
                }
            }
            return Ok(());
        };
        if more.is_some() || !model::hex(session, 32) {
            return Err(format!("{key} names no campaign").into());
        }
        let listed = look.one(&format!("{CAMPAIGN}/{session}"))?;
        listed.ok_or_else(|| unlisted(key))?;
        let named = |point: &Point| last == Some(point.digest.as_str());
        let agrees = match kind {
            Some(CAMPAIGN) => parse::<Campaign>(key, body)?
                .check()
                .map(|()| last.is_none()),
            Some(START) => parse::<Start>(key, body)?
                .check()
                .map(|start| named(&start.at)),
            Some(PART) => parse::<Part>(key, body)?
                .check()
                .map(|part| named(&part.to)),
            Some(ASIDE) => parse::<Aside>(key, body)?
                .check()
                .map(|aside| named(&aside.end)),
            Some(OPEN) => parse::<Open>(key, body)?
                .check()
                .map(|()| last.is_some_and(|device| model::hex(device, 64))),
            _ => return Err(format!("{key} is not a campaign record").into()),
        };
        match agrees.map_err(|reason| format!("{key}: {reason}"))? {
            true => Ok(()),
            false => Err(format!("{key} does not match what it holds").into()),
        }
    }
}

fn unlisted(key: &str) -> String {
    format!("{key} belongs to a campaign that is not listed")
}

pub fn read<G: SessionGraph>(graph: &G) -> Result<Records, String> {
    VOCABULARY.read(graph)
}

pub fn campaigns(records: &Records) -> Result<Vec<(String, Campaign)>, String> {
    let held = records.of(CAMPAIGN);
    held.map(|(session, body)| Ok((session.to_owned(), parse(session, body)?)))
        .collect()
}

/// The devices that have a campaign open, by device.
pub fn open_on(records: &Records, session: &str) -> Result<Vec<(String, Open)>, String> {
    let held = records.of(OPEN).filter_map(|(id, body)| {
        let device = id.strip_prefix(session)?.strip_prefix('/')?;
        Some(parse(id, body).map(|open| (device.to_owned(), open)))
    });
    held.collect()
}

/// Identity of exactly the campaign record, not its mutable file name.
pub fn campaign_node(session: &str) -> String {
    let iri = format!("{}{CAMPAIGN}/{session}", VOCABULARY.prefix);
    mere::model::ResourceNode::for_term(&iri).id().to_string()
}

pub fn put_campaign(records: &mut Records, session: &str, held: &Campaign) -> Result<(), String> {
    write(records, format!("{CAMPAIGN}/{session}"), held)
}

pub fn put_start(records: &mut Records, session: &str, start: &Start) -> Result<(), String> {
    write(
        records,
        format!("{START}/{session}/{}", start.at.digest),
        start,
    )
}

pub fn put_part(records: &mut Records, session: &str, part: &Part) -> Result<(), String> {
    write(
        records,
        format!("{PART}/{session}/{}", part.to.digest),
        part,
    )
}

pub fn drop_start(records: &mut Records, session: &str, at: &Point) {
    records
        .0
        .remove(&format!("{START}/{session}/{}", at.digest));
}

pub fn drop_part(records: &mut Records, session: &str, to: &Point) {
    records.0.remove(&format!("{PART}/{session}/{}", to.digest));
}

pub fn put_aside(records: &mut Records, session: &str, aside: &Aside) -> Result<(), String> {
    write(
        records,
        format!("{ASIDE}/{session}/{}", aside.end.digest),
        aside,
    )
}

pub fn put_open(
    records: &mut Records,
    session: &str,
    device: &str,
    open: Option<&Open>,
) -> Result<(), String> {
    let key = format!("{OPEN}/{session}/{device}");
    match open {
        Some(open) => write(records, key, open),
        None => {
            records.0.remove(&key);
            Ok(())
        },
    }
}

fn write(records: &mut Records, key: String, held: &impl Serialize) -> Result<(), String> {
    let body = serde_json::to_value(held).map_err(|error| error.to_string())?;
    records.0.insert(key, body);
    Ok(())
}

fn parse<T: DeserializeOwned>(key: &str, body: &Value) -> Result<T, String> {
    serde_json::from_value(body.clone()).map_err(|error| format!("{key}: {error}"))
}

#[cfg(test)]
mod tests;
