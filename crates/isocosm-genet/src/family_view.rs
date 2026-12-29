use super::*;

pub(crate) fn invocation(
    snapshots: &BTreeMap<String, ProjectionSnapshot>,
    request: VttActionRequest,
) -> Result<IntentInvocation, String> {
    let snapshot = snapshots
        .get(&request.projection)
        .ok_or("the action names a page that is not shown now")?;
    let target = snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .find_map(|(instance, item)| {
            let named = card_named(snapshot, item.source.0 as usize, &request.card);
            named.then_some(instance)
        })
        .ok_or("the action's card is no longer on the page shown")?;
    let advertised = snapshot
        .presentation
        .offers_for(target)
        .into_iter()
        .flatten()
        .flat_map(|offer| offer.semantics.actions.iter())
        .any(|action| action.intent.0 == request.action);
    if !advertised {
        return Err("VTT action is no longer advertised by its displayed card".into());
    }
    Ok(IntentInvocation {
        session: snapshot.session.clone(),
        target,
        observed_epoch: SceneEpoch(request.epoch),
        observed_revision: Revision(request.revision),
        payload: if super::modes::module(&request.projection) {
            if !request.payload.is_empty(){return Err("Choose an offered action.".into())}
            Vec::new()
        } else { isocosm_native::vtt_payload(&request.action, &request.payload)? },
        intent: request.action,
    })
}

pub(crate) fn projection_view(
    fetch: &mut dyn FnMut(ResourceRequest) -> Result<chirograph::ResourceResponse, String>,
    label: &str,
    id: &str,
    snapshot: &ProjectionSnapshot,
) -> Result<VttProjectionView, String> {
    let mut cards = Vec::new();
    for (instance, item) in snapshot.scene.active_items_in_order() {
        let source = snapshot.scene.tables.sources[item.source.0 as usize]
            .as_ref()
            .ok_or("a card on the page has no source")?;
        let offers = snapshot
            .presentation
            .offers_for(instance)
            .ok_or("VTT card has no presentation offer")?;
        let portable = offers
            .iter()
            .find(|offer| offer.codec == chirograph::PresentationCodec::PortableCardV1);
        let card = match portable {
            Some(offer) => {
                let request = ResourceRequest {
                    session: snapshot.session.clone(),
                    resource: offer.resource.clone(),
                };
                let response = fetch(request.clone())?;
                if !response.matches_request(&request)
                    || response.bytes.len() as u64 != offer.byte_size
                {
                    return Err(
                        "VTT portable card differs from the advertised session, address or size"
                            .into(),
                    );
                }
                serde_json::from_slice::<PortableCardV1>(&response.bytes)
                    .map_err(|error| format!("VTT portable card is invalid: {error}"))?
            },
            None => PortableCardV1 {
                title: source.id.clone(),
                values: Vec::new(),
                badges: Vec::new(),
                media: Vec::new(),
            },
        };
        let actions = offers
            .iter()
            .flat_map(|offer| offer.semantics.actions.iter())
            .map(|action| VttActionView {
                id: action.intent.0.clone(),
                label: action.label.clone(),
                explanation: action.explanation.clone(),
                payload_schema: action.payload_schema.clone(),
            })
            .collect();
        cards.push(VttCardView {
            id: source.id.clone(),
            title: card.title,
            values: card
                .values
                .into_iter()
                .map(|value| VttCardValue {
                    label: value.label,
                    value: value.value,
                })
                .collect(),
            badges: card.badges,
            actions,
        });
    }
    Ok(VttProjectionView {
        id: id.to_owned(),
        label: label.to_owned(),
        epoch: snapshot.scene.epoch.0,
        revision: snapshot.scene.revision.0,
        cards,
    })
}

pub(crate) fn fingerprint(snapshot: &ProjectionSnapshot) -> Result<u64, String> {
    let items: Vec<_> = snapshot
        .scene
        .active_items_in_order()
        .into_iter()
        .map(|(instance, item)| {
            let source = snapshot.scene.tables.sources.get(item.source.0 as usize);
            (instance, source, item)
        })
        .collect();
    let mut bindings = snapshot.presentation.bindings.clone();
    bindings.sort_by_key(|binding| binding.instance.0);
    let bytes = serde_json::to_vec(&(items, bindings, &snapshot.presentation.offers))
        .map_err(|error| error.to_string())?;
    let address = chirograph::ContentHash::of(&bytes);
    Ok(u64::from_le_bytes(std::array::from_fn(|index| {
        address.0[index]
    })))
}

pub(crate) fn card_named(snapshot: &ProjectionSnapshot, source: usize, card: &str) -> bool {
    let source = snapshot.scene.tables.sources.get(source).and_then(Option::as_ref);
    source.is_some_and(|source| source.id == card)
}

pub(crate) fn shows_card(snapshot: &ProjectionSnapshot, card: &str) -> bool {
    let items = snapshot.scene.active_items_in_order();
    items.into_iter().any(|(_, item)| card_named(snapshot, item.source.0 as usize, card))
}
