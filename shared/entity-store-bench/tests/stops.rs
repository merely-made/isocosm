use std::time::Duration;

use entity_store_bench::measure::{Report, Run, play};
use entity_store_bench::pack::{KindSets, Plan, generate};
use entity_store_bench::stores::paged::Paged;

const INDIVIDUALS: u64 = 3000;

fn played(run: &Run) -> Report {
    let plan = Plan::resolve(generate(9, KindSets::Individual)).expect("the generated pack resolves");
    play::<Paged>(&plan, run).expect("the run returns a report")
}

fn sound(report: &Report) -> bool {
    [report.mass_conserved, report.members_conserved, report.site_comes_back] == [Some(true); 3]
}

#[test]
fn stopped_empty_and_measured_runs_return_reports() {
    let run = Run { individuals: INDIVIDUALS, ticks: 5, budget: Some(Duration::ZERO), ..Run::default() };
    let populating = played(&run);
    assert_eq!(populating.stopped, "out of time while populating");
    assert!(populating.realized_at_start > 0 && populating.realized_at_start < INDIVIDUALS, "{populating:?}");
    assert_eq!(populating.ticks, 0);
    assert_eq!(
        [populating.mass_conserved, populating.members_conserved, populating.site_comes_back],
        [None; 3],
        "a run stopped while populating reports no check it did not make"
    );
    let whole = played(&Run { individuals: 1, ticks: 0, budget: Some(Duration::ZERO), ..Run::default() });
    assert_eq!((whole.stopped.as_str(), whole.realized_at_start), ("", 1), "a run with nothing left is not stopped");
    assert!(sound(&whole), "{whole:?}");

    let run = Run {
        individuals: INDIVIDUALS,
        ticks: 5,
        warm: 10_000_000,
        budget: Some(Duration::from_secs(5)),
        ..Run::default()
    };
    let warming = played(&run);
    assert!(warming.stopped.starts_with("out of time after "), "{warming:?}");
    assert_eq!(warming.realized_at_start, INDIVIDUALS);
    assert_eq!(warming.ticks, 0, "no tick was measured");
    assert!(warming.marks.is_empty(), "{warming:?}");
    assert!(sound(&warming), "{warming:?}");

    for checked in [false, true] {
        let empty = played(&Run { individuals: INDIVIDUALS, ticks: 0, checked, ..Run::default() });
        assert_eq!(empty.stopped, "");
        assert_eq!((empty.ticks, empty.realized_at_end), (0, INDIVIDUALS));
        assert!(empty.marks.is_empty(), "{empty:?}");
        assert!(sound(&empty), "{empty:?}");
        assert_eq!(empty.tracking_complete, checked.then_some(true));
        assert_eq!(empty.members_agree, checked.then_some(true));
    }

    let measured = played(&Run { individuals: INDIVIDUALS, ticks: 30, ..Run::default() });
    assert_eq!(measured.stopped, "");
    assert!(!measured.scripted && !measured.checked);
    let ticks: Vec<u64> = measured.marks.iter().map(|mark| mark.tick).collect();
    assert_eq!(ticks, [25, 30]);
    let memory = measured
        .marks
        .iter()
        .map(|mark| mark.heap_bytes_an_individual)
        .chain([measured.heap_bytes_an_individual_at_start, measured.heap_bytes_an_individual_at_end]);
    for bytes in memory {
        if cfg!(target_os = "macos") {
            assert!(bytes.is_some_and(|bytes| bytes > 0.0), "{measured:?}");
        } else {
            assert_eq!(bytes, None);
        }
    }
}
