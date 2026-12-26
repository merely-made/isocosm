use std::cmp::Reverse;

use entity_store_bench::KindId;
use entity_store_bench::measure::{Report, Run, play};
use entity_store_bench::pack::{KindSets, Plan, Via, generate};

mod support;

use support::{DESPAWN, EACH, EACH_CARRIED, EACH_IN_SITE, INSERT, Mutant, NOTHING, REMOVE, SPAWN, Tally, take_tally};

const BOTH: [KindSets; 2] = [KindSets::Individual, KindSets::Group];

fn plan(kind_sets: KindSets) -> Plan {
    let mut pack = generate(9, kind_sets);
    pack.rates.turnover = 0.15;
    pack.rates.note = 0.02;
    pack.rates.attended_sites = 1.0;
    Plan::resolve(pack).expect("the generated pack resolves")
}

fn writers(plan: &Plan, kind: KindId) -> Vec<Via> {
    plan.steps.iter().filter(|step| step.via != Via::Members && step.write == kind).map(|step| step.via).collect()
}

fn best(plan: &Plan, wanted: impl Fn(KindId) -> bool) -> KindId {
    (0..plan.words.len() as KindId)
        .filter(|kind| wanted(*kind))
        .max_by_key(|kind| {
            let palettes = plan.palettes.iter().filter(|palette| palette.contains(kind)).count();
            (palettes, plan.shares[usize::from(*kind)].to_bits(), Reverse(*kind))
        })
        .expect("the plan has such a kind")
}

fn changed_and_unwritten(plan: &Plan) -> KindId {
    best(plan, |kind| !plan.everywhere[usize::from(kind)] && writers(plan, kind).is_empty())
}

fn written_only_by(plan: &Plan, via: Via) -> KindId {
    best(plan, |kind| {
        let found = writers(plan, kind);
        !found.is_empty() && found.iter().all(|other| *other == via)
    })
}

fn played<const WITHHELD: u8>(plan: &Plan) -> (Report, Tally) {
    take_tally();
    let run = Run { individuals: 10_000, ticks: 12, checked: true, ..Run::default() };
    let report = play::<Mutant<WITHHELD>>(plan, &run).expect("the run plays");
    (report, take_tally())
}

fn caught<const CLASS: u8>(choose: impl Fn(&Plan) -> KindId) {
    for kind_sets in BOTH {
        let dense = plan(kind_sets);
        let kind = choose(&dense);
        let plan = dense.tracking(&dense.pack.kinds[usize::from(kind)].name).expect("the kind is in the pack");
        let about = format!("{kind_sets:?}, class {CLASS}, kind {}", plan.pack.tracked);
        if plan.pack.palette > 0 && (CLASS == INSERT || CLASS == REMOVE) {
            assert!(
                plan.palettes.iter().any(|palette| palette.contains(&kind)),
                "{about}: no kind change can reach it"
            );
        }

        let (whole, seen) = played::<NOTHING>(&plan);
        assert!(seen.touched[usize::from(CLASS)] > 0, "{about}: play never exercised the class, {seen:?}");
        assert_eq!(seen.withheld, 0, "{about}");
        assert!(whole.differing_a_tick.is_some_and(|differing| differing > 0.0), "{about}: nothing differs");
        assert_eq!(whole.tracking_complete, Some(true), "{about}: the unmutated wrapper misses a change");

        let (broken, lost) = played::<CLASS>(&plan);
        assert!(lost.withheld > 0, "{about}: nothing was touched by this class alone, {lost:?}");
        assert_eq!(broken.state_digest, whole.state_digest, "{about}: withholding changed the run");
        assert_eq!(
            broken.tracking_complete,
            Some(false),
            "{about}: the check did not see {} keys withheld",
            lost.withheld
        );
    }
}

#[test]
fn a_spawn_left_unreported_is_caught() {
    caught::<SPAWN>(|plan| plan.tracked);
}

#[test]
fn a_despawn_left_unreported_is_caught() {
    caught::<DESPAWN>(changed_and_unwritten);
}

#[test]
fn an_insert_left_unreported_is_caught() {
    caught::<INSERT>(changed_and_unwritten);
}

#[test]
fn a_remove_left_unreported_is_caught() {
    caught::<REMOVE>(changed_and_unwritten);
}

#[test]
fn an_each_write_left_unreported_is_caught() {
    caught::<EACH>(|plan| written_only_by(plan, Via::Each));
}

#[test]
fn an_each_in_site_write_left_unreported_is_caught() {
    caught::<EACH_IN_SITE>(|plan| written_only_by(plan, Via::Site));
}

#[test]
fn an_each_carried_write_left_unreported_is_caught() {
    caught::<EACH_CARRIED>(|plan| written_only_by(plan, Via::Carried));
}
