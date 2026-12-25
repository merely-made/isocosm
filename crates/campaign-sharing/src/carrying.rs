use std::io::{Read, Write};

use campaign_records::{Body, Chain, Part, Played, Point, Route, Start};
use domain_store::RecordMere;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use isonetry::family::{ChainPoint, KeptPlay};
use sha2::{Digest, Sha256};

use crate::told;

const PART_BYTES: usize = 8 * 1024 * 1024;
const MOST_UNPACKED: u64 = 1024 * 1024 * 1024;

/// What a file adds to the records: a start when they cannot otherwise lead
/// to it, and the parts that follow.
#[derive(Default)]
pub(crate) struct Sent {
    pub start: Option<Start>,
    pub parts: Vec<Part>,
}

pub(crate) fn shared(point: &ChainPoint) -> Point {
    Point {
        sequence: point.sequence,
        digest: point.digest.clone(),
    }
}

fn in_file(point: &Point) -> ChainPoint {
    ChainPoint {
        sequence: point.sequence,
        digest: point.digest.clone(),
    }
}

fn hash(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(crate) fn store(mere: &impl RecordMere, bytes: &[u8]) -> Result<Body, String> {
    let mut packed = GzEncoder::new(Vec::new(), Compression::default());
    packed.write_all(bytes).map_err(told)?;
    let packed = packed.finish().map_err(told)?;
    let (sha256, bytes) = (hash(&packed), packed.len() as u64);
    Ok(Body {
        reference: mere.store(packed)?,
        sha256,
        bytes,
    })
}

pub(crate) fn fetch(mere: &impl RecordMere, body: &Body) -> Result<Vec<u8>, String> {
    let packed = mere.body(body.reference.clone())?;
    if hash(&packed) != body.sha256 {
        return Err("what arrived is not what was sent".into());
    }
    let mut bytes = Vec::new();
    let unpacked = GzDecoder::new(packed.as_slice());
    unpacked
        .take(MOST_UNPACKED)
        .read_to_end(&mut bytes)
        .map_err(told)?;
    Ok(bytes)
}

/// The points of a chain a file went through, oldest first.
fn passed(play: &KeptPlay, chain: &Chain) -> Result<Vec<Point>, String> {
    let mut passed = Vec::new();
    for point in chain.points().into_iter().rev() {
        if play.passed(&in_file(point))? {
            passed.push(point.clone());
        }
    }
    Ok(passed)
}

/// What the records lack of a file's play.
pub(crate) fn send(
    mere: &impl RecordMere,
    play: &KeptPlay,
    chain: &Chain,
    played: &Played,
) -> Result<Sent, String> {
    let known = passed(play, chain)?;
    let head = shared(&play.head());
    // Points another file can stand at go on being named.
    let reaches = known
        .last()
        .is_some_and(|last| chain.route(None, last).is_some());
    if let Some(last) = known.last().filter(|_| reaches) {
        let parts = parts(mere, play, last.clone(), &[], played);
        if parts.is_ok() || *last == head {
            return Ok(Sent {
                start: None,
                parts: parts?,
            });
        }
    }
    begin_again(mere, play, &known, played)
}

/// Sends the file's own checkpoint and everything after it, tied to what the
/// records already know.
pub(crate) fn begin_again(
    mere: &impl RecordMere,
    play: &KeptPlay,
    known: &[Point],
    played: &Played,
) -> Result<Sent, String> {
    let at = shared(play.start());
    let mut sent = Sent {
        start: Some(Start {
            at: at.clone(),
            played: played.clone(),
            body: store(mere, &play.start_bytes()?)?,
        }),
        parts: Vec::new(),
    };
    let before = known
        .iter()
        .rev()
        .find(|point| point.sequence <= at.sequence);
    if let Some(before) = before.filter(|before| **before != at) {
        sent.parts.push(Part {
            after: before.clone(),
            to: at.clone(),
            between: Vec::new(),
            played: played.clone(),
            body: None,
        });
    }
    sent.parts.extend(parts(mere, play, at, known, played)?);
    Ok(sent)
}

pub(crate) fn again(
    mere: &impl RecordMere,
    play: &KeptPlay,
    chain: &Chain,
    played: &Played,
) -> Result<Sent, String> {
    begin_again(mere, play, &passed(play, chain)?, played)
}

pub(crate) fn parts(
    mere: &impl RecordMere,
    play: &KeptPlay,
    mut at: Point,
    known: &[Point],
    played: &Played,
) -> Result<Vec<Part>, String> {
    let mut parts = Vec::new();
    loop {
        let (points, bytes) = play.after(at.sequence, PART_BYTES)?;
        let Some(to) = points.last().map(shared) else {
            return Ok(parts);
        };
        let between = known
            .iter()
            .filter(|point| at.sequence < point.sequence && point.sequence < to.sequence);
        parts.push(Part {
            after: at.clone(),
            to: to.clone(),
            between: between.cloned().collect(),
            played: played.clone(),
            body: Some(store(mere, &bytes)?),
        });
        at = to;
    }
}

/// The bytes a route names, start first.
pub(crate) fn fetched(
    mere: &impl RecordMere,
    route: &Route<'_>,
) -> Result<(Option<Vec<u8>>, Vec<Vec<u8>>), String> {
    let start = route
        .start
        .map(|start| fetch(mere, &start.body))
        .transpose()?;
    let bodies = route.parts.iter().filter_map(|part| part.body.as_ref());
    let parts = bodies
        .map(|body| fetch(mere, body))
        .collect::<Result<_, _>>()?;
    Ok((start, parts))
}
