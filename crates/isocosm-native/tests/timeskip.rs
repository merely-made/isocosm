#![cfg(feature = "endpoint")]
use chirograph::{IntentInvocation, IntentResult};
use cosmograph_overlay::Seat;
use graphshell_endpoint::{IntentSink, ProjectionCatalog, ProjectionSource};
use isocosm_native::{TABLE, VttEndpoint};
#[path = "support/table.rs"]
mod table;

fn click(endpoint: &mut VttEndpoint, card: impl Fn(&str) -> bool, intent: &str) -> IntentResult {
    let offer = endpoint.describe().projections.into_iter().find(|o| o.request.session.0 == TABLE).unwrap();
    let snap = endpoint.snapshot(offer.request).unwrap();
    let target = snap.scene.active_items_in_order().into_iter()
        .find(|(_, item)| card(&snap.scene.tables.sources[item.source.0 as usize].as_ref().unwrap().id))
        .unwrap_or_else(|| panic!("no card for {intent}")).0;
    endpoint.invoke(IntentInvocation { session: snap.session, target, observed_epoch: snap.scene.epoch,
        observed_revision: snap.scene.revision, intent: intent.into(), payload: vec![] }).unwrap()
}

#[test]
fn a_gm_skips_a_day_as_consented_downtime() {
    let t = table::table_with_sites(1);
    let mut gm = VttEndpoint::open(&t.world, t.dm, Seat::Dm).unwrap();
    let ok = IntentResult::Accepted;
    assert_eq!(click(&mut gm, |c| c == "roster", "vtt.roster-empty"), ok);
    let before = t.world.read(|session| session.sim.state().tick).unwrap();
    assert_eq!(click(&mut gm, |c| c == "time", "vtt.propose-day"), ok);
    assert_eq!(click(&mut gm, |c| c.starts_with("proposal:"), "vtt.advance"), ok);
    let after = t.world.read(|session| session.sim.state().tick).unwrap();
    assert_eq!(after - before, 1_440, "a day at the minute every game keeps");
}

#[derive(Default)]
struct VoteGate {
    attempts: std::cell::Cell<u32>,
}

impl cosmograph_host::world::CommitGate for VoteGate {
    fn before_batch(&self, batch: cosmograph_host::world::BatchCommit<'_>) -> Result<(), String> {
        assert_eq!(batch.cut.tick, batch.before.sim.state().tick + 1440);
        assert_eq!(batch.cut.entries, batch.candidate.entries.len());
        assert_eq!(batch.cut.state_hash, batch.candidate.sim.state_hash());
        assert_ne!(batch.before_sections, batch.sections);
        assert_eq!(batch.before_revision + 1, batch.revision);
        self.attempts.set(self.attempts.get() + 1);
        if self.attempts.get() == 1 { return Err("refuse the completed day".into()); }
        Ok(())
    }

    fn before_publish(
        &self, _: &cosmograph::Session, _: &std::collections::BTreeMap<String, Vec<u8>>,
        _: u64, _: &cosmograph::Session, _: &std::collections::BTreeMap<String, Vec<u8>>, _: u64,
    ) -> Result<(), String> {
        panic!("the time vote must not enter the mutable-session replay path")
    }
}

#[test]
fn a_refused_day_is_atomic_and_the_same_vote_can_be_retried_once() {
    let t = table::table_with_sites(1);
    let mut gm = VttEndpoint::open(&t.world, t.dm, Seat::Dm).unwrap();
    assert_eq!(click(&mut gm, |c| c == "roster", "vtt.roster-empty"), IntentResult::Accepted);
    assert_eq!(click(&mut gm, |c| c == "time", "vtt.propose-day"), IntentResult::Accepted);
    let gate = std::rc::Rc::new(VoteGate::default());
    t.world.install_commit_gate(gate.clone()).unwrap();
    let day = |gm: &mut VttEndpoint| click(gm, |c| c.starts_with("proposal:"), "vtt.advance");
    let before = t.world.replication_snapshot().unwrap();
    let cut = t.world.cut().unwrap();
    assert_ne!(day(&mut gm), IntentResult::Accepted);
    assert_eq!(gate.attempts.get(), 1);
    assert_eq!(t.world.replication_snapshot().unwrap(), before);
    assert_eq!(t.world.cut().unwrap(), cut);
    assert_eq!(day(&mut gm), IntentResult::Accepted);
    assert_eq!(gate.attempts.get(), 2);
    assert_eq!(t.world.revision().unwrap(), before.revision + 1);
    let after = t.world.cut().unwrap();
    assert_eq!(after.tick, cut.tick + 1440);
    let mut called = false;
    let stale = t.world.recorded_sections(cut, |_, sections| {
        called = true;
        Ok(((), sections.clone()))
    });
    assert!(stale.is_err() && !called);
    assert_eq!(t.world.cut().unwrap(), after);
    let replay = cosmograph::Session::replay_save(
        t.world.save().unwrap().native, cosmograph::Execution::Grouped,
    ).unwrap();
    assert_eq!(replay.sim.state_hash(), after.state_hash);
}
