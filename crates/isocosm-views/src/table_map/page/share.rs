use super::*;

mod join;
#[cfg(test)]
mod tests;

pub(crate) use join::screen;

pub(crate) const WAITING: &str = "vtt:waiting";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShareWay {
    #[default]
    Internet,
    ThisNetwork,
    Reticulum,
}

impl ShareWay {
    pub const ALL: [Self; 3] = [Self::Internet, Self::ThisNetwork, Self::Reticulum];

    pub fn label(self) -> &'static str {
        match self {
            Self::Internet => "Over the internet",
            Self::ThisNetwork => "On this network",
            Self::Reticulum => "Over Reticulum",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShareRequest {
    Open { way: ShareWay, listen: String, connect: String },
    Close,
    Invite { code: String },
    PasteInvite,
    FriendCode { name: String },
    Join { code: String },
    PasteJoin,
    Rejoin,
    Name { player: u64, name: String },
    CoGm { player: u64, on: bool },
    Renew { player: u64 },
    Remove { player: u64 },
    Copy,
    Save,
    Act { card: String, action: String },
    Leave,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FriendRow {
    pub player: u64,
    pub name: String,
    pub here: bool,
    pub gm: bool,
    pub builds: bool,
    pub days_left: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outgoing {
    pub title: String,
    pub code: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShareView {
    pub gm: bool,
    pub identity: String,
    pub open: Option<ShareWay>,
    pub connecting: bool,
    pub friends: Vec<FriendRow>,
    pub outgoing: Option<Outgoing>,
    pub message: String,
    pub connected: Option<bool>,
    pub rejoin: Option<String>,
}

#[derive(Default)]
pub struct ShareUi {
    pub view: ShareView,
    pub joining: bool,
    pub way: ShareWay,
    pub removing: Option<u64>,
    request: Option<ShareRequest>,
}

impl ShareUi {
    pub fn ask(&mut self, request: ShareRequest) {
        self.removing = None;
        self.request = Some(request);
    }

    pub fn has_request(&self) -> bool {
        self.request.is_some()
    }

    pub fn take_request(&mut self) -> Option<ShareRequest> {
        self.request.take()
    }
}

impl UiState {
    pub(crate) fn share_entered(&mut self, key: &str) {
        let words = self.fields.text(key).trim().to_owned();
        if words.is_empty() {
            return;
        }
        if key == "share:code" {
            self.fields.take(key);
            let code = words;
            self.share.ask(if self.share.joining || self.invited_table {
                ShareRequest::Join { code }
            } else {
                ShareRequest::Invite { code }
            });
        } else if key == "share:name" {
            self.share.ask(ShareRequest::FriendCode { name: words });
        } else if let Some(player) = key.strip_prefix("share:friend:").and_then(|id| id.parse().ok()) {
            self.fields.take(key);
            self.share.ask(ShareRequest::Name { player, name: words });
        }
    }

    pub(crate) fn open_to_friends(&mut self) {
        let way = self.share.way;
        let listen = self.fields.text("share:listen").trim().to_owned();
        let connect = self.fields.text("share:connect").trim().to_owned();
        if way == ShareWay::Reticulum && listen.is_empty() && connect.is_empty() {
            self.share.view.message =
                "Reticulum needs an address to listen on or one to connect to.".into();
            return;
        }
        self.share.view.message.clear();
        self.share.ask(ShareRequest::Open { way, listen, connect });
    }

    pub(crate) fn remove_friend(&mut self, player: u64) {
        if self.share.removing == Some(player) {
            self.share.ask(ShareRequest::Remove { player });
        } else {
            self.share.removing = Some(player);
        }
    }
}

fn asks(label: impl Into<String>, request: ShareRequest) -> UiChild {
    button(label, false, move |ui| ui.share.ask(request.clone()))
}

fn days(left: u64) -> String {
    match left {
        0 => "Invitation has run out".into(),
        1 => "Invitation runs out within a day".into(),
        _ => format!("Invitation good for {left} more days"),
    }
}

fn outgoing(ui: &UiState) -> Vec<UiChild> {
    let Some(outgoing) = &ui.share.view.outgoing else {
        return Vec::new();
    };
    vec![
        line("map-help", outgoing.title.clone()),
        row(vec![asks("Copy", ShareRequest::Copy), asks("Save as a file", ShareRequest::Save)]),
    ]
}

fn gm_button(view: &ShareView, friend: &FriendRow) -> Option<UiChild> {
    let (player, gm) = (friend.player, !friend.gm);
    view.gm.then(|| {
        button("GM together with me", friend.gm, move |ui| {
            ui.share.ask(ShareRequest::CoGm { player, on: gm });
        })
    })
}

fn friend(ui: &UiState, friend: &FriendRow, gm: bool) -> Vec<UiChild> {
    let player = friend.player;
    let presence = if friend.here { "Here now" } else { "Away" };
    let mut out = vec![
        line("map-head", friend.name.clone()),
        line("map-person-sub", format!("{presence}. {}", days(friend.days_left))),
    ];
    let mut actions: Vec<UiChild> = gm_button(&ui.share.view, friend).into_iter().collect();
    if gm && !friend.gm {
        let may = !friend.builds;
        actions.push(button("May build", friend.builds, move |ui| {
            ui.request_map("vtt.map-builder", json!({ "player": player, "may": may }));
        }));
    }
    if ui.share.view.open.is_some() {
        actions.push(asks("New invitation", ShareRequest::Renew { player }));
    }
    let removing = ui.share.removing == Some(player);
    let label = if removing { "Yes, remove them" } else { "Remove from the table" };
    actions.push(button(label, removing, move |ui| ui.remove_friend(player)));
    out.push(row(actions));
    out.push(crate::fields::field(format!("share:friend:{player}"), "Change their name"));
    out
}

fn host(ui: &UiState, gm: bool) -> Vec<UiChild> {
    let view = &ui.share.view;
    let mut out = vec![line("map-head", "Play together")];
    match view.open {
        None if view.connecting => {
            out.push(line("map-help", "Connecting…"));
            out.push(row(vec![asks("Cancel", ShareRequest::Close)]));
        },
        None => {
            out.push(row(ShareWay::ALL
                .into_iter()
                .map(|way| button(way.label(), ui.share.way == way, move |ui| ui.share.way = way))
                .collect()));
            if ui.share.way == ShareWay::Reticulum {
                out.push(crate::fields::field("share:listen", "Listen on (address:port)"));
                out.push(crate::fields::field("share:connect", "Connect to (address:port)"));
            }
            out.push(row(vec![go("Open this table to friends", |ui| ui.open_to_friends())]));
        },
        Some(way) => {
            out.push(line("map-help", format!("Open to friends {}.", way.label().to_lowercase())));
            out.push(line("map-help", "Ask a friend for their code, then paste it here."));
            out.push(row(vec![go("Paste a friend's code", |ui| {
                ui.share.ask(ShareRequest::PasteInvite);
            })]));
            out.push(crate::fields::field("share:code", "Or type a file's location and press Enter"));
            out.extend(outgoing(ui));
            out.push(row(vec![asks("Stop hosting", ShareRequest::Close)]));
        },
    }
    out.push(line("map-help", view.message.clone()));
    if !view.friends.is_empty() {
        out.push(line("map-head", "Friends at this table"));
        for each in &view.friends {
            out.extend(friend(ui, each, gm));
        }
    }
    out.push(line("map-person-sub", view.identity.clone()));
    out
}

fn waiting_acts(ui: &UiState) -> Vec<UiChild> {
    let Some(view) = ui.vtt_projections.iter().find(|view| view.id == WAITING) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for card in &view.cards {
        let said = card.values.iter().map(|value| value.value.as_str()).collect::<Vec<_>>();
        out.push(line("map-help", card.title.clone()));
        out.push(line("map-person-sub", said.join(". ")));
        let actions = card
            .actions
            .iter()
            .map(|action| {
                let request = ShareRequest::Act { card: card.id.clone(), action: action.id.clone() };
                asks(action.label.clone(), request)
            })
            .collect();
        out.push(row(actions));
    }
    out
}

pub(super) fn guest(ui: &UiState) -> Vec<UiChild> {
    let view = &ui.share.view;
    let state = match view.connected {
        Some(true) => "Connected to the host.",
        Some(false) => "Not connected. Trying again.",
        None => "Waiting for the host.",
    };
    let mut out = vec![line("map-head", "Friend's table"), line("map-help", state)];
    out.push(line("map-help", view.message.clone()));
    out.extend(waiting_acts(ui));
    out.push(row(vec![
        asks("Paste a new invitation", ShareRequest::PasteJoin),
        asks("Leave the table", ShareRequest::Leave),
    ]));
    out.push(line("map-person-sub", view.identity.clone()));
    out
}

pub(super) fn panel(ui: &UiState, shown: Option<&Shown>) -> Vec<UiChild> {
    if ui.invited_table {
        guest(ui)
    } else {
        host(ui, shown.is_some_and(|shown| shown.map.gm))
    }
}
