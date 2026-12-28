use chirograph::IntentEffect;
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use cosmograph_overlay::{EntityHandle, Seat, vtt::{PartyAction, PartyIntent, TimeIntent, VttIntent}};
use crate::native::{GameBindings, SharedRosterInput, WindowReading, time};

use super::{Act, Built, Cx, VttEndpoint};

const DOMAIN: IntentEffect = IntentEffect::DomainTruth;

pub(crate) fn roster(endpoint: &VttEndpoint, player: Option<u64>) -> Result<Vec<u8>, String> {
    endpoint.read(|_, bytes| {
        let game = GameBindings::decode(bytes)?;
        let mut players = game.shared_players().cloned().unwrap_or_default();
        if let Some(player) = player && !players.remove(&player) { players.insert(player); }
        let input = SharedRosterInput { version: 1, expected_roster_revision: game.roster_revision(), players };
        serde_json::to_vec(&input).map_err(|e| e.to_string())
    })
}

pub(crate) fn build(endpoint: &VttEndpoint, cx: &Cx) -> Result<Built, String> {
    let access = cx.cut.access;
    let (seat, participant, subject) = (access.seat, access.participant.0, access.subject.map(|id| id.0));
    let party = cx.party.map(str::to_owned);
    let mut built = Built::new();
    endpoint.world.read_sections(|session, sections| {
        let bytes = sections.get(super::MODE).map_or(&[][..], Vec::as_slice);
        let game = GameBindings::decode(bytes)?;
        super::encounter_board::append(&mut built, cx, session, sections, &game)?;
        let players = game.shared_players();
        super::table_seats::build(&mut built, cx, &game);
        let reading = WindowReading::new(session, &cx.cut.visible);
        let mut values: Vec<_> = reading.characters().into_iter().map(|(key, id)| value("Character", format!("{key} ({id})")))
            .collect();
        values.extend(reading.sites().into_iter().map(|(key, id)| value("Site", format!("{key} ({id})"))));
        built.push(Item { id: "seat".into(), card: card("Your seat", values, &["seat"]), actions: Vec::new() }, Vec::new());
        offer_time(&mut built, cx, session, sections, &game)?;
        if seat == Seat::Dm {
            if players.is_none() {
                built.push(Item { id: "roster".into(), card: card("Saved players", vec![value("Roster", "not configured")], &["roster"]),
                    actions: vec![action("vtt.roster-empty", "Configure an empty player roster",
                        "Start the saved table roster.", NULL, DOMAIN)] }, vec![Act::Roster(None)]);
            }
            let others = session.sim.state().population.groups.iter()
                .filter(|(_, group)| cosmograph::directing::is_participant(&group.entity))
                .flat_map(|(first, group)| *first..*first + group.count);
            for player in others {
                let bound = players.is_some_and(|p| p.contains(&player));
                let label = format!("{} player {player}", if bound { "Unbind" } else { "Bind" });
                built.push(Item { id: format!("player:{player}"), card: card(format!("Player {player}"),
                    vec![value("Saved", bound)], &["player"]),
                    actions: vec![action("vtt.roster-toggle", &label, "Bind or unbind this player in the saved roster.",
                        NULL, DOMAIN)] }, vec![Act::Roster(Some(player))]);
            }
        }
        for name in session.sim.genesis().rules.party_relations.keys() {
            let selected = party.as_deref() == Some(name.as_str());
            built.push(Item { id: format!("party:{name}"), card: card(name,
                vec![value("Selected", selected)], &["party"]),
                actions: vec![action("vtt.read-party", "Read this party", "Choose this party for this window.", NULL,
                    IntentEffect::Curation)] }, vec![Act::SelectParty(name.clone())]);
        }
        let own: Vec<u64> = match &party {
            Some(party) => cosmograph::party::members(&session.sim, party)?.into_iter()
                .filter(|m| m.participant == participant).map(|m| m.member).collect(),
            None => Vec::new(),
        };
        if seat != Seat::CreativeObserver {
            for member in session.sim.played(participant) {
                let mut actions = Vec::new();
                let mut acts = Vec::new();
                if subject != Some(member) {
                    actions.push(action("vtt.view-as", &format!("View as body {member}"),
                        "This window sees what this body knows.", NULL, IntentEffect::Curation));
                    acts.push(Act::ViewAs(member));
                }
                actions.push(action("vtt.leave-body", &format!("Put down body {member}"),
                    "Stop playing this body; it acts as itself again.", NULL, DOMAIN));
                acts.push(Act::Leave(member));
                if let Some(party) = &party {
                    let intent = |action| VttIntent::Party(PartyIntent { party: party.clone(), member: EntityHandle(member), action });
                    actions.push(action("vtt.join", &format!("Opt body {member} in"), "Opt this body into the party.", NULL, DOMAIN));
                    acts.push(Act::Send(intent(PartyAction::Join)));
                    if own.contains(&member) {
                        actions.push(action("vtt.disclose", "Share this body's known map", "Disclose what this body knows.", NULL, DOMAIN));
                        acts.push(Act::Disclose { party: party.clone(), member });
                    }
                }
                built.push(Item { id: format!("body:{member}"), card: card(format!("Body {member}"),
                    vec![value("Viewing as", subject == Some(member))], &["played"]), actions }, acts);
                tell_cards(&mut built, session, member)?;
            }
        }
        let Some(party) = party else { return Ok(()) };
        if seat != Seat::CreativeObserver {
            for member in own {
                built.push(Item { id: format!("member:{member}"), card: card(format!("My body {member}"), Vec::new(), &["member"]),
                    actions: vec![action("vtt.leave", &format!("Withdraw my body {member}"), "Withdraw this body from the party.",
                        NULL, DOMAIN)] },
                    vec![Act::Send(VttIntent::Party(PartyIntent { party: party.clone(), member: EntityHandle(member),
                        action: PartyAction::Leave }))]);
            }
        }
        match crate::native::party::read_party(session, access, &party) {
            Err(reason) => built.push(Item { id: "map".into(), card: card("Party map", vec![value("Refused", reason)], &["map"]),
                actions: Vec::new() }, Vec::new()),
            Ok(map) => {
                for place in map.places.values() {
                    let label = place.authored.as_ref().map(|p| p.key.as_str()).unwrap_or("Site");
                    built.push(Item { id: format!("place:{}", place.site), card: card(format!("{label} ({})", place.site),
                        Vec::new(), &["place"]), actions: Vec::new() }, Vec::new());
                }
                for route in &map.routes {
                    built.push(Item { id: format!("route:{}", cosmograph::digest(route)), card: card(
                        format!("Route {} to {}", route.from, route.to), vec![value("Ticks", route.travel), value("Account", route.description())], &["route"]),
                        actions: Vec::new() }, Vec::new());
                }
                let mut values = vec![value("Recorded disclosures", map.records.len())];
                values.extend(map.events.iter().map(|key| match session.sim.state().events.get(key) {
                    Some(event) => value(key.as_str(), format!("tick {}: {}", event.tick, event.authored.as_ref()
                        .map(|line| format!("{}: {}", line.kind, line.text))
                        .unwrap_or_else(|| format!("{}: subject {:?}, object {:?}", event.process, event.subject, event.object)))),
                    None => value(key.as_str(), "materialised event unavailable"),
                }));
                built.push(Item { id: "map".into(), card: card("Party map", values, &["map"]), actions: Vec::new() }, Vec::new());
            },
        }
        Ok::<(), String>(())
    })??;
    Ok(built)
}

fn tell_cards(built: &mut Built, session: &cosmograph::Session, teller: u64) -> Result<(), String> {
    let state = session.sim.state();
    let Some(site) = state.population.get(teller).and_then(|e| e.resident_site()) else { return Ok(()) };
    let routes = session.sim.known_routes(teller)?;
    let places = cosmograph::directing::readings::view(&session.sim, teller,
        cosmograph::directing::readings::Mode::Survival).sites;
    let hearers = state.population.groups.iter().filter(|(id, g)| **id != teller && g.count == 1 && g.entity.alive
        && g.entity.resident_site() == Some(site) && (g.entity.authored.is_some()
            || state.relations.iter().any(|r| r.kind == cosmograph::directing::PLAYS && r.object == **id)))
        .map(|(id, _)| *id);
    let hops = session.sim.genesis().rules.telling().event_hops;
    let handoffs = crate::native::handoff::Handoffs::read(session)?;
    for hearer in hearers.filter(|hearer| !handoffs.retired(*hearer)) {
        use cosmograph::knowing::telling::Topic;
        let (mut actions, mut acts): (Vec<_>, Vec<_>) = places.iter().map(|place| (
            action(&format!("vtt.tell-{place}"), &format!("Tell body {hearer} about site {place}"),
                "Tell the place's details. Routes are shared separately.", NULL, DOMAIN),
            Act::Tell { teller, hearer, topic: Topic::Place(*place) })).unzip();
        for route in &routes {
            actions.push(action(&format!("vtt.tell-route-{}", cosmograph::digest(route)),
                &format!("Tell body {hearer} about {} to {}, {} ticks: {}", route.from, route.to, route.travel, route.description()),
                "Tell just this account. The hearer may not believe it.", NULL, DOMAIN));
            acts.push(Act::Tell { teller, hearer, topic: Topic::Route(route.evidence.record.clone()) });
        }
        for (event, _) in session.sim.tellable_events(teller, hearer, hops) {
            let handle = cosmograph_overlay::key_handle(&event);
            let what = state.events.get(&event).map_or_else(|| event.clone(), |e| format!("{} at tick {}", e.process, e.tick));
            actions.push(action(&format!("vtt.tell-event-{handle}"), &format!("Tell body {hearer} about {what}"),
                "Tell everything this body knows about the event; the hearer may not believe it.", NULL, DOMAIN));
            acts.push(Act::Tell { teller, hearer, topic: Topic::Event(event) });
        }
        built.push(Item { id: format!("tell:{teller}:{hearer}"), card: card(format!("Body {teller} tells body {hearer}"),
            Vec::new(), &["tell"]), actions }, acts);
    }
    Ok(())
}

pub(super) fn offer_time(
    built: &mut Built, cx: &Cx, session: &cosmograph::Session,
    sections: &std::collections::BTreeMap<String, Vec<u8>>, game: &GameBindings,
) -> Result<(), String> {
    let (seat, participant) = (cx.cut.access.seat, cx.cut.access.participant.0);
    let edition = crate::ruleset::State::read(sections)?;
    let encounter_active = edition.as_ref().is_some_and(|state| state.encounter.is_some());
    let clock = crate::ruleset::elapsed_clock(session, edition.as_ref())?;
    time::validate_bindings(session, game.downtime(), game.time_holds())?;
    let roster = game.shared_roster();
    let players = game.shared_players();
    let rostered = players.is_some_and(|p| p.contains(&participant));
    let mut time_actions = Vec::new();
    let mut time_acts = Vec::new();
    if seat == Seat::Dm && players.is_some() && !encounter_active {
        for ticks in [1u64, 10] {
            time_actions.push(action(&format!("vtt.propose-{ticks}"), &format!("Propose {ticks} ticks"),
                "Propose downtime for the table's consent.", NULL, DOMAIN));
            time_acts.push(Act::Send(VttIntent::Time(TimeIntent::Downtime { ticks })));
        }
        use cosmograph::rules::{Rung, Span};
        let unit = session.sim.genesis().rules.tick_microseconds();
        for rung in [Rung::Day, Rung::Week, Rung::Month, Rung::Year] {
            let ticks = Span::new(1, rung).ticks(unit)?;
            time_actions.push(action(&format!("vtt.propose-{}", rung.name()), &format!("Propose a {} of downtime", rung.name()),
                &format!("Propose a {} ({ticks} ticks) for the table's consent, stepped on the one clock.", rung.name()), NULL, DOMAIN));
            time_acts.push(Act::Send(VttIntent::Time(TimeIntent::Downtime { ticks })));
        }
    } else if seat == Seat::Player && rostered {
        let released = game.time_holds().iter().rev().find(|hold| hold.participant == participant)
            .is_some_and(|hold| hold.released);
        let (label, intent) = if released { ("Take my time hold back", TimeIntent::TakeHold) }
            else { ("Release my time hold", TimeIntent::ReleaseHold) };
        time_actions.push(action("vtt.hold", label, "Hold or release time at this table.", NULL, DOMAIN));
        time_acts.push(Act::Send(VttIntent::Time(intent)));
    }
    if let (Seat::Dm, Some(running)) = (seat, session.sim.daily_running()) {
        let (id, label, intent) = if running {
            ("vtt.sim-off", "Stop the living world", TimeIntent::SimOff)
        } else {
            ("vtt.sim-on", "Resume the living world", TimeIntent::SimOn)
        };
        time_actions.push(action(id, label, "Keep the creatures and ground at their present state while stopped.", NULL, DOMAIN));
        time_acts.push(Act::Send(VttIntent::Time(intent)));
    }
    let mut time_values = vec![value("Tick", clock.tick),
        value("Microseconds per tick", clock.tick_microseconds),
        value("Sub-tick microseconds", clock.remainder_microseconds)];
    if encounter_active {
        time_values.push(value("Advance", "Encounter rounds"));
    }
    built.push(Item { id: "time".into(), card: card("Table time", time_values,
        &["time"]), actions: time_actions }, time_acts);
    for proposal in game.downtime().values() {
        let event = proposal.witness.event;
        let ready = roster.as_ref().map_or_else(|| Err("configure the saved table roster".into()),
            |roster| time::ready(session, proposal, roster, game.time_holds()));
        let (status, available) = match ready {
            Ok(_) if encounter_active => ("Waiting for the encounter to end".to_string(), false),
            Ok(Some(_)) => ("Ready for the GM to choose".to_string(), true),
            Ok(None) => ("Waiting for individual permissions".to_string(), false),
            Err(reason) => (reason, false),
        };
        let values = vec![value("Ticks", proposal.declaration.ticks), value("Status", status)];
        let (actions, acts) = if seat == Seat::Dm && available {
            (vec![action("vtt.advance", "Advance this proposal", "Advance time by this proposal.", NULL, DOMAIN)],
                vec![Act::Send(VttIntent::Time(TimeIntent::Advance { downtime: event }))])
        } else if seat == Seat::Player && rostered
            && roster.as_ref().is_some_and(|r| proposal.require_current(clock.tick, r).is_ok())
            && !proposal.consents.iter().any(|yes| yes.participant == participant) {
            (vec![action("vtt.consent", "Consent to this proposal", "Consent to this downtime.", NULL, DOMAIN)],
                vec![Act::Send(VttIntent::Time(TimeIntent::Consent { downtime: event }))])
        } else { (Vec::new(), Vec::new()) };
        built.push(Item { id: format!("proposal:{}", event.0), card: card(format!("Proposal {}", event.0), values,
            &["proposal"]), actions }, acts);
    }
    Ok(())
}
