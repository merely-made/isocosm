// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "endpoint")]

use chirograph::{
    IntentInvocation, IntentResult, PortableCardV1, ProjectionSnapshot, ResourceRequest,
};
use cosmograph::{
    Command, Execution,
    arrival::Arrival,
    custody::{MountPose, Yaw},
    operations::Window,
    schema::{BodyDocument, Id, Method},
};
use cosmograph_host::world::World;
use cosmograph_overlay::Seat;
use graphshell_endpoint::{IntentSink, PresentationSource, ProjectionCatalog, ProjectionSource};
use isocosm_campaign::ItemId;
use isocosm_native::{
    AUTHORING, MODE, SHEETS, VttEndpoint,
    founding::{Content, PackSet, TableMetadata},
    native::{
        GameBindings,
        items::{self, EntityRef, ItemAction, ItemBindingInput, ItemInput, ItemPlacement},
    },
    ruleset::State,
};
use isonetry::family::{FamilyHost, FamilyLimits, SessionId};

#[path = "support/admitted.rs"]
mod admitted;
#[path = "native_founding/fixture.rs"]
mod content_fixture;
#[path = "support/table.rs"]
mod table;

const ITEM: &str = "test:bound-corpus-book";
const COPY: &str = "ars5:summa:0";
const SUMMA_CARD: &str = "summa:ars5:summa:0";

fn snapshot(endpoint: &mut VttEndpoint, page: &str) -> ProjectionSnapshot {
    let request = endpoint
        .describe()
        .projections
        .into_iter()
        .find(|offer| offer.request.session.0 == page)
        .unwrap()
        .request;
    endpoint.snapshot(request).unwrap()
}

fn click(
    endpoint: &mut VttEndpoint,
    page: &str,
    card: &str,
    intent: &str,
    payload: &impl serde::Serialize,
) -> IntentResult {
    let view = snapshot(endpoint, page);
    let target = view
        .scene
        .active_items_in_order()
        .into_iter()
        .find(|(_, item)| {
            view.scene.tables.sources[item.source.0 as usize]
                .as_ref()
                .unwrap()
                .id
                == card
        })
        .unwrap_or_else(|| panic!("{card} was not disclosed on {page}"))
        .0;
    endpoint
        .invoke(IntentInvocation {
            session: view.session,
            target,
            intent: intent.into(),
            observed_epoch: view.scene.epoch,
            observed_revision: view.scene.revision,
            payload: chirograph::wire::encode(payload).unwrap(),
        })
        .unwrap()
}

fn sheet_cards(endpoint: &mut VttEndpoint) -> Vec<(String, PortableCardV1)> {
    let view = snapshot(endpoint, SHEETS);
    view.scene
        .active_items_in_order()
        .into_iter()
        .map(|(instance, item)| {
            let id = view.scene.tables.sources[item.source.0 as usize]
                .as_ref()
                .unwrap()
                .id
                .clone();
            let offer = &view.presentation.offers_for(instance).unwrap()[0];
            let reply = endpoint
                .resource(ResourceRequest {
                    session: view.session.clone(),
                    resource: offer.resource,
                })
                .unwrap();
            (id, serde_json::from_slice(&reply.bytes).unwrap())
        })
        .collect()
}

fn field<'a>(card: &'a PortableCardV1, label: &str) -> Option<&'a str> {
    card.values
        .iter()
        .find(|value| value.label == label)
        .map(|value| value.value.as_str())
}

fn inert_book(world: &World, actor: Id) -> (Id, ItemPlacement) {
    let (lineage, position, volume_ref) = world
        .read_sections(|session, sections| {
            let game = GameBindings::decode(&sections[MODE]).unwrap();
            let placed = game
                .positions()
                .values()
                .find(|binding| binding.entity == actor)
                .unwrap();
            let actor = session.sim.state().population.get(actor).unwrap();
            let doc = actor.body.as_ref().unwrap();
            (
                actor.lineage.clone(),
                placed.placement.clone(),
                doc.parts[doc.root.0 as usize].volume,
            )
        })
        .unwrap();
    let arrived = world
        .command(Command::Arrive(Arrival {
            lineage,
            site: position.site,
            method: Method::Inert,
            accounts: Default::default(),
            traits: Default::default(),
            skills: Default::default(),
            disposition: [0; 5],
            character: None,
        }))
        .unwrap();
    let entity = arrived.strip_prefix("entity:").unwrap().parse().unwrap();
    world
        .command(Command::Embody {
            entity,
            body: BodyDocument::new(volume_ref, [1, 1, 1]),
        })
        .unwrap();
    let placement = world
        .read(|session| {
            let site = position.site;
            let window = Window {
                min: position.window.min,
                max: position.window.max,
                depth: position.window.depth,
            };
            let geometry = session
                .sim
                .site_geometry(site, &window, position.places)
                .unwrap();
            let volume = session
                .sim
                .volume(site, window.min, window.max, window.depth)
                .unwrap();
            for x in window.min[0] + 1..window.max[0] - 1 {
                for z in window.min[1] + 1..window.max[1] - 1 {
                    if [x, z] == [position.at[0], position.at[2]] {
                        continue;
                    }
                    for y in (volume.datum + 1..volume.ceiling() - 1).rev() {
                        let at = [x, y, z];
                        let Some(patch) = geometry.places.place_at(at) else {
                            continue;
                        };
                        if session
                            .sim
                            .item_clearance(entity, site, MountPose { at, yaw: Yaw::Zero }, &window)
                            .is_ok()
                        {
                            return ItemPlacement {
                                site,
                                patch,
                                at,
                                window: position.window.clone(),
                                places: position.places,
                                body_revision: session
                                    .sim
                                    .state()
                                    .population
                                    .get(entity)
                                    .unwrap()
                                    .body_revision,
                                terrain_revision: session.sim.terrain_revision(),
                            };
                        }
                    }
                }
            }
            panic!("expected a clear native patch in the admitted site");
        })
        .unwrap();
    (entity, placement)
}

fn exercise(with_supplement: bool) {
    let admitted::Admitted {
        world,
        dm,
        player,
        characters,
    } = admitted::admitted_table();
    let draft = content_fixture::draft();
    let edition = if with_supplement {
        PackSet::with_supplements("ars5", &["ars5-covenants".into()].into()).unwrap()
    } else {
        PackSet::bundled("ars5").unwrap()
    };
    let appearance_pin = edition
        .packs
        .iter()
        .find(|pin| pin.id == "ars5-covenants")
        .cloned();
    let content = Content {
        id: "ars-physical-summa".into(),
        name: "Ars physical summa".into(),
        maps: draft.maps,
        storylets: draft.world.storylets,
        rewards: Vec::new(),
        starting_map: draft.starting_map,
        final_storylet: draft.final_storylet,
        table: TableMetadata::default(),
        edition,
    };
    content.validate().unwrap();
    let bytes =
        serde_json::to_vec(&serde_json::json!({"content": content, "origin": null})).unwrap();
    world.put_section("isocosm-native:campaign", bytes).unwrap();
    let actor = characters[1];
    let (entity, placement) = inert_book(&world, actor);
    let mut host = FamilyHost::new(SessionId([92; 16]), world).unwrap();
    let mut gm = VttEndpoint::open(host.world(), dm, Seat::Dm).unwrap();
    let mut guest = VttEndpoint::open(host.world(), player, Seat::Player).unwrap();
    host.drain_records();
    let checkpoint = host.checkpoint().unwrap();
    let input = host
        .read(|session, sections| {
            let book = session.sim.state().population.get(entity).unwrap();
            ItemInput {
                version: 1,
                expected_native: items::source(session),
                expected_game: cosmograph::digest(&sections[MODE]),
                actor,
                body_revision: session
                    .sim
                    .state()
                    .population
                    .get(actor)
                    .unwrap()
                    .body_revision,
                action: ItemAction::AuthorBind(ItemBindingInput {
                    item: ItemId::new(ITEM),
                    entity: EntityRef::Existing(entity),
                    lineage: book.lineage.clone(),
                    stocks: cosmograph::anatomy::books(book),
                    development_seed: None,
                    placement: placement.clone(),
                }),
            }
        })
        .unwrap();
    assert_eq!(
        click(&mut gm, AUTHORING, "authoring", "vtt.apply", &input),
        IntentResult::Accepted
    );
    assert_eq!(
        click(
            &mut gm,
            SHEETS,
            "ars-covenant",
            "vtt.ars-add-summa",
            &serde_json::json!({"subject": "corpus", "level": 12, "quality": 10})
        ),
        IntentResult::Accepted
    );

    let before = host.world().save().unwrap();
    let sequence = host.sequence();
    let rejected = click(
        &mut gm,
        SHEETS,
        SUMMA_CARD,
        "vtt.ars-bind-summa",
        &serde_json::json!({"item": "test:unknown-book"}),
    );
    assert_eq!(
        rejected,
        IntentResult::Rejected {
            reason: "item test:unknown-book has no physical binding".into(),
        }
    );
    assert_eq!(host.sequence(), sequence);
    assert_eq!(host.world().save().unwrap(), before);

    assert_eq!(
        click(
            &mut gm,
            SHEETS,
            SUMMA_CARD,
            "vtt.ars-bind-summa",
            &serde_json::json!({"item": ITEM})
        ),
        IntentResult::Accepted
    );
    let cards = sheet_cards(&mut gm);
    let (_, book) = cards.iter().find(|(id, _)| id == SUMMA_CARD).unwrap();
    assert_eq!(field(book, "Physical item"), Some(ITEM));
    assert_eq!(
        field(book, "Native body"),
        Some(entity.to_string().as_str())
    );
    assert_eq!(
        field(book, "Site"),
        Some(placement.site.to_string().as_str())
    );
    let [x, y, z] = placement.at;
    assert_eq!(
        field(book, "Position"),
        Some(format!("{x}, {y}, {z}").as_str())
    );
    let appearance = field(book, "Item appearance")
        .map(|json| serde_json::from_str::<serde_json::Value>(json).unwrap());
    assert_eq!(
        appearance,
        appearance_pin.map(|pin| serde_json::json!({
            "pack": pin, "template": "ars5:summa", "seed": entity,
        }))
    );

    let guest_cards = sheet_cards(&mut guest);
    assert!(guest_cards.iter().any(|(id, _)| id == "ars-covenant"));
    assert!(guest_cards.iter().all(|(id, card)| id != SUMMA_CARD
        && field(card, "Physical item").is_none()
        && field(card, "Item appearance").is_none()));

    let saved = host.world().save().unwrap();
    let records = host.drain_records();
    let reopened = FamilyHost::resume(
        checkpoint,
        &records,
        Execution::Grouped,
        FamilyLimits::default(),
    )
    .unwrap();
    assert_eq!(reopened.world().save().unwrap(), saved);
    let state = reopened
        .read(|_, sections| State::read(sections).unwrap().unwrap())
        .unwrap();
    assert_eq!(
        state.covenant.unwrap().library[&ItemId::new(COPY)].item,
        Some(ItemId::new(ITEM))
    );
    let mut gm = VttEndpoint::for_table(reopened.world(), dm, Seat::Dm).unwrap();
    let cards = sheet_cards(&mut gm);
    assert_eq!(
        &cards.iter().find(|(id, _)| id == SUMMA_CARD).unwrap().1,
        book
    );
}

#[test]
fn a_bound_summa_keeps_its_native_pose_and_selected_pack_appearance() {
    exercise(true);
}

#[test]
fn a_bound_summa_does_not_gain_appearance_from_an_unselected_pack() {
    exercise(false);
}
