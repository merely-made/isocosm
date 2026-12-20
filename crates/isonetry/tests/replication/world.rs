use super::*;

#[test]
fn discovery_replicates_as_the_party_travels() {
    let mut snap = snapshot();
    snap.world
        .assert(Assertion::Place(Place {
            key: "village".into(),
            name: "Village".into(),
            tags: [].into(),
            map: None,
            position: None,
        }))
        .unwrap();
    snap.world
        .assert(Assertion::Place(Place {
            key: "forest".into(),
            name: "Forest".into(),
            tags: [].into(),
            map: None,
            position: None,
        }))
        .unwrap();
    snap.world
        .assert(Assertion::Route(Route {
            key: "r".into(),
            from: "village".into(),
            to: "forest".into(),
            tags: [].into(),
            weight: 2,
        }))
        .unwrap();
    let mut sim = Sim::new(HostSession::new(snap));
    sim.connect(PeerId(10));

    assert!(!sim.host.state().world.knows("A", "village"));
    sim.host_event(GameEvent::World(WorldEvent::PartyMoved {
        party: "A".into(),
        node: "village".into(),
    }));
    let knows = |s: &GameSnapshot, node: &str| s.world.knows("A", node);
    assert!(knows(sim.host.state(), "village") && knows(sim.host.state(), "forest"));
    assert!(
        knows(sim.clients[&PeerId(10)].state().unwrap(), "forest"),
        "the client shares the party's discovered map"
    );
    assert_converged(&sim);
}

#[test]
fn a_party_travels_the_overmap_and_every_peer_agrees() {
    let mut snap = snapshot();
    snap.world
        .assert(Assertion::Place(Place {
            key: "village".into(),
            name: "Village".into(),
            tags: [].into(),
            map: None,
            position: None,
        }))
        .unwrap();
    snap.world
        .assert(Assertion::Place(Place {
            key: "forest".into(),
            name: "Forest".into(),
            tags: [].into(),
            map: None,
            position: None,
        }))
        .unwrap();
    snap.world
        .assert(Assertion::Route(Route {
            key: "r1".into(),
            from: "village".into(),
            to: "forest".into(),
            tags: [].into(),
            weight: 2,
        }))
        .unwrap();
    let mut sim = Sim::new(HostSession::new(snap));
    sim.connect(PeerId(10));

    sim.host_event(GameEvent::World(WorldEvent::PartyMoved {
        party: "A".into(),
        node: "village".into(),
    }));
    sim.host_event(GameEvent::World(WorldEvent::PartyMoved {
        party: "A".into(),
        node: "forest".into(),
    }));

    let at = |s: &GameSnapshot| s.world.party_at("A").map(str::to_owned);
    assert_eq!(at(sim.host.state()).as_deref(), Some("forest"));
    assert_eq!(
        at(sim.clients[&PeerId(10)].state().unwrap()).as_deref(),
        Some("forest"),
        "the client holds the same overmap position"
    );
    assert_converged(&sim);
}

#[test]
fn a_resolved_travel_moves_the_party_and_ticks_the_clock_on_every_peer() {
    let mut snap = snapshot();
    snap.world
        .assert(Assertion::Place(Place {
            key: "village".into(),
            name: "Village".into(),
            tags: [].into(),
            map: None,
            position: None,
        }))
        .unwrap();
    snap.world
        .assert(Assertion::Place(Place {
            key: "forest".into(),
            name: "Forest".into(),
            tags: [].into(),
            map: Some("forest-map".into()),
            position: None,
        }))
        .unwrap();
    snap.world.party_node.insert("A".into(), "village".into());
    let mut sim = Sim::new(HostSession::new(snap));
    sim.connect(PeerId(10));

    sim.host_event(GameEvent::TravelResolved {
        party: "A".into(),
        to: "forest".into(),
        ticks: 5,
        roll: RollRecord {
            by: "Scout".into(),
            expr: "1d20".into(),
            dice: vec![7],
            total: 7,
        },
        lost: true,
        exhaustion: 2,
        encounter: false,
        forage: 3,
    });

    let at = |s: &GameSnapshot| s.world.party_at("A").map(str::to_owned);
    let clock = |s: &GameSnapshot| s.clocks.get("forest-map").copied().unwrap_or(0);
    let tired = |s: &GameSnapshot| s.map.condition_value(TokenId(1), "exhaustion");
    let food = |s: &GameSnapshot| s.world.party_resource("A", "food");
    assert_eq!(
        at(sim.host.state()).as_deref(),
        Some("forest"),
        "the party arrived"
    );
    assert_eq!(
        clock(sim.host.state()),
        5,
        "arriving advanced the destination's clock"
    );
    assert_eq!(
        tired(sim.host.state()),
        2,
        "the march exhausted the party member"
    );
    assert_eq!(
        at(sim.clients[&PeerId(10)].state().unwrap()).as_deref(),
        Some("forest")
    );
    assert_eq!(
        clock(sim.clients[&PeerId(10)].state().unwrap()),
        5,
        "every peer holds the same arrival time"
    );
    assert_eq!(
        tired(sim.clients[&PeerId(10)].state().unwrap()),
        2,
        "and the same exhaustion -- attrition is replicated truth"
    );
    assert_eq!(
        food(sim.host.state()),
        3,
        "the foraged food joined the party's stores"
    );
    assert_eq!(
        food(sim.clients[&PeerId(10)].state().unwrap()),
        3,
        "and the client holds the same stores"
    );
    assert_eq!(
        sim.host.state().roll_log.len(),
        1,
        "the navigation roll reached the log"
    );
    assert_converged(&sim);
}

#[test]
fn an_encounter_on_the_road_drops_the_party_onto_the_map() {
    let mut snap = two_map_snapshot();
    snap.world
        .assert(Assertion::Place(Place {
            key: "green".into(),
            name: "Green".into(),
            tags: [].into(),
            map: Some("field".into()),
            position: None,
        }))
        .unwrap();
    snap.world
        .assert(Assertion::Place(Place {
            key: "hollow".into(),
            name: "Hollow".into(),
            tags: [].into(),
            map: Some("hut".into()),
            position: None,
        }))
        .unwrap();
    snap.world
        .assert(Assertion::Route(Route {
            key: "r".into(),
            from: "green".into(),
            to: "hollow".into(),
            tags: [].into(),
            weight: 3,
        }))
        .unwrap();
    snap.world.party_node.insert("A".into(), "green".into());
    let mut sim = Sim::new(HostSession::new(snap));
    sim.connect(PeerId(10));

    sim.host_event(GameEvent::TravelResolved {
        party: "A".into(),
        to: "hollow".into(),
        ticks: 3,
        roll: RollRecord {
            by: "?".into(),
            expr: "1d20".into(),
            dice: vec![10],
            total: 10,
        },
        lost: false,
        exhaustion: 0,
        encounter: true,
        forage: 0,
    });

    let active = |s: &GameSnapshot| s.active_map.clone();
    assert_eq!(
        active(sim.host.state()).as_deref(),
        Some("hut"),
        "the peril dropped the party onto the destination's map"
    );
    assert_eq!(
        active(sim.clients[&PeerId(10)].state().unwrap()).as_deref(),
        Some("hut"),
        "on every peer -- an encounter is game truth"
    );
    assert_converged(&sim);
}

#[test]
fn a_client_cannot_pronounce_its_own_travel() {
    let mut snap = snapshot();
    snap.world
        .assert(Assertion::Place(Place {
            key: "village".into(),
            name: "Village".into(),
            tags: [].into(),
            map: None,
            position: None,
        }))
        .unwrap();
    snap.world
        .assert(Assertion::Place(Place {
            key: "forest".into(),
            name: "Forest".into(),
            tags: [].into(),
            map: None,
            position: None,
        }))
        .unwrap();
    snap.world.party_node.insert("A".into(), "village".into());
    let mut sim = Sim::new(HostSession::new(snap));
    sim.connect(PeerId(10));
    let seq = sim.host.seq();

    sim.client_intent(
        PeerId(10),
        GameEvent::TravelResolved {
            party: "A".into(),
            to: "forest".into(),
            ticks: 1,
            roll: RollRecord {
                by: "?".into(),
                expr: "1d20".into(),
                dice: vec![20],
                total: 20,
            },
            lost: false,
            exhaustion: 0,
            encounter: false,
            forage: 0,
        },
    );
    assert_eq!(
        sim.host.seq(),
        seq,
        "a forged travel verdict entered the log"
    );
    assert_eq!(
        sim.host.state().world.party_at("A").as_deref(),
        Some("village"),
        "the party did not move"
    );
    assert_converged(&sim);
}

#[test]
fn a_granted_player_plays_a_faction_and_a_stranger_may_not() {
    let mut snap = snapshot();
    snap.map.tokens[1].owner = Some("tide".to_owned());
    snap.world
        .assert(Assertion::Faction(Faction {
            authored: Authored {
                key: "tide".into(),
                name: "Tide Court".into(),
                tags: ["river".into()].into(),
                claims: [].into(),
            },
            ..Default::default()
        }))
        .unwrap();
    let mut sim = Sim::new(HostSession::new(snap));
    sim.connect(PeerId(10));
    sim.client_hello(PeerId(10), "B");

    sim.client_intent(
        PeerId(10),
        GameEvent::Emoted {
            token: TokenId(2),
            beat: "cheer".to_owned(),
        },
    );
    assert!(
        sim.host.state().last_beats.is_empty(),
        "a stranger cannot command a faction's token"
    );

    sim.host_event(GameEvent::World(WorldEvent::FactionControlSet {
        faction: "tide".to_owned(),
        player: Some("B".to_owned()),
    }));
    sim.client_intent(
        PeerId(10),
        GameEvent::Emoted {
            token: TokenId(2),
            beat: "cheer".to_owned(),
        },
    );
    assert_eq!(
        sim.host.state().last_beats,
        &[Beat::new(TokenId(2), "cheer")],
        "a granted player commands the faction's token as its own"
    );

    sim.host_event(GameEvent::World(WorldEvent::FactionControlSet {
        faction: "tide".to_owned(),
        player: None,
    }));
    sim.client_intent(
        PeerId(10),
        GameEvent::Emoted {
            token: TokenId(2),
            beat: "taunt".to_owned(),
        },
    );
    assert_eq!(
        sim.host.state().last_beats,
        &[Beat::new(TokenId(2), "cheer")],
        "after revoke the channel is the DM's again, so the taunt never played"
    );
    assert_converged(&sim);
}
