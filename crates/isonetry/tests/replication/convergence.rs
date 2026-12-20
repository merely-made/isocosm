use super::*;

#[test]
fn from_start_clients_converge_on_host_ordering() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.connect(PeerId(11));
    sim.client_hello(PeerId(11), "A");
    sim.client_hello(PeerId(10), "B");

    sim.host_event(mv(1, (2, 1)));
    sim.client_intent(PeerId(10), mv(2, (5, 6)));
    sim.client_intent(PeerId(11), mv(1, (2, 2)));
    sim.host_event(GameEvent::TurnAdd(TokenId(1)));

    assert_eq!(sim.host.seq(), 4);
    assert_eq!(sim.host.state().map.token(TokenId(1)).unwrap().at, (2, 2));
    assert_eq!(sim.host.state().map.token(TokenId(2)).unwrap().at, (5, 6));
    assert_converged(&sim);
}

#[test]
fn late_joiner_gets_snapshot_plus_tail_and_converges() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.client_hello(PeerId(10), "B");

    sim.host_event(mv(1, (3, 1)));
    sim.client_intent(PeerId(10), mv(2, (4, 6)));
    sim.host_event(GameEvent::TurnAdd(TokenId(1)));
    let hash_at_join = sim.host.log_hash();
    let seq_at_join = sim.host.seq();

    sim.connect(PeerId(20));
    sim.client_hello(PeerId(20), "A");
    let joiner = &sim.clients[&PeerId(20)];
    assert_eq!(joiner.applied(), seq_at_join);
    assert_eq!(joiner.log_hash(), hash_at_join);
    assert_eq!(joiner.state(), Some(sim.host.state()));

    sim.client_intent(PeerId(20), mv(1, (3, 2)));
    sim.host_event(GameEvent::TurnAdvance);
    assert_eq!(sim.host.seq(), 5);
    assert_converged(&sim);
}

#[test]
fn invalid_intent_is_rejected_without_divergence() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.client_hello(PeerId(10), "A");
    sim.host_event(mv(1, (2, 1)));
    let seq = sim.host.seq();
    let hash = sim.host.log_hash();

    sim.client_intent(PeerId(10), mv(1, (99, 0)));
    sim.client_intent(PeerId(10), mv(7, (2, 2)));
    sim.client_intent(PeerId(10), GameEvent::TurnAdd(TokenId(7)));

    assert_eq!(sim.host.seq(), seq, "rejected intents changed the log");
    assert_eq!(sim.host.log_hash(), hash);
    assert_converged(&sim);
}

#[test]
fn forced_movement_is_truth_and_lands_on_the_same_tile_everywhere() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(2),
        sheet: sheet("Goblin", 7, 15),
    });
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(1),
        sheet: sheet("Knight", 12, 16),
    });

    let mut shove = attack_hit(0);
    if let GameEvent::ActionResolved(res) = &mut shove {
        res.action_key = "shove".to_owned();
        res.deltas.clear();
        res.displaced = vec![(TokenId(2), (7, 6))];
        res.beats[1] = Beat::new(TokenId(2), "shoved-e");
    }
    sim.host_event(shove);

    let at = |s: &GameSnapshot| s.map.token(TokenId(2)).unwrap().at;
    assert_eq!(at(sim.host.state()), (7, 6), "the goblin was pushed");
    assert_eq!(
        at(sim.clients[&PeerId(10)].state().unwrap()),
        (7, 6),
        "forced movement is game truth, so it cannot be left to each peer"
    );
    assert_converged(&sim);
}

#[test]
fn turn_order_replicates() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.client_hello(PeerId(10), "A");
    sim.host_event(GameEvent::TurnAdd(TokenId(1)));
    sim.host_event(GameEvent::TurnAdd(TokenId(2)));
    sim.client_intent(PeerId(10), GameEvent::TurnAdvance);

    assert_eq!(sim.host.state().turns.active(), Some(TokenId(2)));
    sim.client_intent(PeerId(10), GameEvent::TurnAdvance);
    assert_eq!(
        sim.host.state().turns.active(),
        Some(TokenId(2)),
        "a player ended a turn that was not its own"
    );
    sim.host_event(GameEvent::TurnRemove(TokenId(2)));
    assert_eq!(sim.host.state().turns.active(), Some(TokenId(1)));
    assert_converged(&sim);
}

#[test]
fn whisper_reaches_only_the_named_player() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.connect(PeerId(20));
    sim.client_hello(PeerId(10), "alice");
    sim.client_hello(PeerId(20), "bob");

    sim.host_whisper("dm", "alice", "the door is trapped");
    assert_eq!(
        sim.clients[&PeerId(10)].inbox(),
        &[("dm".to_owned(), "the door is trapped".to_owned())]
    );
    assert!(
        sim.clients[&PeerId(20)].inbox().is_empty(),
        "bob does not see alice's whisper"
    );

    sim.host_whisper("dm", "carol", "hello?");
    assert_eq!(sim.clients[&PeerId(10)].inbox().len(), 1);
    assert_converged(&sim);
}

#[test]
fn move_and_facing_batch_orders_atomically() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.client_hello(PeerId(10), "A");
    sim.client_intent(PeerId(10), mv(1, (2, 1)));
    sim.client_intent(
        PeerId(10),
        GameEvent::Map(SessionEvent::TokenFaced {
            id: TokenId(1),
            facing: Facing::East,
        }),
    );
    let t = sim.host.state().map.token(TokenId(1)).unwrap();
    assert_eq!((t.at, t.facing), ((2, 1), Facing::East));
    assert_converged(&sim);
}
