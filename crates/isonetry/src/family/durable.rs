use std::path::Path;

use cosmograph::Execution;
use cosmograph_host::world::World;

#[cfg(feature = "family-net")]
use super::FamilyReplica;
use super::{
    FamilyHost, FamilyLedgerLimits, FamilyLimits, SessionId, checkpoint,
    ledger::{DurableState, FileLedger, LedgerSnapshot},
};

impl FamilyHost {
    pub fn create_file(
        path: impl AsRef<Path>,
        session: SessionId,
        world: World,
        limits: FamilyLimits,
        ledger_limits: FamilyLedgerLimits,
    ) -> Result<Self, String> {
        let world = world.into_exclusive()?;
        let snapshot = world.replication_snapshot()?;
        let checkpoint = checkpoint(session, 0, String::new(), snapshot).seal();
        let storage = FileLedger::create(path, checkpoint.clone(), ledger_limits)?;
        let durable = DurableState {
            storage,
            snapshot: LedgerSnapshot {
                checkpoint: checkpoint.clone(),
                records: Vec::new(),
            },
        };
        Self::attach_journal(session, world, 0, checkpoint.digest, limits, Some(durable))
    }

    pub fn resume_file(
        path: impl AsRef<Path>,
        execution: Execution,
        limits: FamilyLimits,
        ledger_limits: FamilyLedgerLimits,
    ) -> Result<Self, String> {
        let (storage, snapshot) = FileLedger::open(path, ledger_limits)?;
        let host = Self::resume(
            snapshot.checkpoint.clone(),
            &snapshot.records,
            execution,
            limits,
        )?;
        host.journal
            .attach_durable(DurableState { storage, snapshot })?;
        Ok(host)
    }

    #[cfg(feature = "family-net")]
    pub(crate) fn save_successor_baseline(
        path: impl AsRef<Path>,
        replica: FamilyReplica,
        terminal: u64,
        parent_digest: &str,
        signed: &[u8],
        limits: FamilyLimits,
        ledger_limits: FamilyLedgerLimits,
    ) -> Result<Self, String> {
        let FamilyReplica {
            session,
            world,
            sequence,
            head_digest,
            last_parent_digest,
        } = replica;
        if sequence != terminal
            || last_parent_digest.as_deref() != Some(parent_digest)
            || world.section(super::handoff::LEASE_SECTION)?.as_deref() != Some(signed)
        {
            return Err(
                "the authenticated replica has not reached this exact terminal handoff".into(),
            );
        }
        let baseline = checkpoint(
            session,
            sequence,
            head_digest.clone(),
            world.replication_snapshot()?,
        )
        .seal();
        let storage = FileLedger::create(path, baseline.clone(), ledger_limits)?;
        let durable = DurableState {
            storage,
            snapshot: LedgerSnapshot {
                checkpoint: baseline,
                records: Vec::new(),
            },
        };
        Self::attach_journal(session, world, sequence, head_digest, limits, Some(durable))
    }
}
