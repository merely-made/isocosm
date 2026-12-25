use std::{
    fs::File,
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

use cosmograph::Execution;
use cosmograph_host::world::ReplicationSnapshot;

use super::{
    AcceptedRecord, Checkpoint, FamilyLedgerLimits, FamilyReplica, SessionId,
    ledger::{self, APPENDED_FORMAT, FileLedger, LedgerHead, line, read_lines},
};

const PEEKED: usize = 512;

/// A place in a campaign's chain of accepted records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainPoint {
    pub sequence: u64,
    pub digest: String,
}

struct Kept {
    point: ChainPoint,
    offset: u64,
    length: usize,
}

/// What a campaign's file has accepted, read without its lock, so that a
/// table being played can be copied from.
pub struct KeptPlay {
    path: PathBuf,
    opening: Vec<u8>,
    session: SessionId,
    start: ChainPoint,
    head_length: u64,
    records: Vec<Kept>,
    read_to: u64,
}

impl Checkpoint {
    fn point(&self) -> ChainPoint {
        let digest = match self.sequence {
            0 => &self.digest,
            _ => &self.parent_digest,
        };
        ChainPoint {
            sequence: self.sequence,
            digest: digest.clone(),
        }
    }
}

impl AcceptedRecord {
    fn point(&self) -> ChainPoint {
        ChainPoint {
            sequence: self.sequence,
            digest: self.digest.clone(),
        }
    }
}

fn told(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn opening(path: &Path) -> Result<Vec<u8>, String> {
    let mut opening = Vec::new();
    let file = File::open(path).map_err(told)?;
    file.take(PEEKED as u64)
        .read_to_end(&mut opening)
        .map_err(told)?;
    Ok(opening)
}

fn first_line(path: &Path) -> Result<(Vec<u8>, LedgerHead), String> {
    let mut first = Vec::new();
    let file = File::open(path).map_err(told)?;
    BufReader::new(file)
        .read_until(b'\n', &mut first)
        .map_err(told)?;
    let head = serde_json::from_slice(&first).map_err(told)?;
    Ok((first, head))
}

/// The campaign a file holds, from its first bytes when they say.
pub fn session_of(path: &Path) -> Result<SessionId, String> {
    let opening = opening(path)?;
    let text = String::from_utf8_lossy(&opening);
    let quick = text.split_once("\"session\":").and_then(|(_, rest)| {
        let id = rest.get(..=rest.find(']')?)?;
        serde_json::from_str(id).ok()
    });
    match quick {
        Some(session) => Ok(session),
        None => Ok(first_line(path)?.1.checkpoint.session),
    }
}

impl KeptPlay {
    pub fn read(path: &Path) -> Result<Self, String> {
        let opening = opening(path)?;
        let (first, head) = first_line(path)?;
        if head.format != APPENDED_FORMAT || first.last() != Some(&b'\n') {
            return Err("this campaign was saved by an earlier build; open it once first".into());
        }
        let mut play = Self {
            path: path.to_path_buf(),
            opening,
            session: head.checkpoint.session,
            start: head.checkpoint.point(),
            head_length: first.len() as u64,
            records: Vec::new(),
            read_to: first.len() as u64,
        };
        play.read_on()?;
        Ok(play)
    }

    /// Takes in what was accepted since. Says whether anything was.
    pub fn refresh(&mut self) -> Result<bool, String> {
        let before = self.head();
        let length = std::fs::metadata(&self.path).map_err(told)?.len();
        if length < self.read_to || opening(&self.path)? != self.opening {
            *self = Self::read(&self.path)?;
        } else if length > self.read_to {
            self.read_on()?;
        }
        Ok(self.head() != before)
    }

    fn read_on(&mut self) -> Result<(), String> {
        let mut file = File::open(&self.path).map_err(told)?;
        file.seek(SeekFrom::Start(self.read_to)).map_err(told)?;
        let mut lines = BufReader::new(file);
        loop {
            let mut bytes = Vec::new();
            lines.read_until(b'\n', &mut bytes).map_err(told)?;
            if bytes.last() != Some(&b'\n') {
                return Ok(());
            }
            let record: AcceptedRecord = serde_json::from_slice(&bytes).map_err(told)?;
            if record.sequence != self.head().sequence + 1 {
                return Err("the campaign file skips a record".into());
            }
            self.records.push(Kept {
                point: record.point(),
                offset: self.read_to,
                length: bytes.len(),
            });
            self.read_to += bytes.len() as u64;
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn session(&self) -> SessionId {
        self.session
    }

    pub fn start(&self) -> &ChainPoint {
        &self.start
    }

    pub fn head(&self) -> ChainPoint {
        let last = self.records.last();
        last.map_or(&self.start, |kept| &kept.point).clone()
    }

    /// Whether this file passed through a point, looking in what it retired
    /// when the point is older than its checkpoint.
    pub fn passed(&self, point: &ChainPoint) -> Result<bool, String> {
        if *point == self.start {
            return Ok(true);
        }
        if point.sequence >= self.start.sequence {
            return Ok(self.records.iter().any(|kept| kept.point == *point));
        }
        let retired = self.retired()?;
        let mut kept = retired.iter().map(|(record, _)| record);
        Ok(kept.any(|record| {
            record.point() == *point
                || (record.sequence == point.sequence + 1 && record.parent_digest == point.digest)
        }))
    }

    /// The checkpoint this file goes on from, as bytes `found_from` takes.
    pub fn start_bytes(&self) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        let file = File::open(&self.path).map_err(told)?;
        file.take(self.head_length)
            .read_to_end(&mut bytes)
            .map_err(told)?;
        self.unmoved()?;
        Ok(bytes)
    }

    /// The records after `sequence`, up to `most` bytes of them but at least
    /// one, with the points they pass and reach.
    pub fn after(&self, sequence: u64, most: usize) -> Result<(Vec<ChainPoint>, Vec<u8>), String> {
        let (mut points, mut bytes) = (Vec::new(), Vec::new());
        let fits = |length: usize, held: usize| held == 0 || held + length <= most;
        if sequence < self.start.sequence {
            for (record, text) in self.retired()? {
                if record.sequence <= sequence {
                    continue;
                }
                if record.sequence != sequence + 1 + points.len() as u64 {
                    return Err("the campaign's older records are not all here".into());
                }
                if !fits(text.len(), bytes.len()) {
                    return Ok((points, bytes));
                }
                points.push(record.point());
                bytes.extend(text);
            }
            if sequence + points.len() as u64 != self.start.sequence {
                return Err("the campaign's older records are not all here".into());
            }
        }
        let mut file = File::open(&self.path).map_err(told)?;
        for kept in &self.records {
            if kept.point.sequence <= sequence {
                continue;
            }
            if !fits(kept.length, bytes.len()) {
                break;
            }
            let mut text = vec![0; kept.length];
            file.seek(SeekFrom::Start(kept.offset)).map_err(told)?;
            file.read_exact(&mut text).map_err(told)?;
            points.push(kept.point.clone());
            bytes.extend(text);
        }
        self.unmoved()?;
        Ok((points, bytes))
    }

    /// Offsets mean nothing once the file has been rewritten under them.
    fn unmoved(&self) -> Result<(), String> {
        match opening(&self.path)? == self.opening {
            true => Ok(()),
            false => Err("the campaign file was rewritten while it was read".into()),
        }
    }

    fn retired(&self) -> Result<Vec<(AcceptedRecord, Vec<u8>)>, String> {
        ledger::retired(&self.path, &first_line(&self.path)?.1.checkpoint)
    }
}

fn started(start: &[u8]) -> Result<Checkpoint, String> {
    let head: LedgerHead = serde_json::from_slice(start).map_err(told)?;
    if head.format != APPENDED_FORMAT || !head.records.is_empty() {
        return Err("unsupported campaign start".into());
    }
    Ok(head.checkpoint)
}

/// The records after `from`, whatever the parts repeat before it.
fn following(parts: &[Vec<u8>], from: u64) -> Result<Vec<AcceptedRecord>, String> {
    let mut records = Vec::new();
    for part in parts {
        records.extend(read_lines(part)?);
    }
    records.retain(|record| record.sequence > from);
    records.dedup_by(|later, earlier| later == earlier);
    Ok(records)
}

/// Writes a campaign's file from a start and the parts that follow it, once
/// all of them replay. A file already there is replaced and what it held is
/// added to its history.
pub fn found_from(
    path: &Path,
    start: &[u8],
    parts: &[Vec<u8>],
    limits: FamilyLedgerLimits,
) -> Result<ChainPoint, String> {
    let checkpoint = started(start)?;
    let records = following(parts, checkpoint.sequence)?;
    FamilyReplica::install(checkpoint.clone(), &records, Execution::Grouped)?;
    let mut ledger = FileLedger::lock(path.to_path_buf(), limits)?;
    if path.exists() {
        if session_of(path)? != checkpoint.session {
            return Err("another campaign is saved there".into());
        }
        ledger.retire()?;
    }
    let point = records
        .last()
        .map_or_else(|| checkpoint.point(), AcceptedRecord::point);
    ledger.replace(checkpoint, true, &records)?;
    Ok(point)
}

/// Adds parts to the end of a campaign's file, once they replay from there.
pub fn go_on_from(
    path: &Path,
    parts: &[Vec<u8>],
    limits: FamilyLedgerLimits,
) -> Result<ChainPoint, String> {
    let (mut ledger, snapshot) = FileLedger::open(path, limits)?;
    let last = snapshot.records.last();
    let here = last.map_or_else(|| snapshot.checkpoint.point(), AcceptedRecord::point);
    let records = following(parts, here.sequence)?;
    let mut replica =
        FamilyReplica::install(snapshot.checkpoint, &snapshot.records, Execution::Grouped)?;
    let mut bytes = Vec::new();
    for record in &records {
        replica.apply(record.clone())?;
        bytes.extend(line(record)?);
    }
    if !bytes.is_empty() {
        ledger.extend(&bytes)?;
    }
    Ok(records.last().map_or(here, AcceptedRecord::point))
}

/// The world a start and its parts lead to.
pub fn world_from(start: &[u8], parts: &[Vec<u8>]) -> Result<ReplicationSnapshot, String> {
    let checkpoint = started(start)?;
    let records = following(parts, checkpoint.sequence)?;
    FamilyReplica::install(checkpoint, &records, Execution::Grouped)?.snapshot()
}
