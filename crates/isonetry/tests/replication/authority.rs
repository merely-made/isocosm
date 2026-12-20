use super::*;

#[test]
fn a_player_commands_its_own_tokens_and_may_not_edit_the_board() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.client_hello(PeerId(10), "B");

    sim.client_intent(PeerId(10), mv(2, (5, 6)));
    sim.client_intent(
        PeerId(10),
        GameEvent::Map(SessionEvent::TokenFaced {
            id: TokenId(2),
            facing: Facing::East,
        }),
    );
    let goblin = sim.host.state().map.token(TokenId(2)).unwrap();
    assert_eq!((goblin.at, goblin.facing), ((5, 6), Facing::East));

    let seq = sim.host.seq();
    let hash = sim.host.log_hash();

    sim.client_intent(PeerId(10), mv(1, (4, 4)));
    assert_eq!(sim.host.state().map.token(TokenId(1)).unwrap().at, (1, 1));

    let grass = sim.host.state().map.tile_kinds.len() as u16 - 1;
    sim.client_intent(
        PeerId(10),
        GameEvent::Map(SessionEvent::TilePlaced {
            layer: isocosm_core::Layer::Ground,
            at: (0, 0),
            kind: isocosm_core::TileKindId(grass),
        }),
    );
    sim.client_intent(
        PeerId(10),
        GameEvent::Map(SessionEvent::ElevationSet {
            at: (0, 0),
            height: 3,
        }),
    );
    sim.client_intent(
        PeerId(10),
        GameEvent::Map(SessionEvent::TokenPlaced(Token {
            id: TokenId(50),
            at: (3, 3),
            facing: Facing::South,
            sprite: "dragon".to_owned(),
            owner: None,
        })),
    );
    sim.client_intent(
        PeerId(10),
        GameEvent::Map(SessionEvent::TokenRemoved { id: TokenId(1) }),
    );
    assert!(
        sim.host.state().map.token(TokenId(1)).is_some(),
        "a player deleted another player's token"
    );
    assert!(
        sim.host.state().map.token(TokenId(50)).is_none(),
        "a player spawned a token onto the board"
    );

    sim.client_intent(PeerId(10), GameEvent::TurnAdd(TokenId(2)));
    sim.client_intent(PeerId(10), GameEvent::TurnSetOrder(vec![TokenId(2)]));
    assert!(sim.host.state().turns.active().is_none());

    sim.client_intent(
        PeerId(10),
        GameEvent::SheetSet {
            token: TokenId(1),
            sheet: sheet("Knight", 0, 1),
        },
    );
    assert!(
        sim.host.state().map.sheets.get(&TokenId(1)).is_none(),
        "a player wrote another token's sheet"
    );
    sim.client_intent(
        PeerId(10),
        GameEvent::CharacterCreated {
            token: Token {
                id: TokenId(50),
                at: (3, 3),
                facing: Facing::South,
                sprite: "hero".to_owned(),
                owner: Some("B".to_owned()),
            },
            sheet: sheet("forged", 20, 12),
        },
    );
    assert!(
        sim.host.state().map.token(TokenId(50)).is_none(),
        "a player authored a complete character"
    );

    assert_eq!(
        sim.host.seq(),
        seq,
        "a refused intent entered the replicated log"
    );
    assert_eq!(sim.host.log_hash(), hash);
    assert_converged(&sim);
}

#[test]
fn a_player_may_emote_for_itself_without_the_host_adjudicating() {
    let mut sim = Sim::new(HostSession::new(snapshot()));
    sim.connect(PeerId(10));
    sim.client_hello(PeerId(10), "B");

    sim.client_intent(
        PeerId(10),
        GameEvent::Emoted {
            token: TokenId(2),
            beat: "cheer".to_owned(),
        },
    );

    let beats = &sim.host.state().last_beats;
    assert_eq!(beats, &[Beat::new(TokenId(2), "cheer")]);
    assert_eq!(
        &sim.clients[&PeerId(10)].state().unwrap().last_beats,
        beats,
        "everyone at the table sees the cheer"
    );
    assert!(sim.host.state().roll_log.is_empty());
    assert_converged(&sim);

    let seq = sim.host.seq();
    sim.client_intent(
        PeerId(10),
        GameEvent::Emoted {
            token: TokenId(1),
            beat: "taunt".to_owned(),
        },
    );
    assert_eq!(sim.host.seq(), seq, "B puppeteered A's knight");

    sim.client_intent(
        PeerId(10),
        GameEvent::Emoted {
            token: TokenId(99),
            beat: "cheer".to_owned(),
        },
    );
    assert_eq!(sim.host.seq(), seq);
    assert_converged(&sim);
}
