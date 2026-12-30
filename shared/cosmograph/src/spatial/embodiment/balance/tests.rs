use super::super::articulation_tests::{quadruped, volume};
use super::*;

#[test]
fn resolved_limb_mass_follows_the_existing_skin_in_fixed_point() {
    let doc = quadruped();
    let v = volume();
    let pose = Grounding::new(&v)
        .with_articulation(true)
        .at(&doc, 384, 384, Yaw::Zero)
        .unwrap();
    let leg = &isometer_core::legs::chains(&doc)[0];
    let mass = Balance::from_parts(&doc, [(leg.foot, 100)]).unwrap();
    let centre = mass
        .at(&doc, &pose.feet, Rotation::at(Yaw::Zero, 0))
        .unwrap();
    let skin = leg.skin(pose.feet[&leg.foot]).unwrap();
    assert_eq!(
        centre,
        [0, 1, 2].map(|k| skin.pad[0][k] + (skin.pad[1][k] - skin.pad[0][k]) / 2)
    );
    let mut feet = pose.feet.clone();
    feet.get_mut(&leg.foot).unwrap()[0] += UNIT / 4;
    let moved = mass.at(&doc, &feet, Rotation::at(Yaw::Zero, 0)).unwrap();
    assert_eq!(moved[0] - centre[0], UNIT / 4);
    for yaw in [Yaw::Quarter, Yaw::Half, Yaw::ThreeQuarter] {
        let rotation = Rotation::at(yaw, 0);
        assert_eq!(
            mass.at(&doc, &feet, rotation).unwrap(),
            rotation.rotate(moved).unwrap()
        );
    }
}

#[test]
fn matter_distribution_changes_native_support_and_scoped_admission() {
    let mut doc = quadruped();
    let ballast = doc
        .attach(
            isometer_core::VolumeRef::from_tag(3),
            [1; 3],
            isometer_core::Attachment {
                parent: doc.root,
                offset: [25, 3, 0],
                yaw: Yaw::Zero,
            },
            None,
        )
        .unwrap();
    let v = volume();
    let pose = Grounding::new(&v)
        .with_articulation(true)
        .at(&doc, 384, 384, Yaw::Zero)
        .unwrap();
    let centred = Balance::from_parts(&doc, [(doc.root, 1000), (ballast, 1)]).unwrap();
    let loaded = Balance::from_parts(&doc, [(doc.root, 1), (ballast, 1000)]).unwrap();
    let mut checks = StrideChecks::new(&v, &doc, &[]).with_balance(Some(centred.clone()));
    assert!(checks.admit(&pose).is_ok());
    let mut checks = checks.with_balance(Some(loaded.clone()));
    assert!(
        checks
            .admit(&pose)
            .unwrap_err()
            .contains("posed matter centre")
    );
    assert!(check_balanced(&v, &doc, &pose, Some(&loaded)).is_err());
    assert!(check_balanced(&v, &doc, &pose, Some(&centred)).is_ok());
    assert!(
        check(&v, &doc, &pose).is_ok(),
        "saved volume policy stays unchanged"
    );
}

#[test]
fn native_part_ledgers_supply_mass_and_zero_or_overflow_is_refused() {
    let sim = super::super::tests::terrain();
    let rules = &sim.genesis().rules;
    let key = rules
        .accounts
        .iter()
        .find(|(_, kind)| matches!(kind, crate::rules::AccountKind::Matter { .. }))
        .unwrap()
        .0;
    let mut entity = sim
        .state()
        .population
        .groups
        .values()
        .next()
        .unwrap()
        .entity
        .clone();
    let entity = std::sync::Arc::make_mut(&mut entity);
    let doc = quadruped();
    entity.parts = doc
        .living()
        .map(|p| (p.id, std::sync::Arc::new(crate::schema::Part::default())))
        .collect();
    std::sync::Arc::make_mut(entity.parts.get_mut(&doc.root).unwrap())
        .matter
        .insert(key.clone(), 321);
    entity.body = Some(doc.clone());
    assert_eq!(Balance::of(&entity, rules).unwrap().mass_mg(), 321);
    assert!(Balance::from_parts(&doc, []).is_err());
    assert!(Balance::from_parts(&doc, [(doc.root, u128::MAX)]).is_err());
}

#[test]
fn bo2_bearing_caps_enforce_limb_area_contract_share_pad_cells_and_root_inventory() {
    let sim = super::super::tests::terrain();
    let rules = &sim.genesis().rules;
    let key = rules
        .accounts
        .iter()
        .find(|(_, kind)| matches!(kind, crate::rules::AccountKind::Matter { .. }))
        .unwrap()
        .0
        .clone();
    let doc = quadruped();
    let v = volume();
    let pose = Grounding::new(&v)
        .with_articulation(true)
        .at(&doc, 384, 384, Yaw::Zero)
        .unwrap();

    let mut entity = sim
        .state()
        .population
        .groups
        .values()
        .next()
        .unwrap()
        .entity
        .clone();
    let entity = std::sync::Arc::make_mut(&mut entity);
    entity.accounts.clear();
    entity.body = Some(doc.clone());
    entity.parts = doc
        .living()
        .map(|p| {
            let mut part = crate::schema::Part::default();
            if p.id != doc.root {
                let cap = crate::anatomy::capacity(p.half_extent);
                part.functions.insert("function:contract".into());
                part.cells.insert("function:contract".into(), cap);
            }
            (p.id, std::sync::Arc::new(part))
        })
        .collect();
    std::sync::Arc::make_mut(entity.parts.get_mut(&doc.root).unwrap())
        .matter
        .insert(key.clone(), 1500);

    let full_strength = Balance::of_bearing(&entity, rules).unwrap();
    assert_eq!(full_strength.mass_mg(), 1500);
    assert!(check_balanced(&v, &doc, &pose, Some(&full_strength)).is_ok());

    entity.accounts.insert(key.clone(), 2200);
    let overloaded = Balance::of_bearing(&entity, rules).unwrap();
    assert_eq!(overloaded.mass_mg(), 3700);
    assert!(
        check_balanced(&v, &doc, &pose, Some(&overloaded))
            .unwrap_err()
            .contains("bearing legs cannot support body mass")
    );

    entity.accounts.clear();
    std::sync::Arc::make_mut(entity.parts.get_mut(&doc.root).unwrap())
        .matter
        .insert(key.clone(), 2550);
    let first_leg = isometer_core::legs::chains(&doc)[0].clone();
    let upper_cap = crate::anatomy::capacity(entity.extent(first_leg.upper));
    std::sync::Arc::make_mut(entity.parts.get_mut(&first_leg.upper).unwrap())
        .cells
        .insert("function:contract".into(), upper_cap / 4);
    let weakened = Balance::of_bearing(&entity, rules).unwrap();
    assert!(check_balanced(&v, &doc, &pose, Some(&weakened)).is_ok());

    let mut three_legs = pose.clone();
    three_legs.feet.get_mut(&first_leg.foot).unwrap()[0] += UNIT;
    let mut checks = StrideChecks::new(&v, &doc, &[]).with_balance(Some(weakened.clone()));
    let walk_rules = Walking {
        balance: true,
        strength: true,
        ..Walking::default()
    };
    assert!(checks.step(&pose, &three_legs, Some(walk_rules)).is_ok());

    let second_leg = isometer_core::legs::chains(&doc)[1].clone();
    let mut move_healthy = pose.clone();
    move_healthy.feet.get_mut(&second_leg.foot).unwrap()[0] += UNIT;
    let healthy_stride = StrideChecks::new(&v, &doc, &[])
        .with_balance(Some(full_strength))
        .step(&pose, &move_healthy, Some(walk_rules))
        .unwrap()
        .unwrap();
    assert!(checks.step(&pose, &move_healthy, Some(walk_rules)).is_err());
    assert!(
        checks
            .check_walk(&pose, &move_healthy, Some(walk_rules), Some(&healthy_stride))
            .unwrap_err()
            .contains("bearing legs cannot support body mass")
    );
}

#[test]
fn body_rules_response_capacity_tracks_reachable_signaling_and_slow_paths() {
    let sim = super::super::tests::terrain();
    let rules = &sim.genesis().rules;
    let doc = quadruped();
    let mut entity = sim
        .state()
        .population
        .groups
        .values()
        .next()
        .unwrap()
        .entity
        .clone();
    let entity = std::sync::Arc::make_mut(&mut entity);
    entity.body = Some(doc.clone());
    let chains = isometer_core::legs::chains(&doc);
    entity.parts = doc
        .living()
        .map(|p| {
            let mut part = crate::schema::Part::default();
            part.cells.insert("function:support".into(), 1);
            (p.id, std::sync::Arc::new(part))
        })
        .collect();

    assert_eq!(
        crate::rules::response_capacity(entity, rules),
        crate::rules::ResponseCapacity::default()
    );

    {
        let root = std::sync::Arc::make_mut(entity.parts.get_mut(&doc.root).unwrap());
        root.functions.insert("function:sense".into());
        root.functions.insert("function:conduct".into());
        root.cells.insert("function:sense".into(), 1);
        root.cells.insert("function:conduct".into(), 4);
    }
    {
        let upper = std::sync::Arc::make_mut(entity.parts.get_mut(&chains[0].upper).unwrap());
        upper.functions.insert("function:gate".into());
        upper.cells.insert("function:gate".into(), 2);
        let lower = std::sync::Arc::make_mut(entity.parts.get_mut(&chains[0].lower).unwrap());
        lower.functions.insert("function:conduct".into());
        lower.cells.insert("function:conduct".into(), 4);
    }

    let neural = crate::rules::response_capacity(entity, rules);
    assert_eq!(neural.remembered, 5);
    assert_eq!(neural.ready, 5);
    assert!(!neural.slow_signaling);

    {
        let upper_cap = crate::anatomy::capacity(entity.extent(chains[0].upper));
        let upper = std::sync::Arc::make_mut(entity.parts.get_mut(&chains[0].upper).unwrap());
        upper.cells.clear();
        upper
            .lost
            .extend((0..upper_cap).map(|i| crate::mosaic::CellId(i.try_into().unwrap())));
    }
    let severed_route = crate::rules::response_capacity(entity, rules);
    assert_eq!(severed_route.remembered, 2);
    assert_eq!(severed_route.ready, 2);

    {
        let root = std::sync::Arc::make_mut(entity.parts.get_mut(&doc.root).unwrap());
        root.cells.remove("function:conduct");
        root.functions.remove("function:conduct");
        root.functions.insert("function:gate".into());
        root.cells.insert("function:gate".into(), 4);
    }
    let slow = crate::rules::response_capacity(entity, rules);
    assert!(slow.slow_signaling);
    assert_eq!(slow.remembered, 2);
    assert_eq!(slow.ready, 2);
}
