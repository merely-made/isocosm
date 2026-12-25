use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use cosmograph_host::file_save::{self, PublicationError};
use serde::{Deserialize, Serialize};

use super::{AcceptedRecord, Checkpoint};

const WHOLE_FILE_FORMAT: u16 = 1;
pub(super) const APPENDED_FORMAT: u16 = 2;
const MOST_RECORDS_BETWEEN_CHECKPOINTS: usize = 4_096;
pub const DEFAULT_MAX_LEDGER_BYTES: usize = 64 * 1_048_576;
pub const LOCK_ENDING: &str = ".lock";
pub const HISTORY_ENDING: &str = ".history";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FamilyLedgerLimits {
    pub max_bytes: usize,
}

impl Default for FamilyLedgerLimits {
    fn default() -> Self {
        Self {
            max_bytes: DEFAULT_MAX_LEDGER_BYTES,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct LedgerHead {
    pub format: u16,
    pub checkpoint: Checkpoint,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    compacted: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub records: Vec<AcceptedRecord>,
}

#[derive(Clone, Debug)]
pub(super) struct LedgerSnapshot {
    pub checkpoint: Checkpoint,
    pub records: Vec<AcceptedRecord>,
}

pub(super) struct FileLedger {
    path: PathBuf,
    _lock: File,
    limits: FamilyLedgerLimits,
    uncertain: bool,
    appendable: bool,
    appended_bytes: usize,
    #[cfg(test)]
    fail_confirmation_once: bool,
}

impl FileLedger {
    pub(super) fn create(
        path: impl AsRef<Path>,
        checkpoint: Checkpoint,
        limits: FamilyLedgerLimits,
    ) -> Result<Self, String> {
        let path = path.as_ref().to_path_buf();
        let mut ledger = Self::lock(path, limits)?;
        if ledger.path.exists() {
            return Err("family ledger already exists; resume it instead".into());
        }
        checkpoint.validate()?;
        ledger.replace(checkpoint, false, &[])?;
        Ok(ledger)
    }

    pub(super) fn open(
        path: impl AsRef<Path>,
        limits: FamilyLedgerLimits,
    ) -> Result<(Self, LedgerSnapshot), String> {
        let mut ledger = Self::lock(path.as_ref().to_path_buf(), limits)?;
        let bytes = std::fs::read(&ledger.path).map_err(|error| error.to_string())?;
        let head_end = bytes.iter().position(|&byte| byte == b'\n');
        let head: LedgerHead = serde_json::from_slice(&bytes[..head_end.unwrap_or(bytes.len())])
            .map_err(|error| error.to_string())?;
        let records = match head.format {
            WHOLE_FILE_FORMAT => head.records,
            APPENDED_FORMAT => {
                let head_end = head_end.ok_or("family ledger head is incomplete")? + 1;
                let whole = bytes
                    .iter()
                    .rposition(|&byte| byte == b'\n')
                    .map_or(head_end, |index| index + 1);
                if whole < bytes.len() {
                    OpenOptions::new()
                        .write(true)
                        .open(&ledger.path)
                        .and_then(|file| {
                            file.set_len(whole as u64)?;
                            file.sync_all()
                        })
                        .map_err(|error| error.to_string())?;
                }
                ledger.appendable = true;
                ledger.appended_bytes = whole - head_end;
                read_lines(&bytes[head_end..whole])?
            },
            _ => return Err("unsupported family ledger format".into()),
        };
        if !head.compacted
            && head.checkpoint.sequence != 0
            && !head
                .checkpoint
                .world
                .sections
                .contains_key(super::handoff::LEASE_SECTION)
        {
            return Err(
                "family ledger anchor is not its initial or accepted handoff checkpoint".into(),
            );
        }
        head.checkpoint.validate()?;
        Ok((
            ledger,
            LedgerSnapshot {
                checkpoint: head.checkpoint,
                records,
            },
        ))
    }

    pub(super) fn lock(path: PathBuf, limits: FamilyLedgerLimits) -> Result<Self, String> {
        if limits.max_bytes == 0 {
            return Err("family ledger byte limit must be nonzero".into());
        }
        let mut lock_name = path
            .file_name()
            .ok_or("family ledger path has no file name")?
            .to_os_string();
        lock_name.push(LOCK_ENDING);
        let lock_path = path.with_file_name(lock_name);
        let lock = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open(lock_path)
            .map_err(|error| error.to_string())?;
        lock.try_lock()
            .map_err(|error| format!("family ledger already has a writer: {error}"))?;
        Ok(Self {
            path,
            _lock: lock,
            limits,
            uncertain: false,
            appendable: false,
            appended_bytes: 0,
            #[cfg(test)]
            fail_confirmation_once: false,
        })
    }

    pub(super) fn ensure_confirmed(&self) -> Result<(), String> {
        if self.uncertain {
            return Err(
                "family ledger publication was uncertain; close and reopen the table".into(),
            );
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn fail_confirmation_once(&mut self) {
        self.fail_confirmation_once = true;
    }

    pub(super) fn replace(
        &mut self,
        checkpoint: Checkpoint,
        compacted: bool,
        records: &[AcceptedRecord],
    ) -> Result<(), String> {
        self.ensure_confirmed()?;
        let mut bytes = line(&LedgerHead {
            format: APPENDED_FORMAT,
            checkpoint,
            compacted,
            records: Vec::new(),
        })?;
        let head_length = bytes.len();
        for record in records {
            bytes.extend(line(record)?);
        }
        let published = file_save::replace_durable(&self.path, &bytes);
        self.settle(published)?;
        self.appendable = true;
        self.appended_bytes = bytes.len() - head_length;
        Ok(())
    }

    fn append(&mut self, record: &AcceptedRecord) -> Result<(), String> {
        self.ensure_confirmed()?;
        self.extend(&line(record)?)
    }

    pub(super) fn extend(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.ensure_confirmed()?;
        if !self.appendable {
            return Err("this campaign was saved by an earlier build; open it once first".into());
        }
        let published = append_durable(&self.path, bytes);
        self.settle(published)?;
        self.appended_bytes += bytes.len();
        Ok(())
    }

    fn settle(&mut self, published: Result<(), PublicationError>) -> Result<(), String> {
        #[cfg(test)]
        let published = published.and_then(|()| {
            if std::mem::take(&mut self.fail_confirmation_once) {
                return Err(PublicationError::Uncertain(std::io::Error::other(
                    "forced confirmation failure",
                )));
            }
            Ok(())
        });
        match published {
            Ok(()) => Ok(()),
            Err(PublicationError::NotPublished(error)) => {
                Err(format!("family ledger replacement failed: {error}"))
            },
            Err(PublicationError::Uncertain(error)) => {
                self.uncertain = true;
                Err(format!(
                    "family ledger publication uncertain; close and reopen the table: {error}"
                ))
            },
        }
    }

    /// Adds every record the file holds to its history, before it is replaced.
    pub(super) fn retire(&self) -> Result<(), String> {
        let bytes = std::fs::read(&self.path).map_err(|error| error.to_string())?;
        let head_end = bytes
            .iter()
            .position(|&byte| byte == b'\n')
            .map_or(bytes.len(), |at| at + 1);
        self.add_to_history(&bytes[head_end..])
    }

    fn add_to_history(&self, retired: &[u8]) -> Result<(), String> {
        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(history_path(&self.path))
            .map_err(|error| error.to_string())?;
        file.write_all(b"\n")
            .and_then(|()| file.write_all(retired))
            .and_then(|()| file.sync_all())
            .map_err(|error| format!("family ledger history was not written: {error}"))
    }

    fn checkpoint_due(&self, records: usize) -> bool {
        records > 0
            && (records >= MOST_RECORDS_BETWEEN_CHECKPOINTS
                || self.appended_bytes >= self.limits.max_bytes / 4)
    }
}

pub(super) fn history_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(HISTORY_ENDING);
    path.with_file_name(name)
}

/// The retired records that lead to a file's checkpoint, oldest first, with
/// their lines. A history can also hold play that was set aside, so each is
/// found by the digest that follows it.
pub(super) fn retired(
    path: &Path,
    checkpoint: &Checkpoint,
) -> Result<Vec<(AcceptedRecord, Vec<u8>)>, String> {
    let history = history_path(path);
    if checkpoint.sequence == 0 || !history.exists() {
        return Ok(Vec::new());
    }
    let bytes = std::fs::read(history).map_err(|error| error.to_string())?;
    let lines = bytes.split_inclusive(|&byte| byte == b'\n');
    let mut held: BTreeMap<String, (AcceptedRecord, &[u8])> = lines
        .filter_map(|text| {
            let record: AcceptedRecord = serde_json::from_slice(text).ok()?;
            Some((record.digest.clone(), (record, text)))
        })
        .collect();
    let mut chain = Vec::new();
    let mut digest = checkpoint.parent_digest.clone();
    while let Some((record, text)) = held.remove(&digest) {
        digest.clone_from(&record.parent_digest);
        chain.push((record, text.to_vec()));
    }
    chain.reverse();
    Ok(chain)
}

pub(super) fn line(value: &impl Serialize) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub(super) fn read_lines(bytes: &[u8]) -> Result<Vec<AcceptedRecord>, String> {
    bytes
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice(line).map_err(|error| error.to_string()))
        .collect()
}

fn append_durable(path: &Path, bytes: &[u8]) -> Result<(), PublicationError> {
    let mut file = OpenOptions::new()
        .append(true)
        .open(path)
        .map_err(PublicationError::NotPublished)?;
    let before = file
        .metadata()
        .map_err(PublicationError::NotPublished)?
        .len();
    if let Err(error) = file.write_all(bytes) {
        return Err(match file.set_len(before).and_then(|()| file.sync_all()) {
            Ok(()) => PublicationError::NotPublished(error),
            Err(_) => PublicationError::Uncertain(error),
        });
    }
    file.sync_data().map_err(PublicationError::Uncertain)
}

pub(super) struct DurableState {
    pub storage: FileLedger,
    pub snapshot: LedgerSnapshot,
}

impl DurableState {
    pub(super) fn append(&mut self, record: &AcceptedRecord) -> Result<(), String> {
        if self.storage.appendable {
            self.storage.append(record)?;
        } else {
            let mut records = self.snapshot.records.clone();
            records.push(record.clone());
            self.storage
                .replace(self.snapshot.checkpoint.clone(), false, &records)?;
        }
        self.snapshot.records.push(record.clone());
        Ok(())
    }

    pub(super) fn checkpoint_due(&self) -> bool {
        self.storage.checkpoint_due(self.snapshot.records.len())
    }

    pub(super) fn compact(&mut self, checkpoint: Checkpoint) -> Result<(), String> {
        self.storage.ensure_confirmed()?;
        checkpoint.validate()?;
        let mut retired = Vec::new();
        for record in &self.snapshot.records {
            retired.extend(line(record)?);
        }
        self.storage.add_to_history(&retired)?;
        self.storage.replace(checkpoint.clone(), true, &[])?;
        self.snapshot = LedgerSnapshot {
            checkpoint,
            records: Vec::new(),
        };
        Ok(())
    }

    pub(super) fn suffix_after(&self, sequence: u64) -> Result<Vec<AcceptedRecord>, String> {
        self.storage.ensure_confirmed()?;
        let anchor = self.snapshot.checkpoint.sequence;
        let latest = self
            .snapshot
            .records
            .last()
            .map_or(anchor, |record| record.sequence);
        let outside = || "family ledger cursor is outside its retained sequence".to_owned();
        if sequence > latest {
            return Err(outside());
        }
        let mut suffix = Vec::new();
        if sequence < anchor {
            let retired = retired(&self.storage.path, &self.snapshot.checkpoint)?;
            let retired: Vec<_> = retired
                .into_iter()
                .map(|(record, _)| record)
                .filter(|record| record.sequence > sequence)
                .collect();
            if retired.len() as u64 != anchor - sequence {
                return Err(outside());
            }
            suffix.extend(retired);
        }
        suffix.extend(
            self.snapshot
                .records
                .iter()
                .filter(|record| record.sequence > sequence)
                .cloned(),
        );
        Ok(suffix)
    }
}
