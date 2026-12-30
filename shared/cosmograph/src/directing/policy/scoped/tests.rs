use super::*;
use crate::{
    Execution,
    directing::tests::{chosen_upkeep, founding},
    rules::{Learning, PolicyVariation},
};

const LINE: &str = "lineage:1";
const ACT: &str = "ecology:upkeep-1";
const HUNGER: usize = 1;

fn world(mode: Execution, absorb: [u32; 2], variation: i16) -> (Session, [Id; 4]) {
    let mut g = chosen_upkeep(founding(7));
    let first = *g
        .population
        .groups
        .iter()
        .find(|(_, g)| {
            g.entity.lineage == LINE && g.entity.method == Method::Deliberative && g.count >= 4
        })
        .unwrap()
        .0;
    let ids = [first, first + 1, first + 2, first + 3];
    let line = g.lineages.get_mut(LINE).unwrap();
    line.policy = Some(LineagePolicy::founding(
        crate::meaning::needs(&g.rules).len(),
    ));
    line.parent = Some("lineage:0".into());
    g.rules.continuity = Some(Continuity::natural());
    let d = g.rules.directing.as_mut().unwrap();
    d.drift = true;
    d.policy = PolicyVariation {
        founding: 0,
        expression: variation,
        candidates: 1,
    };
    d.learning = Some(Learning {
        step: 12,
        youth: [1, 1],
        span: 5,
        fade: [1, 1],
        absorb,
        ..Default::default()
    });
    for (i, id) in ids.into_iter().enumerate() {
        g.found_branch(id, "family:red".into()).unwrap();
        let e = g.population.lift(id).unwrap();
        e.drawn = Some(id);
        if i < 2 {
            let Provenance::Branched { branch, .. } = &mut e.provenance else {
                unreachable!()
            };
            std::sync::Arc::make_mut(branch).origin = "lineage:0".into();
        }
    }
    (Session::new(g, mode).unwrap(), ids)
}

fn scope(s: &Session, id: Id) -> DescentScope {
    s.sim.state.population.get(id).unwrap().scope()
}

fn policy(s: &Session, scope: &DescentScope) -> LineagePolicy {
    local(&s.sim, scope).unwrap().policy.clone().unwrap()
}

fn practice(s: &mut Session, id: Id) {
    s.sim.learn_step(id, &[HUNGER], 1, true);
    s.sim.learn_from(id, 1, ACT, true, true);
}

fn review(s: &Session, scope: &DescentScope) -> PolicyReceipt {
    let input = BoundaryInput::read(&s.sim, scope.clone(), 0).unwrap();
    preview(&s.sim, &input).unwrap()
}

#[test]
fn practice_in_one_scope_changes_both_drives_and_choices_there_alone() {
    for mode in [Execution::Individuals, Execution::Grouped] {
        let (mut s, [a, b, c, _]) = world(mode, [1, 3], 0);
        let (left, right) = (scope(&s, a), scope(&s, c));
        let own = DescentScope {
            lineage: LINE.into(),
            subclade: None,
        };
        let initial = policy(&s, &left);
        practice(&mut s, a);
        practice(&mut s, b);
        let before = s.sim.state_hash();
        let receipts = [review(&s, &left), review(&s, &right)];
        assert_eq!(before, s.sim.state_hash());
        assert!(admit(&mut s.sim, &receipts).unwrap());
        assert_eq!(policy(&s, &left).drives[HUNGER], UNIT + 4);
        assert_eq!(policy(&s, &left).acts[ACT], 4);
        assert_eq!(policy(&s, &right), initial);
        assert_eq!(policy(&s, &own), initial);
        assert_eq!(s.sim.state.lineages[LINE].policy.as_ref(), Some(&initial));
        assert_eq!(s.sim.expressed(a, 0).unwrap().drives[HUNGER], UNIT + 4 + 12);
        assert_eq!(s.sim.expressed(c, 0).unwrap().drives[HUNGER], UNIT);
        let held = s
            .sim
            .state
            .population
            .get(a)
            .unwrap()
            .learned
            .as_ref()
            .unwrap();
        let child = Learning::default().handed(held, 0).unwrap();
        assert_eq!(child.weights[&(HUNGER as u32)], 4);
        assert!(!child.has_fresh() && !held.has_fresh());
        assert!(admit(&mut s.sim, &receipts).is_err());
        let fresh = review(&s, &left);
        assert!(!admit(&mut s.sim, &[fresh]).unwrap());
        s.sim.state.tick = 5;
        assert_eq!(s.sim.expressed(a, 0).unwrap().drives[HUNGER], UNIT + 4);
        assert!(s.sim.act_bonuses(a)[ACT] > 0);
        assert!(s.sim.act_bonuses(c).is_empty());
        assert!(s.sim.consider(a, false).options[ACT].0 > s.sim.consider(c, false).options[ACT].0);
        let act = s.sim.genesis().rules.processes[ACT].clone();
        s.sim.deliberate(a, &act);
        s.sim.deliberate(a, &act);
        let readings = scoped_readout(&mut s);
        let count = |scope: &DescentScope| {
            readings
                .iter()
                .find(|r| &r.scope == scope)
                .unwrap()
                .tally
                .decisions
        };
        assert_eq!((count(&left), count(&right)), (1, 0));
        assert!(
            scoped_readout(&mut s)
                .iter()
                .all(|r| r.tally.decisions == 0)
        );
        assert_eq!(
            readout(&mut s)
                .iter()
                .find(|r| r.lineage == LINE)
                .unwrap()
                .tally
                .decisions,
            1
        );
    }
}

#[test]
fn a_corrupt_last_stay_or_a_sibling_receipt_cannot_spend_a_valid_first_batch() {
    let (mut s, [a, b, c, _]) = world(Execution::Grouped, [1, 3], 0);
    let (left, right) = (scope(&s, a), scope(&s, c));
    practice(&mut s, a);
    let mut input = BoundaryInput::read(&s.sim, left.clone(), 0).unwrap();
    input.members[0].count += 1;
    assert!(preview(&s.sim, &input).is_err());
    let stale = review(&s, &left);
    practice(&mut s, b);
    let valid = review(&s, &left);
    let stay = review(&s, &right);
    let mut swapped = valid.clone();
    swapped.scope = right.clone();
    swapped.source = stay.source.clone();
    let mut altered = stay.clone();
    altered.behavior.policy.as_mut().unwrap().residue.priority = 1;
    let mut forged = valid.clone();
    forged.credited.clear();
    let before = s.sim.state_hash();
    for bad in [
        vec![stale],
        vec![forged],
        vec![valid.clone(), altered],
        vec![valid.clone(), swapped],
        vec![valid.clone(), valid.clone()],
        vec![stay.clone(), valid.clone()],
    ] {
        assert!(admit(&mut s.sim, &bad).is_err());
        assert_eq!(before, s.sim.state_hash());
    }
    let legacy = Command::Policy {
        lineage: LINE.into(),
        policy: policy(&s, &left),
    };
    assert!(s.command(legacy).is_err());
    assert!(s.entries.is_empty());
    assert!(admit(&mut s.sim, &[valid, stay]).unwrap());
}

#[test]
fn a_balanced_batch_counts_once_and_never_consumes_its_siblings_practice() {
    let (mut s, [a, b, c, d]) = world(Execution::Individuals, [1, 3], 0);
    let (left, right) = (scope(&s, a), scope(&s, c));
    s.sim.learn_step(a, &[HUNGER], 1, true);
    s.sim.learn_step(b, &[HUNGER], 1, false);
    for id in [c, d] {
        s.sim.learn_step(id, &[HUNGER], 1, false);
    }
    let balanced = review(&s, &left);
    assert_eq!(balanced.credited, vec![a, b]);
    assert!(admit(&mut s.sim, &[balanced]).unwrap());
    let p = policy(&s, &left);
    assert_eq!(p.drives[HUNGER], UNIT);
    assert_eq!(p.absorption.unwrap().count, 1);
    assert!(review(&s, &left).credited.is_empty());
    let negative = review(&s, &right);
    assert_eq!(negative.credited, vec![c, d]);
    assert!(admit(&mut s.sim, &[negative]).unwrap());
    assert_eq!(policy(&s, &right).drives[HUNGER], UNIT - 4);
}

#[test]
fn own_draws_are_ranked_before_limiting_and_the_shared_baseline_does_not_drift() {
    let (mut s, [a, b, c, d]) = world(Execution::Grouped, [1, 3], 5);
    let (left, right) = (scope(&s, a), scope(&s, c));
    for (key, ids) in [(&left, [a, b]), (&right, [c, d])] {
        let choices = scoped_candidates(&s, key);
        assert_eq!(choices.len(), 1);
        let (id, moved) = &choices[0];
        assert!(ids.contains(id));
        assert_eq!(&s.sim.expressed(*id, 5).unwrap(), moved);
    }
    let initial = policy(&s, &right);
    let receipt = review(&s, &left);
    assert!(admit(&mut s.sim, &[receipt]).unwrap());
    assert!(!local(&s.sim, &left).unwrap().specialized.is_empty());
    assert_eq!(policy(&s, &right), initial);
    assert_eq!(s.sim.state.lineages[LINE].policy.as_ref(), Some(&initial));
}

#[test]
fn deliberate_edits_cannot_overwrite_specialization_even_after_numeric_convergence() {
    let (mut s, [a, _, c, _]) = world(Execution::Grouped, [1, 3], 0);
    let (left, right) = (scope(&s, a), scope(&s, c));
    let mut authored = policy(&s, &left);
    let mut moved = authored.clone();
    moved.drives[0] += 1;
    moved.hidden[0][1] += 1;
    moved.out[0] += 1;
    assert!(local_edit(&mut s.sim, &left, &moved).unwrap());
    assert!(local_edit(&mut s.sim, &left, &authored).unwrap());
    assert_eq!(policy(&s, &left), policy(&s, &right));
    authored.drives[0] += 2;
    authored.hidden[0][1] += 2;
    authored.out[0] += 2;
    authored.priority -= 1;
    assert!(shared_edit(&mut s.sim, LINE, &authored).unwrap());
    let held = policy(&s, &left);
    assert_eq!(held.drives[0], UNIT);
    assert_eq!((held.hidden[0][1], held.out[0]), (0, 0));
    assert_eq!(held.priority, authored.priority);
    assert_eq!(policy(&s, &right), authored);
    let before = s.sim.state_hash();
    for mut bad in [authored.clone(), held] {
        bad.acts.insert(ACT.into(), 4);
        assert!(local_edit(&mut s.sim, &left, &bad).is_err());
        assert!(shared_edit(&mut s.sim, LINE, &bad).is_err());
    }
    authored.out.pop();
    assert!(shared_edit(&mut s.sim, LINE, &authored).is_err());
    assert_eq!(s.sim.state_hash(), before);
}

#[test]
fn no_share_and_extinction_cannot_force_an_absorption() {
    let (mut s, [a, b, _, _]) = world(Execution::Grouped, [0, 1], 0);
    let left = scope(&s, a);
    practice(&mut s, a);
    assert!(review(&s, &left).credited.is_empty());
    for id in [a, b] {
        s.sim.state.population.lift(id).unwrap().alive = false;
    }
    let input = BoundaryInput::read(&s.sim, left.clone(), 0).unwrap();
    assert!(input.members.is_empty());
    let receipt = preview(&s.sim, &input).unwrap();
    assert!(!admit(&mut s.sim, &[receipt]).unwrap());
    assert!(scoped_candidates(&s, &left).is_empty());
}

#[test]
fn fractional_carry_and_saturation_are_local_and_tampering_is_refused() {
    let (mut s, [a, b, c, _]) = world(Execution::Grouped, [1, 32], 0);
    let (left, right) = (scope(&s, a), scope(&s, c));
    for id in [a, b] {
        practice(&mut s, id);
    }
    let first = review(&s, &left);
    let mut bad = first.clone();
    bad.behavior.policy.as_mut().unwrap().residue.acts.clear();
    assert!(admit(&mut s.sim, &[bad]).is_err());
    assert!(admit(&mut s.sim, &[first]).unwrap());
    let held = policy(&s, &left);
    assert_eq!(held.drives[HUNGER], UNIT);
    assert!(!held.residue.is_empty());
    assert!(policy(&s, &right).residue.is_empty());
    let mut at_cap = held.clone();
    at_cap.drives[HUNGER] = i16::MAX;
    assert!(local_edit(&mut s.sim, &left, &at_cap).unwrap());
    for id in [a, b] {
        practice(&mut s, id);
    }
    let next = review(&s, &left);
    assert!(admit(&mut s.sim, &[next]).unwrap());
    let current = policy(&s, &left);
    assert_eq!(current.drives[HUNGER], i16::MAX);
    assert!(!current.residue.drives.contains_key(&HUNGER));
    assert_eq!(current.acts[ACT], 1);
    assert_eq!(current.absorption.unwrap().count, 2);
    assert!(policy(&s, &right).absorption.is_none());
}

#[test]
fn the_same_credit_weights_and_interval_apply_to_drives_and_preferences() {
    let (mut s, [a, b, c, _]) = world(Execution::Grouped, [1, 3], 0);
    let left = scope(&s, a);
    practice(&mut s, a);
    s.sim.state.tick = 2;
    let groups = &mut s.sim.state.population.groups;
    groups.get_mut(&a).unwrap().offspring = Some(BTreeMap::from([(1, 2)]));
    groups.get_mut(&b).unwrap().offspring = Some(BTreeMap::from([(0, 17)]));
    groups.get_mut(&c).unwrap().offspring = Some(BTreeMap::from([(1, 17)]));
    let at = |since| {
        preview(
            &s.sim,
            &BoundaryInput::read(&s.sim, left.clone(), since).unwrap(),
        )
        .unwrap()
    };
    let current = at(1);
    let shortened = at(2);
    let old = current.behavior.policy.as_ref().unwrap();
    let later = shortened.behavior.policy.as_ref().unwrap();
    assert_eq!((old.drives[HUNGER], old.acts[ACT]), (UNIT + 3, 3));
    assert_eq!((later.drives[HUNGER], later.acts[ACT]), (UNIT + 2, 2));
    assert_ne!(old.absorption, later.absorption);
    let roundtrip = serde_json::from_slice(&serde_json::to_vec(&current).unwrap()).unwrap();
    assert!(admit(&mut s.sim, &[roundtrip]).unwrap());
}

#[test]
fn exhausted_batch_count_is_a_refusal_not_a_stay() {
    let (mut s, [a, _, _, _]) = world(Execution::Individuals, [1, 3], 0);
    let left = scope(&s, a);
    let registry = s
        .sim
        .state
        .lineages
        .get_mut(LINE)
        .unwrap()
        .registry
        .as_mut()
        .unwrap();
    registry
        .local_mut(left.subclade.as_ref())
        .unwrap()
        .behavior
        .policy
        .as_mut()
        .unwrap()
        .absorption = Some(Absorption {
        count: u64::MAX,
        since: 0,
        evidence: "previous".into(),
    });
    practice(&mut s, a);
    let input = BoundaryInput::read(&s.sim, left, 0).unwrap();
    let before = s.sim.state_hash();
    assert!(preview(&s.sim, &input).unwrap_err().contains("overflow"));
    assert_eq!(s.sim.state_hash(), before);
}

#[test]
fn movement_absorption_and_shared_edits_respect_subclade_specialization() {
    use crate::directing::movement::{
        Clause, Demonstration, Input, MovementRule, Settings, Step, To,
    };

    let settings = Settings::default();
    let (mut s, [a, _, c, _]) = world(Execution::Individuals, [1, 1], 0);
    std::sync::Arc::make_mut(&mut s.sim.genesis)
        .rules
        .directing
        .as_mut()
        .unwrap()
        .movement = Some(settings.clone());
    let founded = MovementRule::founded(&settings);
    s.sim
        .state
        .lineages
        .get_mut(LINE)
        .unwrap()
        .movement = Some(founded.clone());

    let (left, right) = (scope(&s, a), scope(&s, c));
    assert_ne!(left, right);

    let stay = Step::new(To::Stay).read(Input::Food, 100);
    let go = Step::new(To::Cell([1, 0, 0])).read(Input::Food, 900);
    let demo = Demonstration {
        member: a,
        tick: 1,
        chosen: To::Cell([1, 0, 0]),
        choices: vec![stay, go],
    };
    let dummy_handback = crate::spatial::Handback {
        actor: a,
        site: 0,
        body_revision: 0,
        terrain_revision: String::new(),
        geometry: crate::spatial::ArrivalGeometry {
            window: crate::operations::Window {
                min: [0, 0],
                max: [16, 16],
                depth: 16,
            },
            pose: crate::spatial::Pose::default(),
            eye: [0, 0, 0],
            places: isometer_space::places::Rules::default(),
        },
        contacts: vec![],
        exertion: None,
    };
    s.entries.push(crate::history::Entry {
        id: "demo:1".into(),
        tick: 0,
        order: s.entries.len() as u64,
        command: crate::Command::AdvanceBirthSpatial {
            ticks: 1,
            terrain: vec![],
            steps: vec![],
            arrivals: vec![],
            births: vec![],
            handbacks: vec![dummy_handback],
        },
        outcome: format!(
            "spatial advanced 1; driven steps {}",
            serde_json::to_string(&vec![demo.clone()]).unwrap()
        ),
    });
    let fitted = s.fit_movement(a).unwrap().unwrap();
    assert_eq!(
        s.sim.state.population.get(a).unwrap().movement.as_ref().unwrap().rule,
        fitted
    );

    let left_rule = s
        .sim
        .scoped_movement(LINE, left.subclade.as_ref())
        .unwrap()
        .clone();
    let right_rule = s
        .sim
        .scoped_movement(LINE, right.subclade.as_ref())
        .unwrap()
        .clone();
    assert_ne!(left_rule, founded);
    assert_eq!(right_rule, founded);
    assert_eq!(s.sim.state.lineages[LINE].movement.as_ref(), Some(&founded));

    let specialized_slots = local(&s.sim, &left)
        .unwrap()
        .movement_specialized
        .clone();
    assert!(!specialized_slots.is_empty());

    let mut left_child = s.sim.state.population.get(a).unwrap().clone();
    left_child.movement = None;
    s.sim.inherit_movement(&mut left_child, 9001);
    assert_eq!(left_child.movement.as_ref().unwrap().rule, left_rule);

    let mut right_child = s.sim.state.population.get(c).unwrap().clone();
    right_child.movement = None;
    s.sim.inherit_movement(&mut right_child, 9002);
    assert_eq!(right_child.movement.as_ref().unwrap().rule, founded);

    let edited = MovementRule::written(
        &settings,
        &[
            Clause {
                when: None,
                prefer: Input::Food,
                weight: -90,
            },
            Clause {
                when: None,
                prefer: Input::Crowding,
                weight: -64,
            },
        ],
    )
    .unwrap();
    crate::directing::movement::admit(&mut s, LINE, None, &edited, None).unwrap();

    let after_left = s
        .sim
        .scoped_movement(LINE, left.subclade.as_ref())
        .unwrap()
        .clone();
    let after_right = s
        .sim
        .scoped_movement(LINE, right.subclade.as_ref())
        .unwrap()
        .clone();
    assert_eq!(after_right, edited);
    for slot in &specialized_slots {
        if let crate::schema::MovementWeight::Direct(i) = *slot {
            assert_eq!(after_left.direct[i], left_rule.direct[i]);
        }
    }
    let crowding_idx = 2 * (Input::Crowding as usize);
    assert!(!specialized_slots.contains(&crate::schema::MovementWeight::Direct(crowding_idx)));
    assert_eq!(after_left.direct[crowding_idx], edited.direct[crowding_idx]);
}
