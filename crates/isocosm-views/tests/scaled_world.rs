use std::time::{Duration, Instant};

use isocosm_core::MapDocument;
use isocosm_views::{overmap_swatch, synth_world, UiState, SYNTH_PARTY};

fn state(places: usize, storylets: usize) -> UiState {
    let mut ui = UiState::new(MapDocument::new("receipt", 4, 4));
    ui.world = synth_world(places, storylets);
    ui
}

#[test]
fn gate_holds_for_an_unchanged_world() {
    let ui = state(256, 0);
    let first = overmap_swatch(&ui).expect("a discovered world draws");
    let second = overmap_swatch(&ui).expect("a discovered world draws");
    assert_eq!(
        first, second,
        "an unchanged world must rebuild an equal swatch, or the retention gate \
         re-registers the leaf every frame"
    );
}

#[test]
fn gate_releases_when_the_party_moves() {
    let mut ui = state(256, 0);
    let before = overmap_swatch(&ui).expect("a discovered world draws");
    ui.world
        .party_node
        .insert(SYNTH_PARTY.to_owned(), "p9".to_owned());
    let after = overmap_swatch(&ui).expect("a discovered world draws");
    assert_ne!(
        before, after,
        "a moved party must change the swatch, or the overmap paints a stale position"
    );
}

#[test]
fn gate_releases_when_a_place_is_revealed() {
    let mut ui = state(256, 0);
    ui.world
        .party_known
        .get_mut(SYNTH_PARTY)
        .expect("synth world reveals the map")
        .remove("p200");
    let before = overmap_swatch(&ui).expect("a discovered world draws");
    ui.world.reveal(SYNTH_PARTY, "p200");
    let after = overmap_swatch(&ui).expect("a discovered world draws");
    assert_ne!(
        before, after,
        "a revealed place must change the swatch, or discovery never reaches the paint leaf"
    );
    assert_eq!(
        after.graph.nodes.len(),
        before.graph.nodes.len() + 1,
        "the revealed place should be the one added node"
    );
}

#[test]
fn gate_releases_on_hover() {
    let mut ui = state(64, 0);
    let before = overmap_swatch(&ui).expect("a discovered world draws");
    ui.overmap_hover = Some("p7".to_owned());
    let after = overmap_swatch(&ui).expect("a discovered world draws");
    assert_ne!(before, after, "hover must reach the painted leaf");
}

#[test]
fn swatch_draws_only_discovered_places() {
    let mut ui = state(128, 0);
    ui.world.party_known.insert(
        SYNTH_PARTY.to_owned(),
        ["p0", "p1", "p2"].iter().map(|s| s.to_string()).collect(),
    );
    let swatch = overmap_swatch(&ui).expect("a discovered world draws");
    assert_eq!(swatch.graph.nodes.len(), 3);
    assert!(
        swatch
            .graph
            .edges
            .iter()
            .all(|e| ["p0", "p1", "p2"].contains(&e.from.as_str())
                && ["p0", "p1", "p2"].contains(&e.to.as_str())),
        "an edge to an undiscovered place must not be drawn"
    );
}

#[test]
fn swatch_is_none_before_discovery() {
    let mut ui = state(64, 0);
    ui.world.party_known.clear();
    assert!(overmap_swatch(&ui).is_none());
}

fn time(iterations: u32, mut op: impl FnMut()) -> Duration {
    const BATCHES: usize = 9;
    op();
    let mut samples: Vec<Duration> = (0..BATCHES)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..iterations {
                op();
            }
            start.elapsed() / iterations
        })
        .collect();
    samples.sort();
    samples[BATCHES / 2]
}

fn micros(d: Duration) -> f64 {
    d.as_secs_f64() * 1e6
}

#[test]
#[ignore = "scaled perf receipt; run with --release -- --ignored --nocapture"]
fn receipt() {
    let largest = std::env::var("ISOCOSM_SYNTH_WORLD")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(400);
    let sizes = [5, 50, 150, largest];

    println!();
    println!("Scaled-world receipt ({} build)", if cfg!(debug_assertions) { "debug" } else { "release" });
    println!();
    println!(
        "| places | storylets | world clone | swatch build | swatch compare | storylet resolve | world compare |"
    );
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | ---: |");

    for places in sizes {
        let storylets = places / 2;
        let ui = state(places, storylets);
        let swatch = overmap_swatch(&ui).expect("a discovered world draws");
        let unchanged = overmap_swatch(&ui).expect("a discovered world draws");
        assert_eq!(swatch, unchanged, "the compare below must walk the whole model");

        let clone = time(50, || {
            std::hint::black_box(ui.world.clone());
        });
        let build = time(50, || {
            std::hint::black_box(overmap_swatch(&ui));
        });
        let compare = time(500, || {
            std::hint::black_box(swatch == unchanged);
        });
        let resolve = time(20, || {
            for storylet in ui.world.storylets.values() {
                std::hint::black_box(
                    ui.world.resolve_storylet(storylet, Vec::<&str>::new()).is_ok(),
                );
            }
        });
        let cached = ui.world.clone();
        let world_compare = time(200, || {
            std::hint::black_box(ui.world == cached);
        });

        println!(
            "| {places} | {storylets} | {:.1} us | {:.1} us | {:.2} us | {:.1} us | {:.1} us |",
            micros(clone),
            micros(build),
            micros(compare),
            micros(resolve),
            micros(world_compare),
        );

        if places >= 50 {
            assert!(
                world_compare < clone + resolve,
                "at {places} places the storylet gate compare ({:.1} us) costs more than the \
                 clone + resolve it replaces ({:.1} us)",
                micros(world_compare),
                micros(clone + resolve),
            );
        }

        if places >= 50 {
            assert!(
                compare * 4 < build,
                "at {places} places the gate compare ({:.1} us) is not meaningfully \
                 cheaper than the rebuild it avoids ({:.1} us)",
                micros(compare),
                micros(build),
            );
        }
    }

    println!();
    println!("Per-dispatch cost the request-flag gates avoid: 4x the world-clone column.");
    println!("Per-frame cost the open-guard and swatch-gate avoid: the swatch-build column.");
    println!(
        "Per-dispatch cost the storylet gate avoids while the surface is open: \
         world clone + storylet resolve, for the world-compare column."
    );
    println!();
}
