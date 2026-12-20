use isometer::core::snapshot;
use eponym_client::probe::{ProbeError, Save};
use eponym_client::room::SEED;
use eponym_client::{Probe, TICKS};

fn spent() -> Probe {
    let mut probe = Probe::new(SEED).expect("the room probe grows its world");
    probe.run(TICKS);
    probe
}

#[test]
fn the_same_trace_walks_the_same_path_twice() {
    let (a, b) = (spent(), spent());
    assert_eq!(a.at(), b.at());
    assert_eq!(a.log(), b.log());
    assert_eq!(a.hash(), b.hash());
    println!(
        "S0 receipt: position-log hash {:#018x}, ground hash {:#018x}, final {:?}",
        a.hash(),
        a.ground_hash(),
        a.at()
    );
}

#[test]
fn a_save_at_half_time_replays_to_the_straight_run() {
    let straight = spent();

    let mut split = Probe::new(SEED).unwrap();
    split.run(TICKS / 2);
    let saved = split.save().expect("a probe encodes");

    let mut restored = Probe::restore(&saved).expect("a fresh probe takes the save");
    assert_eq!(restored.tick_count(), TICKS / 2);
    assert_eq!(restored.at(), split.at());
    restored.run(TICKS - TICKS / 2);

    assert_eq!(restored.tick_count(), TICKS);
    assert_eq!(restored.at(), straight.at(), "the run ended elsewhere");
    assert_eq!(restored.log(), straight.log(), "the run took another route");
    assert_eq!(restored.hash(), straight.hash(), "the hashes diverged");
}

#[test]
fn a_save_reloads_into_the_same_room() {
    let probe = spent();
    let restored = Probe::restore(&probe.save().unwrap()).unwrap();
    assert_eq!(restored.room().centre, probe.room().centre);
    assert_eq!(restored.ground_hash(), probe.ground_hash());
}

#[test]
fn a_save_whose_world_regrew_differently_is_refused() {
    let probe = spent();
    let mut save: Save = snapshot::decode(&probe.save().unwrap()).unwrap();
    save.ground_hash ^= 1;
    let bytes = snapshot::encode(&save).unwrap();
    assert!(matches!(
        Probe::restore(&bytes),
        Err(ProbeError::GroundDiverged)
    ));
}
