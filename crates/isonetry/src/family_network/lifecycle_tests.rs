use transport::Transport;
use crate::family_network::FamilyRecordAccess;
use super::{SESSION, TOPIC, transports};
use crate::family::{HostAdmission, WireLimits};
use crate::family_network::{FamilyHostNetwork, FamilyRecordOutbox, FamilyReplicaNetwork};
use cosmograph::{Command, Execution};
use muniment::MemoryBackend;
use murm_replication::MunimentStore;
use crate::family_network::test_key::TestKey;
use std::collections::BTreeMap;
use std::time::Duration;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn lifecycle_wrappers_checkpoint_publish_retry_apply_and_leave() {
    for (ticks, late) in [(1, false), (1_440, false), (1_441, true)] {
        replicate(ticks, late).await;
    }
}

async fn replicate(ticks: u64, late: bool) {
    tokio::task::LocalSet::new()
        .run_until(async {
            let (owner_transport, guest_transport) = transports().await;
            let key = TestKey::from_seed([0x51; 32]);
            let host_key = key.verifying_key();
            let limits = WireLimits::default();
            // The full image exceeds a live sync frame before compression.
            let mut host = super::host_with_section(vec![42; 1_200_000]);
            let initial_checkpoint = host.checkpoint().expect("host checkpoint");
            let projection_session = chirograph::ProjectionSession("family-projection".into());

            let host_store = MunimentStore::new(MemoryBackend::new());
            let host_network =
                FamilyHostNetwork::join(&owner_transport, host_store, SESSION, TOPIC, key.writer(),
                    FamilyRecordAccess::until(guest_transport.local_peer_id().to_bytes(), u64::MAX), limits)
                    .await
                    .expect("host lifecycle joins signed lane");
            let bootstrap = host_network
                .signed_checkpoint(initial_checkpoint.clone(), projection_session)
                .await
                .expect("host checkpoint matches empty signed lane");

            let subscribe = || FamilyReplicaNetwork::join(
                &guest_transport,
                MunimentStore::new(MemoryBackend::new()),
                bootstrap.descriptor(),
                TOPIC,
                host_key,
                FamilyRecordAccess::until(owner_transport.local_peer_id().to_bytes(), u64::MAX),
                limits,
                8,
            );
            let early = if late { None } else { Some(subscribe().await.unwrap()) };
            let mut replica = FamilyReplicaNetwork::<MemoryBackend>::install_checkpoint(
                bootstrap.response(),
                bootstrap.descriptor(),
                &host_key,
                limits,
                Execution::Individuals,
            )
            .expect("guest verifies and installs signed checkpoint");
            assert_eq!(replica.sequence(), 0);

            let (outbox, mut batches) = FamilyRecordOutbox::channel(2, limits.max_bytes).unwrap();
            outbox.include_advances(&host);
            let (_, _, accepted) = host
                .accept(|session, _| {
                    Ok(HostAdmission {
                        value: (),
                        commands: vec![Command::Join],
                        final_tick: Some(session.sim.state().tick + ticks),
                        section_updates: BTreeMap::from([(
                            "unknown-section".into(),
                            Some(vec![0xfa, 0xce]),
                        )]),
                    })
                })
                .expect("host accepts native and opaque section update");
            let accepted = accepted.expect("accepted state change is journaled");
            assert!(!accepted.native_suffix.is_empty());
            assert_eq!(
                accepted.section_updates.get("unknown-section"),
                Some(&Some(vec![0xfa, 0xce]))
            );

            assert_eq!(outbox.try_forward(&host).unwrap(), 1);
            let batch = tokio::time::timeout(Duration::from_secs(2), batches.recv())
                .await
                .expect("outbox delivers accepted batch")
                .expect("batch channel remains open");
            assert_eq!(batch.delivery(accepted.sequence, limits).is_some(), ticks >= 1_440);
            assert_eq!(host_network.publish_batch(&batch).await.unwrap(), 1);
            assert_eq!(
                host_network.publish_batch(&batch).await.unwrap(),
                1,
                "retry of the exact persisted record is idempotent"
            );

            // The late peer must receive the exact operation from the signed
            // store, not a replay-only copy or a freshly captured world.
            let mut guest_network = match early {
                Some(network) => network,
                None => subscribe().await.expect("late replica subscribes after publication"),
            };
            let stale = host_network
                .signed_checkpoint(
                    initial_checkpoint,
                    bootstrap.descriptor().projection_session.clone(),
                )
                .await
                .expect_err("old World cut cannot be paired with a later signed log");
            assert!(stale.contains("empty host checkpoint"));

            tokio::time::timeout(Duration::from_secs(10), async {
                while replica.sequence() < 1 {
                    let applied = guest_network
                        .apply_ready(&mut replica)
                        .expect("contiguous signed record applies");
                    if applied == 0 {
                        tokio::time::sleep(Duration::from_millis(20)).await;
                    }
                }
            })
            .await
            .expect("guest applies the accepted family record");
            assert_eq!(replica.sequence(), 1);
            assert_eq!(guest_network.applied_advances, usize::from(ticks >= 1_440));
            assert_eq!(
                replica
                    .read(|session, sections| (session.save(), sections.clone()))
                    .unwrap(),
                host.read(|session, sections| (session.save(), sections.clone()))
                    .unwrap(),
                "native state and opaque section converge through lifecycle wrappers"
            );

            host_network
                .leave_and_wait()
                .await
                .expect("host lane leaves cleanly");
            guest_network
                .leave_and_wait()
                .await
                .expect("guest lane leaves cleanly");
            owner_transport
                .close()
                .await
                .expect("host transport closes");
            guest_transport
                .close()
                .await
                .expect("guest transport closes");
        })
        .await;
}
