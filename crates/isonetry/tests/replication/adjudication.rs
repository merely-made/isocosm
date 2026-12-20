use super::*;

#[test]
fn a_resolved_attack_replicates_and_lands_on_every_peer() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(1),
        sheet: sheet("Knight", 12, 16),
    });
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(2),
        sheet: sheet("Goblin", 7, 15),
    });

    sim.host_event(attack_hit(5));

    let hp = |s: &GameSnapshot| s.map.sheet(TokenId(2)).unwrap().int("hp_current");
    assert_eq!(hp(sim.host.state()), Some(2), "7 hp less 5 damage");
    assert_eq!(hp(sim.clients[&PeerId(10)].state().unwrap()), Some(2));
    assert_eq!(
        sim.host
            .state()
            .map
            .sheet(TokenId(1))
            .unwrap()
            .int("hp_current"),
        Some(12)
    );
    assert_eq!(sim.host.state().roll_log.len(), 2);
    let beats = &sim.clients[&PeerId(10)].state().unwrap().last_beats;
    assert_eq!(
        beats.len(),
        2,
        "the client must see the exchange to play it"
    );
    assert_eq!(beats[1], Beat::new(TokenId(2), "recoil"));
    assert_converged(&sim);
}

#[test]
fn a_killing_blow_replicates_and_the_fallen_lose_their_turn() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(1),
        sheet: sheet("Knight", 12, 16),
    });
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(2),
        sheet: sheet("Goblin", 7, 15),
    });
    sim.host_event(GameEvent::TurnAdd(TokenId(1)));
    sim.host_event(GameEvent::TurnAdd(TokenId(2)));

    let mut lethal = attack_hit(7);
    if let GameEvent::ActionResolved(res) = &mut lethal {
        res.defeated = vec![TokenId(2)];
        res.beats[1] = Beat::new(TokenId(2), "fall");
    }
    sim.host_event(lethal);

    let down = |s: &GameSnapshot| s.map.is_defeated(TokenId(2));
    assert!(down(sim.host.state()));
    assert!(
        down(sim.clients[&PeerId(10)].state().unwrap()),
        "the client must know it fell, or it will still let you swing at it"
    );

    assert_eq!(sim.host.state().turns.active(), Some(TokenId(1)));
    sim.host_event(GameEvent::TurnAdvance);
    assert_eq!(sim.host.state().turns.active(), Some(TokenId(1)));
    assert_converged(&sim);
}

#[test]
fn allegiance_replicates_and_a_convinced_creature_joins_your_side() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));

    let mut won = attack_hit(0);
    if let GameEvent::ActionResolved(res) = &mut won {
        res.action_key = "convince".to_owned();
        res.deltas.clear();
        res.owner_changes = vec![(TokenId(2), Some("A".to_owned()))];
        res.beats[1] = Beat::new(TokenId(2), "cheer");
    }
    sim.host_event(won);

    let owner = |s: &GameSnapshot| s.map.token(TokenId(2)).unwrap().owner.clone();
    assert_eq!(
        owner(sim.host.state()).as_deref(),
        Some("A"),
        "the goblin joined A"
    );
    assert_eq!(
        owner(sim.clients[&PeerId(10)].state().unwrap()).as_deref(),
        Some("A"),
        "allegiance is game truth, so the client holds it too"
    );
    assert_eq!(
        sim.host
            .state()
            .map
            .sheet(TokenId(2))
            .and_then(|s| s.int("hp_current")),
        None,
        "no sheet was bound, and none was needed to change owner"
    );
    assert_converged(&sim);
}

#[test]
fn a_condition_and_its_numbers_replicate_and_standing_up_restores_them() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(2),
        sheet: sheet("Goblin", 7, 15),
    });

    let mut trip = attack_hit(0);
    if let GameEvent::ActionResolved(res) = &mut trip {
        res.action_key = "trip".to_owned();
        res.deltas.clear();
        res.conditions = vec![(TokenId(2), "prone".to_owned(), 1)];
        res.mobility = vec![(TokenId(2), Some((2, 6)))];
    }
    sim.host_event(trip);

    let check = |s: &GameSnapshot| {
        (
            s.map.has_condition(TokenId(2), "prone"),
            s.map.effective_mobility(TokenId(2), (5, 6)),
        )
    };
    assert_eq!(check(sim.host.state()), (true, (2, 6)));
    assert_eq!(
        check(sim.clients[&PeerId(10)].state().unwrap()),
        (true, (2, 6)),
        "the client computes fog and reach locally, so it must hold the numbers"
    );

    sim.host_event(GameEvent::ConditionSet {
        token: TokenId(2),
        condition: "prone".to_owned(),
        value: 0,
        mobility: None,
    });
    assert_eq!(check(sim.host.state()), (false, (5, 6)));
    assert_eq!(
        check(sim.clients[&PeerId(10)].state().unwrap()),
        (false, (5, 6))
    );
    assert_converged(&sim);

    let seq = sim.host.seq();
    sim.client_intent(
        PeerId(10),
        GameEvent::ConditionSet {
            token: TokenId(2),
            condition: "blinded".to_owned(),
            value: 1,
            mobility: Some((5, 0)),
        },
    );
    assert_eq!(sim.host.seq(), seq, "a client ruled on a condition");
    assert_converged(&sim);
}

#[test]
fn a_client_asks_and_the_host_adjudicates() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.client_hello(PeerId(10), "A");

    sim.client_action(
        PeerId(10),
        ActionIntent::new(TokenId(1), TokenId(2), "attack"),
    );

    assert_eq!(sim.host.seq(), 0, "an ask is not a fact");
    let queued = sim.host.take_action_intents();
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].actor, TokenId(1));
    assert_eq!(queued[0].action_key, "attack");
    assert!(sim.host.take_action_intents().is_empty());
    assert_converged(&sim);
}

#[test]
fn a_client_may_only_act_with_its_own_tokens() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.client_hello(PeerId(10), "B");

    sim.client_action(
        PeerId(10),
        ActionIntent::new(TokenId(1), TokenId(2), "attack"),
    );
    assert!(
        sim.host.take_action_intents().is_empty(),
        "B queued an action for A's knight"
    );
    assert_converged(&sim);
}

#[test]
fn a_client_cannot_pronounce_its_own_verdict() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(1),
        sheet: sheet("Knight", 12, 16),
    });
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(2),
        sheet: sheet("Goblin", 7, 15),
    });
    let seq = sim.host.seq();
    let hash = sim.host.log_hash();

    sim.client_intent(PeerId(10), attack_hit(999));

    assert_eq!(sim.host.seq(), seq, "a forged verdict entered the log");
    assert_eq!(sim.host.log_hash(), hash);
    assert_eq!(
        sim.host
            .state()
            .map
            .sheet(TokenId(2))
            .unwrap()
            .int("hp_current"),
        Some(7),
        "the goblin took damage from an unadjudicated claim"
    );
    assert_converged(&sim);
}

#[test]
fn a_resolution_addressing_an_unsheeted_token_is_refused_whole() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(1),
        sheet: sheet("Knight", 12, 16),
    });
    let seq = sim.host.seq();

    sim.host_event(attack_hit(5));

    assert_eq!(
        sim.host.seq(),
        seq,
        "a half-appliable resolution entered the log"
    );
    assert_converged(&sim);
}

#[test]
fn a_graded_condition_replicates_at_its_magnitude() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(2),
        sheet: sheet("Goblin", 7, 15),
    });

    let mut fear = attack_hit(0);
    if let GameEvent::ActionResolved(res) = &mut fear {
        res.action_key = "demoralize".to_owned();
        res.deltas.clear();
        res.conditions = vec![(TokenId(2), "frightened".to_owned(), 2)];
    }
    sim.host_event(fear);

    let value = |s: &GameSnapshot| s.map.condition_value(TokenId(2), "frightened");
    assert_eq!(value(sim.host.state()), 2);
    assert_eq!(
        value(sim.clients[&PeerId(10)].state().unwrap()),
        2,
        "the magnitude is game truth, so the client holds 2, not merely 'frightened'"
    );
    assert_converged(&sim);
}

#[test]
fn per_turn_counters_replicate_and_reset_when_the_turn_comes_round() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(1),
        sheet: sheet("Knight", 12, 16),
    });
    sim.host_event(GameEvent::SheetSet {
        token: TokenId(2),
        sheet: sheet("Goblin", 7, 15),
    });
    sim.host_event(GameEvent::TurnAdd(TokenId(1)));
    sim.host_event(GameEvent::TurnAdd(TokenId(2)));

    let strike = || {
        let mut e = attack_hit(3);
        if let GameEvent::ActionResolved(res) = &mut e {
            res.turn_counters = vec![
                (TokenId(1), "actions_spent".to_owned(), 1),
                (TokenId(1), "strikes".to_owned(), 1),
            ];
        }
        e
    };
    sim.host_event(strike());
    sim.host_event(strike());

    let spent = |s: &GameSnapshot| s.map.turn_counter(TokenId(1), "actions_spent");
    assert_eq!(spent(sim.host.state()), 2);
    assert_eq!(spent(sim.clients[&PeerId(10)].state().unwrap()), 2);
    assert_eq!(sim.host.state().map.turn_counter(TokenId(1), "strikes"), 2);

    sim.host_event(GameEvent::TurnAdvance);
    assert_eq!(sim.host.state().turns.active(), Some(TokenId(2)));
    assert_eq!(
        spent(sim.host.state()),
        2,
        "another token's turn does not refill yours"
    );

    sim.host_event(GameEvent::TurnAdvance);
    assert_eq!(sim.host.state().turns.active(), Some(TokenId(1)));
    assert_eq!(
        spent(sim.host.state()),
        0,
        "the knight's own turn refilled its actions"
    );
    assert_eq!(spent(sim.clients[&PeerId(10)].state().unwrap()), 0);
    assert_converged(&sim);
}
