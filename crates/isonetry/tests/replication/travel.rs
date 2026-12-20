use super::*;

fn cross(sim: &mut Sim, token: TokenId) {
    let ruled = isonetry::resolve_transition(sim.host.state(), token, next_request())
        .expect("the traveler is standing on a door");
    sim.host_event(GameEvent::TransitionResolved(ruled));
}

#[test]
fn walking_through_a_door_crosses_maps_and_the_board_follows_the_party() {
    let mut base = two_map_snapshot();
    base.map.tokens[1].owner = None;
    if let Some(field) = base.maps.get_mut("field") {
        field.document = base.map.clone();
    }
    let mut sim = Sim::new(HostSession::new(base));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(1),
        sheet: sheet("Knight", 12, 16),
    });
    sim.host_event(GameEvent::ConditionSet {
        token: TokenId(1),
        condition: "prone".to_owned(),
        value: 1,
        mobility: Some((2, 6)),
    });

    sim.host_event(GameEvent::Map(SessionEvent::TokenMoved {
        id: TokenId(1),
        to: (3, 3),
    }));
    cross(&mut sim, TokenId(1));

    let host = sim.host.state();
    assert_eq!(host.active_map.as_deref(), Some("hut"));
    let knight = host.map.token(TokenId(1)).expect("knight in the hut");
    assert_eq!(knight.at, (1, 1), "landed at the named entry");
    assert_eq!(
        host.map.sheet(TokenId(1)).and_then(|s| s.int("hp_current")),
        Some(12)
    );
    assert!(
        host.map.has_condition(TokenId(1), "prone"),
        "still prone: travel is not a cure"
    );
    assert_eq!(host.map.effective_mobility(TokenId(1), (5, 6)), (2, 6));
    let field = &host.maps["field"].document;
    assert!(field.token(TokenId(1)).is_none());
    assert!(field.sheets.get(&TokenId(1)).is_none());
    assert!(field.token(TokenId(2)).is_some());
    assert_converged(&sim);
}

#[test]
fn arriving_where_your_id_is_taken_mints_a_new_one_and_carries_the_inventory() {
    let mut base = two_map_snapshot();
    base.map.tokens[1].owner = None;
    if let Some(hut) = base.maps.get_mut("hut") {
        hut.document.tokens.push(Token {
            id: TokenId(1),
            at: (4, 4),
            facing: Facing::South,
            sprite: "goblin".to_owned(),
            owner: None,
        });
    }
    if let Some(field) = base.maps.get_mut("field") {
        field.document = base.map.clone();
    }
    let mut sim = Sim::new(HostSession::new(base));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::InventorySet {
        token: TokenId(1),
        inventory: sword_inventory(),
    });
    sim.host_event(GameEvent::Map(SessionEvent::TokenMoved {
        id: TokenId(1),
        to: (3, 3),
    }));
    cross(&mut sim, TokenId(1));

    let host = sim.host.state();
    assert_eq!(host.active_map.as_deref(), Some("hut"));
    let arrivals: Vec<_> = host
        .map
        .tokens
        .iter()
        .filter(|t| t.sprite == "knight")
        .collect();
    assert_eq!(arrivals.len(), 1);
    let new_id = arrivals[0].id;
    assert_ne!(new_id, TokenId(1));
    assert!(
        host.inventories.contains_key(&new_id),
        "the sword crossed too"
    );
    assert!(!host.inventories.contains_key(&TokenId(1)));
    assert_converged(&sim);
}

#[test]
fn split_party_time_drifts_freely_and_travel_reconciles_it() {
    let mut base = two_map_snapshot();
    base.map.tokens[1].owner = None;
    if let Some(field) = base.maps.get_mut("field") {
        field.document = base.map.clone();
    }
    let mut sim = Sim::new(HostSession::new(base));
    sim.connect(PeerId(10));

    sim.host_event(GameEvent::TurnAdd(TokenId(1)));
    sim.host_event(GameEvent::TurnAdd(TokenId(2)));
    for _ in 0..6 {
        sim.host_event(GameEvent::TurnAdvance);
    }
    sim.host_event(GameEvent::TimeAdvanced { ticks: 4 });

    let clock = |s: &GameSnapshot, id: &str| s.clocks.get(id).copied().unwrap_or(0);
    assert_eq!(clock(sim.host.state(), "field"), 7, "3 rounds + 4 declared");
    assert_eq!(
        clock(sim.host.state(), "hut"),
        0,
        "nobody home: no time passes"
    );

    sim.host_event(GameEvent::Map(SessionEvent::TokenMoved {
        id: TokenId(1),
        to: (3, 3),
    }));
    cross(&mut sim, TokenId(1));
    assert_eq!(clock(sim.host.state(), "hut"), 7);
    assert_eq!(
        clock(sim.clients[&PeerId(10)].state().unwrap(), "hut"),
        7,
        "the reconciled clock is truth, so the client holds it too"
    );

    let seq = sim.host.seq();
    sim.client_intent(PeerId(10), GameEvent::TimeAdvanced { ticks: 99 });
    assert_eq!(sim.host.seq(), seq, "a client kept the clock");
    assert_converged(&sim);
}

#[test]
fn travel_off_a_door_is_refused_and_clients_cannot_rule_it() {
    let mut sim = Sim::new(HostSession::new(two_map_snapshot()));
    sim.connect(PeerId(10));
    let seq = sim.host.seq();

    let ruling = isonetry::resolve_transition(sim.host.state(), TokenId(1), next_request());
    assert_eq!(ruling, Err(GameError::NotOnTransition(TokenId(1))));
    assert_eq!(sim.host.seq(), seq, "an off-door travel entered the log");

    sim.client_intent(
        PeerId(10),
        GameEvent::TransitionResolved(TransitionResolved {
            request: next_request(),
            token: TokenId(1),
            from_map: "field".to_owned(),
            to_map: "hut".to_owned(),
            landing: (1, 1),
            arrival: TokenId(1),
            inventory_remaps: Vec::new(),
            destination_clock: 0,
            activated: Some("hut".to_owned()),
        }),
    );
    assert_eq!(sim.host.seq(), seq);
    assert_converged(&sim);
}
