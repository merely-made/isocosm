use entity_store_bench::measure::{Report, Run, built, play};
use entity_store_bench::pack::{KindSets, Pack, Plan, Step, Via, generate};
use entity_store_bench::{KindId, with_store};

mod support;

use support::{EACH, INSERT, Mutant, NOTHING, REMOVE, take_tally};

const BOTH: [KindSets; 2] = [KindSets::Individual, KindSets::Group];

fn pack(kind_sets: KindSets) -> Pack {
    let mut pack = generate(9, kind_sets);
    pack.rates.turnover = 0.15;
    pack.rates.note = 0.02;
    pack
}

fn plan(kind_sets: KindSets) -> Plan {
    Plan::resolve(pack(kind_sets)).expect("the generated pack resolves")
}

fn run(scripted: bool) -> Run {
    Run { individuals: 3000, ticks: 8, scripted, checked: true, ..Run::default() }
}

fn report_of(store: &str, scripted: bool, plan: &Plan) -> Report {
    with_store!(store, play, plan, &run(scripted)).expect("a built store").expect("the run plays")
}

fn sound(report: &Report) -> bool {
    report.stopped.is_empty()
        && report.mass_conserved == Some(true)
        && report.members_conserved == Some(true)
        && report.site_comes_back == Some(true)
        && report.members_agree == Some(true)
        && report.tracking_complete == Some(true)
        && report.notes_matched == report.notes_returned
}

#[test]
fn the_checked_in_packs_are_the_generated_ones() {
    let varied = toml::to_string(&generate(9, KindSets::Individual)).expect("the pack writes");
    assert_eq!(varied, include_str!("../workload/ambient.toml"));
    let grouped = toml::to_string(&generate(9, KindSets::Group)).expect("the pack writes");
    assert_eq!(grouped, include_str!("../workload/ambient_few_sets.toml"));
}

#[test]
fn a_pack_with_few_kind_sets_has_few() {
    let varied = report_of("maps", false, &plan(KindSets::Individual));
    let grouped = report_of("maps", false, &plan(KindSets::Group));
    assert!(
        grouped.kind_sets_at_end * 4 < varied.kind_sets_at_end,
        "{} against {}",
        grouped.kind_sets_at_end,
        varied.kind_sets_at_end
    );
}

#[test]
fn the_run_exercises_what_it_reports() {
    for kind_sets in BOTH {
        let report = report_of("maps", true, &plan(kind_sets));
        assert!(sound(&report), "{report:?}");
        assert!(report.outcomes > 0 && report.noted > 0, "{report:?}");
        assert!(report.sites_turned > 0, "no site left attention");
        assert!(report.notes_returned > 0, "no noted individual was realized again");
        assert!(report.carried_at_start > 0 && report.carried_at_end > 0, "nothing is carried");
        assert!(report.differing_a_tick.is_some_and(|differing| differing > 0.0), "nothing tracked differs");
        assert_eq!(report.realized_at_end, report.individuals);
    }
}

#[test]
fn every_store_plays_the_same_run() {
    for kind_sets in BOTH {
        let plan = plan(kind_sets);
        let first = report_of("maps", true, &plan);
        for store in built() {
            let other = report_of(store, true, &plan);
            assert!(sound(&other), "{store}: {other:?}");
            assert_eq!(other.outcome_digest, first.outcome_digest, "{store} hands back other outcomes");
            assert_eq!(other.outcomes, first.outcomes, "{store}");
            assert_eq!(other.state_digest, first.state_digest, "{store} ends in another state");
            assert_eq!(other.notes_returned, first.notes_returned, "{store}");
        }
    }
}

#[test]
fn a_replay_hands_back_the_same_outcomes() {
    let plan = plan(KindSets::Individual);
    for store in built() {
        let first = report_of(store, true, &plan);
        let again = report_of(store, true, &plan);
        assert_eq!(first.outcome_digest, again.outcome_digest, "{store}");
        assert_eq!(first.state_digest, again.state_digest, "{store}");
    }
}

#[test]
fn scripts_and_native_rules_agree() {
    let plan = plan(KindSets::Individual);
    let scripted = report_of("maps", true, &plan);
    let native = report_of("maps", false, &plan);
    assert_eq!(scripted.scripted, cfg!(feature = "script"));
    assert_eq!(scripted.outcome_digest, native.outcome_digest);
    assert_eq!(scripted.state_digest, native.state_digest);
}

fn few_kind_written_and_changed(plan: &Plan) -> KindId {
    let everyone_reads =
        |step: &&Step| step.via == Via::Each && step.read.iter().all(|kind| plan.everywhere[usize::from(*kind)]);
    let palettes_with = |kind: KindId| plan.palettes.iter().filter(|palette| palette.contains(&kind)).count();
    let written = plan
        .steps
        .iter()
        .filter(everyone_reads)
        .map(|step| step.write)
        .filter(|kind| plan.shares[usize::from(*kind)] < 0.1)
        .max_by_key(|kind| (palettes_with(*kind), std::cmp::Reverse(*kind)))
        .expect("a process writes a kind few have from kinds everyone has");
    assert!(plan.pack.palette == 0 || palettes_with(written) > 0, "no group's kind changes reach it");
    written
}

#[test]
fn tracking_reports_every_difference_of_a_kind_few_have() {
    let long = Run { individuals: 10_000, ticks: 16, checked: true, ..Run::default() };
    for kind_sets in BOTH {
        let dense = plan(kind_sets);
        let written = few_kind_written_and_changed(&dense);
        let rare = dense.tracking(&dense.pack.kinds[usize::from(written)].name).expect("the kind is in the pack");

        take_tally();
        let counted = play::<Mutant<NOTHING>>(&rare, &long).expect("the run plays");
        let seen = take_tally();
        for class in [INSERT, REMOVE, EACH] {
            assert!(seen.touched[usize::from(class)] > 0, "{kind_sets:?}: class {class} never happened, {seen:?}");
        }
        assert!(sound(&counted), "{counted:?}");
        let few = |differing: f64| differing > 0.0 && differing < 1500.0;
        assert!(counted.differing_a_tick.is_some_and(few), "{counted:?}");

        for store in built() {
            let other = with_store!(store, play, &rare, &long).expect("a built store").expect("the run plays");
            assert!(sound(&other), "{store}: {other:?}");
            assert_eq!(other.state_digest, counted.state_digest, "{store} ends in another state");
        }
    }
}

#[test]
fn the_workload_holds_its_shape() {
    for kind_sets in BOTH {
        let plan = Plan::resolve(generate(9, kind_sets)).expect("the generated pack resolves");
        let long = Run { individuals: 30_000, ticks: 400, ..Run::default() };
        let report: Report = with_store!("paged", play, &plan, &long).expect("a built store").expect("the run plays");
        let pack = &plan.pack;
        let (mean_moves, common_moves, rare_moves) = match kind_sets {
            KindSets::Individual => (0.06, 0.004, 0.0015),
            KindSets::Group => (0.15, 0.008, 0.004),
        };
        assert_eq!(report.ticks, long.ticks);
        assert_eq!(report.realized_at_end, report.individuals);
        assert!(report.sites_turned > 0, "no site left attention");
        assert!(report.kinds_least_at_end >= pack.least_kinds, "{report:?}");
        assert!(report.kinds_most_at_end <= pack.most_kinds, "{report:?}");
        assert!((report.kinds_mean_at_end - report.kinds_mean_at_start).abs() < mean_moves, "{report:?}");
        let classes: Vec<f64> = report.shares.iter().map(|share| share.declared).collect();
        assert_eq!(classes, [1.0, 0.35, 0.05]);
        for (share, moves) in report.shares.iter().zip([1e-9, common_moves, rare_moves]) {
            assert!((share.held_at_end - share.held_at_start).abs() < moves, "{kind_sets:?}: {share:?}");
        }
        let a_head = |count: u64| count as f64 / report.individuals as f64;
        assert!((0.072..0.090).contains(&a_head(report.carried_at_start)), "{report:?}");
        assert!((0.072..0.090).contains(&a_head(report.carried_at_end)), "{report:?}");
        match kind_sets {
            KindSets::Individual => {
                let grown = report.kind_sets_at_end as f64 / report.kind_sets_at_start as f64;
                assert!((0.97..1.08).contains(&grown), "{report:?}");
            },
            KindSets::Group => assert!(report.kind_sets_at_end <= 1100, "{report:?}"),
        }
    }
}

#[test]
fn every_process_of_the_many_sets_pack_visits_rows() {
    let plan = Plan::resolve(generate(9, KindSets::Individual)).expect("the generated pack resolves");
    let run = Run { individuals: 10_000, ticks: 32, ..Run::default() };
    let report: Report = with_store!("paged", play, &plan, &run).expect("a built store").expect("the run plays");
    assert_eq!(report.steps.len(), plan.pack.processes.len());
    let idle: Vec<&str> =
        report.steps.iter().filter(|step| step.rows_a_tick <= 0.0).map(|step| step.name.as_str()).collect();
    assert!(idle.is_empty(), "no rows for {idle:?}");
}
