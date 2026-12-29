use super::*;
use crate::{Founded, runtime::keymap::nudge};
use cosmograph_overlay::{AttentionChange, Intent, ParticipantHandle, Tick, mesocosm::NudgeMeaning};

fn running() -> Runtime {
    let mut runtime = Runtime::bench(Founded::generated(9, 256).unwrap(), 1).unwrap().with_background();
    assert_eq!(runtime.advance(1_000_000), 0);
    assert!(runtime.product().pending.is_some());
    runtime
}

fn queue_attention(runtime: &mut Runtime) {
    runtime.queue(crate::Envelope {
        tick: Tick(runtime.tick()),
        participant: ParticipantHandle(runtime.interim().participant),
        intent: Intent::Attention(AttentionChange::StopExamining),
    });
}

fn queue_nudge(runtime: &mut Runtime) {
    let actor = runtime.critter().unwrap();
    let site = runtime.played().unwrap().resident_site().unwrap();
    runtime.queue(runtime.envelope(nudge(actor, site, None, NudgeMeaning::Attend)));
}

fn finish_authorised_round(runtime: &mut Runtime) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while runtime.advance(0) == 0 {
        assert!(runtime.fault().is_none(), "{:?}", runtime.fault());
        assert!(std::time::Instant::now() < deadline, "lost the authorised round");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(runtime.tick(), 1);
    assert_eq!(runtime.advance(0), 0);
}

#[test]
fn a_pending_round_keeps_a_same_cut_native_fork() {
    let mut runtime = running();
    let before = runtime.world().cut().unwrap();
    runtime.world().product_current(|session| {
        *session = session.fork_at(session.sim.state().tick, "branch:current".into())?;
        Ok(())
    }).unwrap();
    assert_eq!(runtime.world().cut().unwrap(), before);
    queue_nudge(&mut runtime);
    finish_authorised_round(&mut runtime);
    assert_eq!(runtime.world().session().unwrap().branch, "branch:current");
    assert_eq!(runtime.trace().len(), 1);
    assert_eq!(runtime.trace()[0].1, Ok("nudged".into()));
    let reopened = Runtime::resume_world(runtime.save_world().unwrap(), 1, None).unwrap();
    assert_eq!(runtime.sim().state_hash(), reopened.sim().state_hash());
}

#[test]
fn an_unrelated_section_and_a_local_queue_publication_keep_the_running_round() {
    let mut runtime = running();
    queue_attention(&mut runtime);
    runtime.publish();
    runtime.world().put_section("another-mode", vec![7]).unwrap();
    finish_authorised_round(&mut runtime);
    assert_eq!(runtime.queued_len(), 1, "a spurious retry drains the future queue");
    assert!(runtime.trace().is_empty());
    assert_eq!(runtime.world().section("another-mode").unwrap(), Some(vec![7]));
}

fn automatic(ticks: u64) -> Runtime {
    let mut runtime = Runtime::bench(Founded::generated(9, 256).unwrap(), 1).unwrap();
    runtime.configure_passing(crate::Passing {
        max_ticks: ticks,
        stop: crate::Stops {
            fight: false, meal: false, hunger: false, wound: false, request: false,
            threat: false, birth: false,
        },
        ..Default::default()
    });
    runtime
}

fn complete(runtime: &mut Runtime) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while runtime.product().pending.is_some() {
        assert!(std::time::Instant::now() < deadline, "a background pass never returned");
        runtime.advance(0);
        assert!(runtime.fault().is_none(), "{:?}", runtime.fault());
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

#[test]
fn a_pass_replays_like_individual_rounds_and_only_publishes_its_final_cut() {
    let mut runtime = automatic(4);
    let mut ordinary = Runtime::bench(Founded::generated(9, 256).unwrap(), 1).unwrap();
    let start = runtime.tick();
    assert_eq!(runtime.advance(1_000_000), 0);
    assert!(runtime.passing());
    let before = Runtime::resume_world(runtime.save_world().unwrap(), 1, None).unwrap();
    assert_eq!(before.tick(), start);
    assert_eq!(before.sim().state_hash(), ordinary.sim().state_hash());
    complete(&mut runtime);
    let count = runtime.tick() - start;
    assert_eq!(count, 4);
    assert_eq!(ordinary.step(count), count);
    assert_eq!(runtime.sim().state_hash(), ordinary.sim().state_hash());
    assert_eq!(cosmograph::digest(&runtime.save_game()), cosmograph::digest(&ordinary.save_game()));
    let saved = runtime.save_game();
    let mut altered = saved.clone();
    altered.spatial.continuation.as_mut().unwrap().physical.push('x');
    assert!(Runtime::replayed_game(altered).is_err());
    assert_eq!(Runtime::replayed_game(saved).unwrap().state_hash, runtime.sim().state_hash());
}

#[test]
fn input_interrupts_a_pass_at_the_last_published_tick() {
    let mut runtime = automatic(5);
    let before = runtime.tick();
    runtime.advance(1_000_000);
    assert!(runtime.passing());
    queue_nudge(&mut runtime);
    assert_eq!(runtime.needs_you(), Some(Need::Input));
    complete(&mut runtime);
    assert_eq!(runtime.tick(), before);
    assert_eq!(runtime.queued_len(), 1);
    runtime.advance(1_000_000);
    assert!(!runtime.passing());
    complete(&mut runtime);
    assert_eq!(runtime.tick(), before + 1);
    assert_eq!(runtime.trace()[0].1, Ok("nudged".into()));
    runtime.hold_play_speed(true);
    runtime.advance(1_000_000);
    assert!(!runtime.passing());
    complete(&mut runtime);
    assert_eq!(runtime.tick(), before + 2);
}

#[test]
fn a_frames_own_attention_change_does_not_discard_the_first_pass() {
    use crate::runtime::LineageStart;
    let founding = Founded::starter(1).unwrap();
    let session = Session::new(founding.genesis.clone(), cosmograph::Execution::Grouped).unwrap();
    let start = LineageStart::prepare(session, founding.start, founding.mode, founding.pace).unwrap();
    let mut runtime = start.quick_play(founding, 10).unwrap();
    runtime.configure_passing(crate::Passing { max_ticks: 3, hold_ms: 0, ..Default::default() });
    let before = runtime.tick();
    assert_eq!(runtime.advance(100_000), 0);
    let pending = runtime.product().pending.as_ref().unwrap();
    let physical = pending.physical;
    assert_ne!(runtime.seen, Some(pending.staged));
    runtime.refresh();
    assert_eq!(physical, runtime.product().physical_revision);
    complete(&mut runtime);
    assert_eq!(runtime.tick(), before + 3);
    assert_eq!(physical, runtime.product().physical_revision);
}

#[test]
fn stretches_publish_before_continuing_and_input_keeps_completed_time() {
    for interrupt in [false, true] {
        let mut runtime = automatic(5);
        let mut settings = runtime.passing_settings().unwrap();
        assert_eq!(settings.stretch_ms, 1000);
        settings.stretch_ms = 0;
        runtime.configure_passing(settings);
        let before = runtime.tick();
        runtime.advance(1_000_000);
        let deadline = Instant::now() + Duration::from_secs(120);
        while runtime.tick() == before {
            assert!(runtime.passing() && Instant::now() < deadline);
            runtime.advance(0);
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(runtime.tick(), before + 1);
        assert!(runtime.passing());
        let snapshot = Runtime::resume_world(runtime.save_world().unwrap(), 1, None).unwrap();
        assert_eq!(snapshot.tick(), before + 1);
        if interrupt { queue_nudge(&mut runtime); }
        complete(&mut runtime);
        if interrupt {
            assert_eq!(runtime.tick(), before + 1);
            assert_eq!(runtime.sim().state_hash(), snapshot.sim().state_hash());
            assert_eq!(runtime.queued_len(), 1);
            runtime.advance(1_000_000);
            complete(&mut runtime);
            assert_eq!(runtime.trace()[0].0.tick.0, before + 1);
        } else {
            assert_eq!(runtime.tick(), before + 5);
            let mut ordinary = Runtime::bench(Founded::generated(9, 256).unwrap(), 1).unwrap();
            assert_eq!(ordinary.step(5), 5);
            assert_eq!(runtime.sim().state_hash(), ordinary.sim().state_hash());
            assert_eq!(Runtime::replayed_game(runtime.save_game()).unwrap().state_hash, runtime.sim().state_hash());
        }
    }
}
