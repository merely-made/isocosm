use eponym_sortie::scene;
use eponym_sortie::sortie::SortieEvent;
use eponym_play::identity::{BodyRevisionId, ControlIntent, Tick};
use eponym_sortie::settled::{AUD, BRAM, ODRIS, SELA};
use cosmograph::social::{DeedKind, Premise, Verdict};

fn tick_of(event: &SortieEvent) -> Tick {
    match event {
        SortieEvent::Departed { at }
        | SortieEvent::Fell { at, .. }
        | SortieEvent::Wounded { at, .. }
        | SortieEvent::Downed { at, .. }
        | SortieEvent::PactInvoked { at, .. }
        | SortieEvent::TaggedIn { at, .. }
        | SortieEvent::Tended { at, .. }
        | SortieEvent::TaggedOut { at }
        | SortieEvent::Dug { at, .. }
        | SortieEvent::Took { at, .. }
        | SortieEvent::SharedOut { at, .. }
        | SortieEvent::Returned { at } => *at,
    }
}

#[test]
fn the_sortie_returns_and_replays_to_the_same_hash() {
    let (_, first) = scene::played_through();
    let (_, second) = scene::played_through();

    assert!(first.done(), "the sortie never came home");
    assert!(first.carried.is_some(), "nothing came back");
    assert_eq!(first.hash(), second.hash());
    assert_eq!(first.events, second.events);
    assert_eq!(first.control.log(), second.control.log());
    println!(
        "sortie hash {:#018x}, {} events, {} ticks, {} hewn",
        first.hash(),
        first.events.len(),
        first.tick().0 - scene::DEPART.0,
        first.hewn,
    );
}

#[test]
fn a_tag_in_occurs_mid_action_under_the_pact() {
    let (_, sortie) = scene::played_through();

    let invoked = sortie
        .events
        .iter()
        .find(|event| matches!(event, SortieEvent::PactInvoked { .. }))
        .expect("the pact never fired");
    let tagged_in = sortie
        .events
        .iter()
        .find_map(|event| match event {
            SortieEvent::TaggedIn { at, to } => Some((*at, *to)),
            _ => None,
        })
        .expect("nobody tagged in");
    let tagged_out = sortie
        .events
        .iter()
        .find_map(|event| match event {
            SortieEvent::TaggedOut { at } => Some(*at),
            _ => None,
        })
        .expect("nobody tagged back out");
    let returned = sortie
        .events
        .iter()
        .find_map(|event| match event {
            SortieEvent::Returned { at } => Some(*at),
            _ => None,
        })
        .expect("the sortie never returned");

    assert!(tick_of(invoked).0 > scene::DEPART.0);
    assert!(
        tagged_out.0 > tagged_in.0.0,
        "the rescue took no time at all"
    );
    assert!(tagged_out.0 < returned.0);
    assert_eq!(tagged_in.1, SELA);

    assert!(
        sortie
            .control
            .log()
            .iter()
            .any(|intent| matches!(intent, ControlIntent::TagIn { to, .. } if *to == SELA))
    );
    assert_eq!(sortie.control.played(), AUD);
    assert!(!sortie.control.tagged_in());

    let deeds = sortie.society.deeds();
    let (sela, aud) = (sortie.society.id(SELA), sortie.society.id(AUD));
    assert!(deeds.iter().any(|deed| deed.doer == sela
        && deed.toward == Some(aud)
        && deed.kind.is(cosmograph::social::PERFORMED)));
    assert!(deeds.iter().any(|deed| deed.doer == sela
        && deed.toward == Some(aud)
        && deed.kind.is(eponym_play::vocabulary::STOOD_BY)));
}

#[test]
fn an_injury_persists_as_a_body_revision_fact() {
    let (_, sortie) = scene::played_through();

    let wound = sortie
        .wounds
        .iter()
        .find(|wound| wound.subject == AUD)
        .expect("the played body was never wounded");
    assert!(wound.fell > eponym_sortie::sortie::SAFE_FALL);

    assert_eq!(BodyRevisionId(sortie.society.body_revision(AUD)), wound.revision);

    assert!(sortie.wounds.iter().any(|wound| wound.subject == BRAM));
    assert!(
        !sortie
            .events
            .iter()
            .any(|event| matches!(event, SortieEvent::Downed { who, .. } if *who == BRAM)),
        "a companion downed; only the home body downs"
    );
}

#[test]
fn a_sortie_deed_explains_a_later_answer() {
    let mut before = scene::settled_society();
    let asked = scene::ask_again(&mut before, scene::DEPART);
    assert!(matches!(asked.verdict, Verdict::Counteroffer(_)));

    let (_, sortie) = scene::played_through();
    let mut society = sortie.society;
    let shared_at = sortie
        .events
        .iter()
        .find_map(|event| match event {
            SortieEvent::SharedOut { at, with } if *with == SELA => Some(*at),
            _ => None,
        })
        .expect("the salvage was never shared with Sela");

    let answer = scene::ask_again(&mut society, Tick(sortie.events.len() as u64 + 200));
    assert_eq!(answer.verdict, Verdict::Accept);
    let cited = answer.cited_deeds();
    let sortie_deed = cited
        .iter()
        .find(|id| {
            let deed = society.sim().deed(id).unwrap();
            deed.at == shared_at.0 && deed.kind.is(eponym_play::vocabulary::SHARED) && deed.doer == society.id(AUD)
        })
        .expect("the answer does not cite the sortie's share");
    let deed = society.sim().deed(sortie_deed).unwrap();
    assert_eq!(deed.toward, Some(society.id(SELA)));
}

#[test]
fn a_refusal_stands_and_nobody_is_ordered() {
    let (answers, sortie) = scene::grudged();

    let bram = answers
        .iter()
        .find(|answer| answer.by == sortie.society.id(BRAM))
        .expect("Bram was asked");
    assert_eq!(bram.verdict, Verdict::Refuse);
    assert!(
        bram.premises
            .iter()
            .any(|premise| matches!(premise, Premise::TrustAsked { met: false, .. }))
    );

    assert!(sortie.done(), "the sortie still comes home without a scout");
    let start = sortie.trail()[0].clone();
    for row in sortie.trail() {
        assert_eq!(row[1], start[1], "the refused companion moved");
    }

    assert!(sortie.wounds.iter().all(|wound| wound.subject != BRAM));

    for row in sortie.trail() {
        assert_eq!(row[2], start[2], "a partless companion moved");
    }
    let _ = ODRIS;
}

#[test]
fn the_negotiation_is_real_and_the_agreement_closes() {
    let (answers, sortie) = scene::played_through();

    let bram = answers
        .iter()
        .find(|answer| answer.by == sortie.society.id(BRAM))
        .expect("Bram was asked");
    assert_eq!(bram.verdict, Verdict::Accept);
    assert!(!bram.premises.is_empty());

    let outing = sortie
        .society
        .agreements()
        .find(|agreement| agreement.holder == sortie.society.id(BRAM) && agreement.work == scene::outing())
        .expect("the expedition agreement exists");
    assert!(!outing.standing());
    let ended = sortie
        .society
        .deeds()
        .iter()
        .any(|deed| deed.kind == DeedKind::under(cosmograph::social::AGREEMENT_ENDED, outing.id));
    assert!(ended);
}
