use super::*;
use isometer_core::{Attachment, VolumeRef, Yaw};

fn critter(limb: bool) -> (BodyDocument, Option<PartId>) {
    let mut body = BodyDocument::new(VolumeRef::from_tag(1), [2, 2, 2]);
    let root = body.root;
    if !limb {
        return (body, None);
    }
    let arm = body
        .attach(
            VolumeRef::from_tag(2),
            [6, 1, 1],
            Attachment {
                parent: root,
                offset: [8, 0, 0],
                yaw: Yaw::Zero,
            },
            None,
        )
        .expect("attaches");
    (body, Some(arm))
}

#[test]
fn a_parts_processes_come_from_its_shape() {
    let (body, arm) = critter(true);
    assert_eq!(
        body.processes(body.root),
        &[Process::Intake],
        "a bulk root admits"
    );
    assert_eq!(
        body.processes(arm.unwrap()),
        &[Process::Contract],
        "a long part acts"
    );
}

#[test]
fn a_body_without_an_actuator_reaches_only_its_own_bulk() {
    let (body, _) = critter(false);
    assert!(!body.performs(Process::Contract));
    assert_eq!(
        body.reach(),
        BULK_REACH + 2,
        "its own half-extent, and no further"
    );
}

#[test]
fn growing_a_limb_extends_reach() {
    let (bare, _) = critter(false);
    let (limbed, _) = critter(true);

    assert!(
        limbed.reach() > bare.reach(),
        "{} vs {}",
        limbed.reach(),
        bare.reach()
    );
}

#[test]
fn severing_the_limb_takes_the_reach_with_it() {
    let (mut body, arm) = critter(true);
    let reached = body.reach();

    body.sever(arm.unwrap());

    assert!(body.reach() < reached, "the reach went with the arm");
    assert_eq!(body.reach(), BULK_REACH + 2, "back to bulk");
    assert!(
        !body.performs(Process::Contract),
        "and nothing acts any more"
    );
}

#[test]
fn a_longer_limb_reaches_further_than_a_short_one() {
    let mut short = BodyDocument::new(VolumeRef::from_tag(1), [1, 1, 1]);
    let root = short.root;
    let mut long = short.clone();

    short
        .attach(
            VolumeRef::from_tag(2),
            [3, 1, 1],
            Attachment {
                parent: root,
                offset: [4, 0, 0],
                yaw: Yaw::Zero,
            },
            None,
        )
        .unwrap();
    long.attach(
        VolumeRef::from_tag(2),
        [9, 1, 1],
        Attachment {
            parent: root,
            offset: [10, 0, 0],
            yaw: Yaw::Zero,
        },
        None,
    )
    .unwrap();

    assert!(long.reach() > short.reach(), "length is the reach");
}

#[test]
fn a_failure_says_which_requirement_was_unmet() {
    let (bare, _) = critter(false);
    assert_eq!(
        bare.can_reach(50),
        Err(Unmet::NoProcess {
            capability: Capability::Reach,
            needs: Process::Contract
        })
    );

    let (limbed, _) = critter(true);
    let reach = limbed.reach();
    assert_eq!(
        limbed.can_reach(50),
        Err(Unmet::TooFar {
            reach,
            distance: 50
        })
    );
    assert_eq!(
        limbed.can_reach(reach),
        Ok(()),
        "and what it can do, it can do"
    );
}

#[test]
fn the_registry_and_the_native_view_agree() {
    let registry = Registry::native();
    for role in Role::ALL {
        let via_registry: Vec<Process> =
            registry.seeds(role).filter_map(|def| def.native).collect();
        assert_eq!(
            via_registry,
            role.processes().to_vec(),
            "{role:?} grows differently in data and in code"
        );
    }
    let mut ids = std::collections::BTreeSet::new();
    for process in Process::ALL {
        let def = registry.of_native(process);
        assert_eq!(def.native, Some(process));
        assert!(ids.insert(def.id.clone()), "duplicate id {:?}", def.id);
        assert_eq!(def.id.namespace, "mesocosm");
    }
    assert_eq!(
        registry.all().count(),
        crate::rules::default_functions().len(),
        "the registry and the catalogue hold different numbers of functions"
    );
    let bound = registry.all().filter(|def| def.native.is_some()).count();
    assert_eq!(bound, Process::ALL.len());
}

#[test]
fn nothing_grows_a_gland() {
    let registry = Registry::native();
    let gland = registry.of_native(Process::Secrete);
    assert!(!gland.seeded(), "a gland is acquired, never grown");
    assert!(
        gland.admits(Role::Plate),
        "and a plate is the shape that carries it"
    );
    for role in Role::ALL {
        assert!(
            !registry
                .seeds(role)
                .any(|def| def.native == Some(Process::Secrete)),
            "{role:?} grows a gland"
        );
    }
    let admitted = registry.all().filter(|def| def.admits(Role::Plate)).count();
    let grown = registry.seeds(Role::Plate).count();
    let catalogue = crate::rules::default_functions();
    let sheet = catalogue.values().filter(|f| {
        f.seeding == crate::rules::Seeding::Grown && f.shapes.contains("part-shape:sheet")
    });
    assert_eq!((admitted, grown), (catalogue.len(), sheet.count()));
}

#[test]
fn a_reference_resolves_to_the_definition_it_addresses() {
    let registry = Registry::native();
    for process in Process::ALL {
        let def = registry.of_native(process);
        let stored = def.reference();
        assert_eq!(
            registry.resolve(stored).map(|found| &found.id),
            Some(&def.id),
            "{process:?} does not resolve to itself"
        );
    }
    let foreign = ProcessRef {
        definition: DefinitionDigest(0),
    };
    assert!(
        registry.resolve(foreign).is_none(),
        "a missing definition must refuse, never substitute"
    );
}

#[test]
fn cached_addresses_match_fresh_definitions_after_admission() {
    let mut defs: Vec<_> = Registry::native().all().cloned().collect();
    defs.reverse();
    defs[0].expressed_by = vec![Role::Limb];
    let registry = Registry::admit(defs).unwrap();
    for def in registry.all() {
        let reference = def.reference();
        assert_eq!(registry.resolve(reference), registry.all()
            .find(|candidate| candidate.digest() == reference.definition));
    }
    assert_eq!(registry.clone(), registry);
    assert!(registry.resolve(ProcessRef { definition: DefinitionDigest(0) }).is_none());
    let mut digests: Vec<_> = registry.all().map(ProcessDef::digest).collect();
    digests.sort_unstable();
    let mut bytes = (digests.len() as u64).to_le_bytes().to_vec();
    for digest in digests { bytes.extend_from_slice(&digest.0.to_le_bytes()); }
    assert_eq!(registry.digest().0, isometer_core::snapshot::hash_bytes(&bytes));
}

#[test]
fn a_rule_bearing_byte_changes_the_digest() {
    let registry = Registry::native();
    let contract = registry.of_native(Process::Contract);
    let tampered = ProcessDef {
        expressed_by: vec![Role::Limb, Role::Plate],
        ..contract.clone()
    };
    assert_ne!(contract.digest(), tampered.digest());
    let ungrown = ProcessDef {
        seeding: Seeding::Acquired,
        ..contract.clone()
    };
    assert_ne!(contract.digest(), ungrown.digest());
    assert_eq!(Registry::native().digest(), Registry::native().digest());

    let mut moved: Vec<ProcessDef> = registry.all().cloned().collect();
    moved
        .iter_mut()
        .find(|def| def.native == Some(Process::Contract))
        .expect("registered")
        .expressed_by = vec![Role::Limb, Role::Plate];
    assert_ne!(
        Registry::admit(moved).expect("no collision").digest(),
        registry.digest(),
        "one definition's tract requirement is the whole ruleset's business"
    );

    let mut reordered: Vec<ProcessDef> = registry.all().cloned().collect();
    reordered.reverse();
    assert_eq!(
        Registry::admit(reordered).expect("no collision").digest(),
        registry.digest(),
        "declaration order is not a rule"
    );
}

#[test]
fn a_plate_is_not_an_actuator() {
    let mut body = BodyDocument::new(VolumeRef::from_tag(1), [1, 1, 1]);
    let root = body.root;
    body.attach(
        VolumeRef::from_tag(2),
        [4, 4, 1],
        Attachment {
            parent: root,
            offset: [6, 0, 0],
            yaw: Yaw::Zero,
        },
        None,
    )
    .unwrap();

    assert_eq!(classify([4, 4, 1]), Role::Plate);
    assert!(!body.performs(Process::Contract));
    assert_eq!(body.reach(), BULK_REACH + 1, "a plate bought no reach");
    assert!(body.performs(Process::Fix), "and a plate fixes");
}

#[test]
fn declaration_order_is_not_rule_bearing() {
    let mut reversed: Vec<_> = Registry::native().all().cloned().collect();
    reversed.reverse();
    let admitted = Registry::admit(reversed).expect("no collision");
    assert_eq!(admitted, *Registry::native(), "canonical order is restored");
    assert_eq!(admitted.digest(), Registry::native().digest());
}

#[test]
fn a_repeated_qualified_id_is_refused() {
    let mut defs: Vec<_> = Registry::native().all().cloned().collect();
    let clash = defs[0].clone();
    defs.push(clash.clone());
    assert_eq!(Registry::admit(defs), Err(clash.id));
}
