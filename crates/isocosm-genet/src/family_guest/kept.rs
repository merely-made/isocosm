use super::*;
use chirograph::{
    ContentHash, IntentInvocation, ProjectionOffer, ProjectionSnapshot, ResourceRequest,
};
use isocosm_views::{VttActionView, VttCardValue, VttCardView};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(crate) const WAITING_PROJECTION: &str = "vtt:waiting";
pub(crate) const WAITING_WITHDRAW: &str = "waiting.withdraw";
pub(crate) const WAITING_CLEAR: &str = "waiting.clear";

const MAP: &str = isocosm_native::MAP;
const LIVE: [&str; 3] = ["vtt.seat-consent", "vtt.map-answer", "vtt.map-settle"];
const CARD_CACHE_BYTES: usize = 8 * 1_048_576;
const MOST_WAITING: usize = 64;
const MOST_ANSWERS: usize = 16;
const MOST_SENT: usize = 2_000_000;

pub(super) fn sendable(request: &VttActionRequest) -> Result<(), String> {
    if request.payload.len() > MOST_SENT {
        return Err("That is too large to send to a friend's table. Ask the host to bring it in.".into());
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Waiting {
    number: u64,
    projection: String,
    source: String,
    name: String,
    action: String,
    payload: Vec<u8>,
    #[serde(default)]
    sending: bool,
    #[serde(default)]
    turned_stale: bool,
}

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    offers: Vec<(String, String)>,
    snapshots: BTreeMap<String, ProjectionSnapshot>,
    cards: Vec<(ContentHash, String)>,
    waiting: VecDeque<Waiting>,
    answers: VecDeque<String>,
    next: u64,
}

#[derive(Default)]
struct Cards {
    held: std::collections::HashMap<ContentHash, Vec<u8>>,
    order: VecDeque<ContentHash>,
    bytes: usize,
}

impl Cards {
    fn keep(&mut self, address: ContentHash, bytes: Vec<u8>) {
        if self.held.contains_key(&address) {
            return;
        }
        self.bytes += bytes.len();
        self.held.insert(address, bytes);
        self.order.push_back(address);
    }

    fn trim(&mut self, needed: &BTreeSet<ContentHash>) {
        let mut spared = VecDeque::new();
        while self.bytes > CARD_CACHE_BYTES {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if needed.contains(&oldest) {
                spared.push_back(oldest);
            } else if let Some(bytes) = self.held.remove(&oldest) {
                self.bytes -= bytes.len();
            }
        }
        spared.append(&mut self.order);
        self.order = spared;
    }
}

pub(super) struct Table {
    path: PathBuf,
    offers: Vec<(String, String)>,
    snapshots: BTreeMap<String, ProjectionSnapshot>,
    cards: Cards,
    waiting: VecDeque<Waiting>,
    answers: VecDeque<String>,
    next: u64,
    looking_at: Option<String>,
}

impl Table {
    pub(super) fn open(path: PathBuf) -> Self {
        let saved: Saved = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let mut cards = Cards::default();
        for (address, card) in saved.cards {
            if ContentHash::of(card.as_bytes()) == address {
                cards.keep(address, card.into_bytes());
            }
        }
        let mut table = Self {
            path,
            offers: saved.offers,
            snapshots: saved.snapshots,
            cards,
            waiting: saved.waiting,
            answers: saved.answers,
            next: saved.next,
            looking_at: None,
        };
        table.settle_sending();
        table.drop_saved_consents();
        table
    }

    fn drop_saved_consents(&mut self) {
        let before = self.waiting.len();
        self.waiting.retain(|waiting| !LIVE.contains(&waiting.action.as_str()));
        if self.waiting.len() < before {
            self.answer("An answer of yours was not sent. Give it again while connected.".into());
        }
    }

    pub(super) fn save(&mut self) {
        let needed = self.needed();
        self.cards.trim(&needed);
        let saved = Saved {
            offers: self.offers.clone(),
            snapshots: self.snapshots.clone(),
            cards: needed
                .iter()
                .filter_map(|address| {
                    let bytes = self.cards.held.get(address)?.clone();
                    Some((*address, String::from_utf8(bytes).ok()?))
                })
                .collect(),
            waiting: self.waiting.clone(),
            answers: self.answers.clone(),
            next: self.next,
        };
        let written = serde_json::to_vec(&saved)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                cosmograph_host::file_save::replace(&self.path, &bytes)
                    .map_err(|error| error.to_string())
            });
        if let Err(error) = written {
            eprintln!("[isocosm-guest] the last seen table was not saved: {error}");
        }
    }

    fn needed(&self) -> BTreeSet<ContentHash> {
        self.snapshots
            .values()
            .flat_map(|snapshot| snapshot.presentation.offers.values().flatten())
            .filter(|offer| offer.codec == chirograph::PresentationCodec::PortableCardV1)
            .map(|offer| offer.resource)
            .collect()
    }

    pub(super) fn has_seen_anything(&self) -> bool {
        !self.snapshots.is_empty() || !self.waiting.is_empty()
    }

    pub(super) fn look(&mut self, projection: String) {
        self.looking_at = Some(projection);
    }

    pub(super) fn wanted_first(&self, projection: &str) -> bool {
        projection == MAP || self.looking_at.as_deref() == Some(projection)
    }

    pub(super) fn offered(&mut self, offers: &[ProjectionOffer]) {
        self.offers = offers
            .iter()
            .map(|offer| (offer.request.session.0.clone(), offer.label.clone()))
            .collect();
        let offered: BTreeSet<&String> = self.offers.iter().map(|(id, _)| id).collect();
        self.snapshots.retain(|id, _| offered.contains(id));
    }

    pub(super) fn snapshot(&self, projection: &str) -> Option<&ProjectionSnapshot> {
        self.snapshots.get(projection)
    }

    pub(super) fn snapshots(&self) -> &BTreeMap<String, ProjectionSnapshot> {
        &self.snapshots
    }

    pub(super) fn hold(&mut self, snapshot: ProjectionSnapshot) {
        self.snapshots.insert(snapshot.session.0.clone(), snapshot);
    }

    pub(super) fn missing_cards(&self, fresh: &[ProjectionSnapshot]) -> Vec<ResourceRequest> {
        let mut asked = BTreeSet::new();
        fresh
            .iter()
            .flat_map(|snapshot| {
                snapshot
                    .presentation
                    .offers
                    .values()
                    .flatten()
                    .filter(|offer| offer.codec == chirograph::PresentationCodec::PortableCardV1)
                    .map(|offer| ResourceRequest {
                        session: snapshot.session.clone(),
                        resource: offer.resource,
                    })
            })
            .filter(|request| {
                !self.cards.held.contains_key(&request.resource) && asked.insert(request.resource)
            })
            .collect()
    }

    pub(super) fn keep_card(&mut self, card: ResourceResponse) {
        self.cards.keep(card.resource, card.bytes);
    }

    fn view(&self, id: &str, label: &str) -> Option<Result<VttProjectionView, String>> {
        let snapshot = self.snapshots.get(id)?;
        let complete = snapshot
            .presentation
            .offers
            .values()
            .flatten()
            .filter(|offer| offer.codec == chirograph::PresentationCodec::PortableCardV1)
            .all(|offer| self.cards.held.contains_key(&offer.resource));
        complete.then(|| {
            projection_view(
                &mut |request| {
                    let bytes = self
                        .cards
                        .held
                        .get(&request.resource)
                        .ok_or("a card is missing")?
                        .clone();
                    Ok(ResourceResponse {
                        session: request.session,
                        resource: request.resource,
                        bytes,
                    })
                },
                label,
                id,
                snapshot,
            )
        })
    }

    pub(super) fn views(&self, connected: bool) -> Result<Vec<VttProjectionView>, String> {
        let mut views = Vec::new();
        for (id, label) in &self.offers {
            let label = if connected {
                label.clone()
            } else {
                format!("{label} (last seen)")
            };
            if let Some(view) = self.view(id, &label) {
                views.push(view?);
            }
        }
        if !connected || !self.waiting.is_empty() || !self.answers.is_empty() {
            views.push(self.waiting_view(connected));
        }
        Ok(views)
    }

    fn waiting_view(&self, connected: bool) -> VttProjectionView {
        let card =
            |id: String, title: &str, value: &str, action: Option<(&str, &str)>| VttCardView {
                id,
                title: title.to_owned(),
                values: vec![VttCardValue {
                    label: "Status".into(),
                    value: value.to_owned(),
                }],
                badges: Vec::new(),
                actions: action
                    .map(|(id, label)| VttActionView {
                        id: id.to_owned(),
                        label: label.to_owned(),
                        explanation: String::new(),
                        payload_schema: r#"{"type":"null"}"#.into(),
                    })
                    .into_iter()
                    .collect(),
            };
        let mut cards = Vec::new();
        if !connected {
            cards.push(card(
                "waiting-offline".into(),
                "Not connected",
                "This is the table as you last saw it. What you do now is sent when you reconnect.",
                None,
            ));
        }
        cards.extend(self.waiting.iter().map(|waiting| {
            let (status, action) = if waiting.sending {
                ("Being sent", None)
            } else {
                ("Waiting to be sent", Some((WAITING_WITHDRAW, "Withdraw")))
            };
            card(waiting.number.to_string(), &waiting.name, status, action)
        }));
        cards.extend(self.answers.iter().enumerate().map(|(index, answer)| {
            card(
                format!("waiting-answer-{index}"),
                "Sent while you were away",
                answer,
                (index == 0).then_some((WAITING_CLEAR, "Clear")),
            )
        }));
        VttProjectionView {
            id: WAITING_PROJECTION.into(),
            label: "Waiting to send".into(),
            epoch: 0,
            revision: 0,
            cards,
        }
    }

    pub(super) fn tidy(&mut self, request: &VttActionRequest) {
        match request.action.as_str() {
            WAITING_WITHDRAW => self
                .waiting
                .retain(|waiting| waiting.number.to_string() != request.card),
            WAITING_CLEAR => self.answers.clear(),
            _ => {},
        }
        self.save();
    }

    pub(super) fn act_offline(&mut self, request: VttActionRequest) -> String {
        if request.projection == WAITING_PROJECTION {
            self.tidy(&request);
            return "Updated what is waiting to be sent".into();
        }
        if LIVE.contains(&request.action.as_str()) {
            return "Giving your answer needs a live connection. Try again once you are back.".into();
        }
        if let Err(words) = sendable(&request) {
            return words;
        }
        if self.waiting.len() >= MOST_WAITING {
            return "Too much is already waiting to be sent. Withdraw something first.".into();
        }
        let Some(waiting) = self.describe(request) else {
            return "That choice is no longer shown, so it was not kept.".into();
        };
        let message = format!("Waiting to send: {}", waiting.name);
        self.waiting.push_back(waiting);
        self.save();
        message
    }

    pub(super) fn name_of(&self, request: &VttActionRequest) -> Option<String> {
        let snapshot = self.snapshots.get(&request.projection)?;
        if !crate::family_table::view::shows_card(snapshot, &request.card) {
            return None;
        }
        let label = self
            .offers
            .iter()
            .find(|(id, _)| *id == request.projection)
            .map_or("", |(_, label)| label);
        let view = self.view(&request.projection, label)?.ok()?;
        let card = view.cards.iter().find(|card| card.id == request.card)?;
        let action = card
            .actions
            .iter()
            .find(|action| action.id == request.action)?;
        Some(format!("{} ({})", action.label, card.title))
    }

    fn describe(&mut self, request: VttActionRequest) -> Option<Waiting> {
        let name = self.name_of(&request)?;
        self.next += 1;
        Some(Waiting {
            number: self.next,
            projection: request.projection,
            source: request.card,
            name,
            action: request.action,
            payload: request.payload,
            sending: false,
            turned_stale: false,
        })
    }

    pub(super) fn next_to_send(&mut self) -> Option<Waiting> {
        let next = self.waiting.iter_mut().find(|waiting| !waiting.sending)?;
        next.sending = true;
        let next = next.clone();
        self.save();
        Some(next)
    }

    pub(super) fn queue_again_after_stale(&mut self, sent: &Waiting) -> bool {
        let held = self
            .waiting
            .iter_mut()
            .find(|waiting| waiting.number == sent.number && !waiting.turned_stale);
        let Some(held) = held else {
            return false;
        };
        held.sending = false;
        held.turned_stale = true;
        self.save();
        true
    }

    pub(super) fn settle_sending(&mut self) {
        while let Some(sent) = self.waiting.iter().find(|waiting| waiting.sending).cloned() {
            self.may_have_arrived(&sent);
        }
    }

    fn retire(&mut self, sent: &Waiting) {
        self.waiting.retain(|waiting| waiting.number != sent.number);
    }

    pub(super) fn intent_for(&self, waiting: &Waiting) -> Result<IntentInvocation, String> {
        let gone = || "that choice is no longer there".to_owned();
        let snapshot = self.snapshots.get(&waiting.projection).ok_or_else(gone)?;
        if !crate::family_table::view::shows_card(snapshot, &waiting.source) {
            return Err(gone());
        }
        invocation(
            &self.snapshots,
            VttActionRequest {
                projection: waiting.projection.clone(),
                card: waiting.source.clone(),
                action: waiting.action.clone(),
                payload: waiting.payload.clone(),
                epoch: snapshot.scene.epoch.0,
                revision: snapshot.scene.revision.0,
            },
        )
        .map_err(|_| gone())
    }

    fn answer(&mut self, message: String) -> String {
        self.answers.push_back(message.clone());
        while self.answers.len() > MOST_ANSWERS {
            self.answers.pop_front();
        }
        self.save();
        message
    }

    pub(super) fn answered(&mut self, waiting: &Waiting, result: IntentResult) -> String {
        let message = match result {
            IntentResult::Accepted => format!("Accepted: {}", waiting.name),
            IntentResult::Rejected { reason } => {
                format!("The host turned down {}: {reason}", waiting.name)
            },
            IntentResult::Stale { .. } => format!(
                "The table kept changing, so {} was not done. Try it again.",
                waiting.name
            ),
        };
        self.retire(waiting);
        self.answer(message)
    }

    pub(super) fn could_not_send(&mut self, waiting: &Waiting, reason: &str) -> String {
        self.retire(waiting);
        self.answer(format!("{} was not sent: {reason}.", waiting.name))
    }

    pub(super) fn may_have_arrived(&mut self, waiting: &Waiting) -> String {
        self.retire(waiting);
        self.cut_off(&waiting.name)
    }

    pub(super) fn cut_off(&mut self, name: &str) -> String {
        self.answer(format!(
            "The connection dropped while sending {name}. Check the table before doing it again."
        ))
    }
}

#[cfg(test)]
mod tests;
