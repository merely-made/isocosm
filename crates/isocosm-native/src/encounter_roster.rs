use std::collections::{BTreeMap, BTreeSet};

use super::{Act, Built, Cx, VttEndpoint, game};
use crate::ruleset::{self, Action, State, pathfinder::play};
use chirograph::{AdvertisedAction, IntentEffect};
use cosmograph::Session;
use cosmograph_host::endpoint::disclosure::{Item, NULL, action, card, value};
use cosmograph_overlay::Seat;

pub(super) struct Draft {
    site: u64,
    included: BTreeSet<u64>,
}

#[derive(Clone, Debug)]
pub(crate) enum Edit {
    Review(u64),
    Include { body: u64, include: bool },
    Cancel,
}

pub(super) fn edit(endpoint: &mut VttEndpoint, edit: Edit) -> Result<(), String> {
    let access = endpoint.window.projection()?.access;
    if access.seat != Seat::Dm {
        return Err("an encounter roster needs a GM seat".into());
    }
    let sites = endpoint.world.read_sections(|session, sections| {
        crate::native::current_access(session, access)?;
        crate::native::seats::require_held(&game(sections), access)?;
        if ruleset::edition(sections)? != isocosm_system::pf2e::SYSTEM {
            return Err("encounter rosters require Pathfinder 2e".into());
        }
        let state = State::read(sections)?.ok_or("there are no Pathfinder sheets to review")?;
        Ok::<_, String>(available(&state, session)?)
    })??;
    match edit {
        Edit::Review(site) => {
            let local = sites
                .get(&site)
                .ok_or("the encounter site has no living Pathfinder characters")?;
            endpoint.encounter_draft = Some(Draft {
                site,
                included: local.iter().copied().collect(),
            });
        },
        Edit::Include { body, include } => {
            let draft = endpoint
                .encounter_draft
                .as_mut()
                .ok_or("review a site before editing its roster")?;
            if include {
                if !sites
                    .get(&draft.site)
                    .is_some_and(|locals| locals.contains(&body))
                {
                    return Err(format!(
                        "character {body} is no longer eligible at site {}",
                        draft.site
                    ));
                }
                draft.included.insert(body);
            } else {
                draft.included.remove(&body);
            }
        },
        Edit::Cancel => endpoint.encounter_draft = None,
    }
    Ok(())
}

pub(super) fn available(state: &State, session: &Session) -> Result<BTreeMap<u64, Vec<u64>>, String> {
    let mut sites = play::encounter_sites(&state.current_map(session)?, session);
    if let Some(encounter) = &state.encounter {
        sites.retain(|_, bodies| {
            bodies.retain(|id| !encounter.order.iter().any(|turn| u64::from(turn.token) == *id));
            !bodies.is_empty()
        });
    }
    Ok(sites)
}

pub(super) fn review_action(site: u64, joining: bool) -> (AdvertisedAction, Act) {
    (
        action(
            if joining { "vtt.pf2e-join-encounter" } else { "vtt.pf2e-start-encounter" },
            if joining { "Review reinforcements" } else { "Review encounter roster" },
            "Check who rolls initiative at this site.",
            NULL,
            IntentEffect::Curation,
        ),
        Act::EncounterRoster(Edit::Review(site)),
    )
}

pub(super) fn append(
    built: &mut Built,
    cx: &Cx<'_>,
    session: &Session,
    sites: &BTreeMap<u64, Vec<u64>>,
    joining: bool,
) {
    if cx.cut.access.seat != Seat::Dm {
        return;
    }
    let site_name = |site| {
        session
            .sim
            .state()
            .sites
            .get(&site)
            .and_then(|site| site.authored.as_ref())
            .map_or_else(|| format!("Site {site}"), |place| place.name.clone())
    };
    if let Some(draft) = cx.encounter_draft {
        let local: BTreeSet<_> = sites
            .get(&draft.site)
            .into_iter()
            .flatten()
            .copied()
            .collect();
        let mut values = vec![value("Site", site_name(draft.site))];
        let mut actions = Vec::new();
        let mut acts = Vec::new();
        for body in local.union(&draft.included).copied() {
            let name = session.sim.name_of(body).map_or_else(
                || format!("Character {body}"),
                |name| format!("{name} ({body})"),
            );
            let included = draft.included.contains(&body);
            let eligible = local.contains(&body);
            values.push(value(
                &name,
                match (eligible, included) {
                    (false, _) => "No longer eligible here",
                    (true, true) => "In the encounter",
                    (true, false) => "Outside the encounter",
                },
            ));
            let verb = if included { "Exclude" } else { "Include" };
            actions.push(action(
                &format!("vtt.pf2e-encounter-{}-{body}", verb.to_ascii_lowercase()),
                &format!("{verb} {name}"),
                "Change this character's place in the proposed roster.",
                NULL,
                IntentEffect::Curation,
            ));
            acts.push(Act::EncounterRoster(Edit::Include {
                body,
                include: !included,
            }));
        }
        if !draft.included.is_empty() && draft.included.is_subset(&local) {
            actions.push(action(
                if joining { "vtt.pf2e-confirm-join" } else { "vtt.pf2e-confirm-encounter" },
                if joining { "Join encounter" } else { "Start encounter" },
                if joining { "Roll only the newcomers. A place already passed waits for the next round." }
                    else { "Roll Perception for the confirmed characters. Outside characters keep acting." },
                NULL,
                IntentEffect::DomainTruth,
            ));
            let site = draft.site;
            let bodies = draft.included.iter().copied().collect();
            acts.push(Act::Ruleset(if joining {
                Action::JoinEncounterAt { site, bodies }
            } else {
                Action::StartEncounterAt { site, bodies }
            }));
        } else {
            values.push(value(
                "Roster",
                "Select at least one eligible character and remove anyone who has left.",
            ));
        }
        actions.push(action(
            "vtt.pf2e-cancel-encounter",
            "Cancel review",
            "Return to site selection.",
            NULL,
            IntentEffect::Curation,
        ));
        acts.push(Act::EncounterRoster(Edit::Cancel));
        built.push(
            Item {
                id: format!("pf2e-encounter-roster:{}", draft.site),
                card: card("Encounter roster", values, &[]),
                actions,
            },
            acts,
        );
        return;
    }
    for (&site, bodies) in sites {
        let (action, act) = review_action(site, joining);
        built.push(
            Item {
                id: format!("pf2e-encounter-site:{site}"),
                card: card(
                    site_name(site),
                    vec![value("Eligible characters", bodies.len())],
                    &[],
                ),
                actions: vec![action],
            },
            vec![act],
        );
    }
}
