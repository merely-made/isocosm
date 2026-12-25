use super::{SavedCampaign, StartRequest, StartScreen, line, row, small};
use crate::{UiChild, UiState};

/// A campaign kept on all the person's devices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shared {
    pub session: String,
    pub note: String,
    /// Said once before the campaign opens, when opening now would leave two
    /// versions of it.
    pub warning: Option<String>,
    /// What to choose between when devices played on without each other.
    pub versions: Vec<Version>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub digest: String,
    pub device: String,
    pub words: String,
}

impl StartScreen {
    pub(super) fn keeps_everywhere(&self) -> bool {
        self.everywhere.unwrap_or(self.devices_on)
    }

    /// What the start screen says of a person's devices, for a reader.
    pub(crate) fn devices_said(&self) -> String {
        let shared = self.campaigns.iter().filter_map(|held| Some((&held.name, held.shared.as_ref()?)));
        let coming = self.coming.iter().map(|(name, shared)| (name, shared));
        let said = shared.chain(coming).map(|(name, shared)| format!("{name}: {}", shared.note));
        let said = said.collect::<Vec<_>>().join("; ");
        if said.is_empty() { "none".into() } else { said }
    }
}

impl UiState {
    pub(super) fn open_campaign(&mut self, name: &str, file: &str, warning: Option<&str>) {
        let Some(start) = &mut self.start else { return };
        let warned = start.warned.take().is_some_and(|warned| warned == file);
        if let Some(warning) = warning.filter(|_| !warned) {
            start.warned = Some(file.to_owned());
            self.status = warning.to_owned();
            return;
        }
        start.request = Some(StartRequest::Open(file.to_owned()));
        self.status = format!("Opening {name}…");
    }
}

pub(super) fn keep(campaign: &SavedCampaign) -> UiChild {
    let file = campaign.file.clone();
    let about = format!("Keep {} on all my devices", campaign.name);
    small("Keep on all my devices", about, move |ui| {
        ui.ask_start(StartRequest::KeepEverywhere(file.clone()));
    })
}

pub(super) fn about(campaign: &SavedCampaign) -> Vec<UiChild> {
    campaign.shared.as_ref().map_or_else(Vec::new, |shared| said(&campaign.name, shared))
}

fn said(name: &str, shared: &Shared) -> Vec<UiChild> {
    let mut said = vec![line("start-devices", shared.note.clone())];
    for version in &shared.versions {
        let (session, name) = (shared.session.clone(), name.to_owned());
        let of = format!("{name}, {}", version.words);
        let (go_on, apart) = (version.clone(), version.clone());
        let again = session.clone();
        said.push(line("start-label", version.words.clone()));
        said.push(row(vec![
            small("Go on with this one", format!("Go on with {of}"), move |ui| {
                let (session, version) = (session.clone(), go_on.clone());
                ui.ask_start(StartRequest::GoOnWith { session, version });
            }),
            small("Keep as its own campaign", format!("Keep as its own campaign {of}"), move |ui| {
                let (session, name, version) = (again.clone(), name.clone(), apart.clone());
                ui.ask_start(StartRequest::KeepApart { session, name, version });
            }),
        ]));
    }
    said
}

/// Campaigns still on their way, and this device's part in all of it.
pub(super) fn rest(start: &StartScreen) -> Vec<UiChild> {
    let mut rest = Vec::new();
    for (name, shared) in &start.coming {
        rest.push(line("start-label", name.clone()));
        rest.extend(said(name, shared));
    }
    if let Some(trouble) = &start.devices_trouble {
        rest.push(line("start-devices", trouble.clone()));
    }
    let (label, on) = match start.devices_on {
        true => ("Stop keeping campaigns level on this device", false),
        false => ("Get campaigns from my other devices", true),
    };
    rest.push(row(vec![small(label, label.into(), move |ui| {
        ui.ask_start(StartRequest::Devices(on));
    })]));
    rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_beside_newer_play_is_said_once_and_then_done() {
        let mut ui = UiState { start: Some(StartScreen::default()), ..UiState::default() };
        let asked = |ui: &UiState| ui.start.as_ref().unwrap().request.clone();
        ui.open_campaign("Vale", "vale.cosm", Some("It is open on Desk."));
        assert_eq!((asked(&ui), ui.status.as_str()), (None, "It is open on Desk."));
        ui.open_campaign("Marsh", "marsh.cosm", Some("It is open on Desk."));
        assert_eq!(asked(&ui), None, "each campaign says so for itself");
        ui.open_campaign("Marsh", "marsh.cosm", Some("It is open on Desk."));
        assert_eq!(asked(&ui), Some(StartRequest::Open("marsh.cosm".into())));
    }

    #[test]
    fn a_new_campaign_is_kept_where_the_others_are_until_the_person_says() {
        let mut start = StartScreen::default();
        assert!(!start.keeps_everywhere());
        start.devices_on = true;
        assert!(start.keeps_everywhere());
        start.everywhere = Some(false);
        assert!(!start.keeps_everywhere());
    }
}
