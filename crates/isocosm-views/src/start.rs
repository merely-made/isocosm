use crate::{UiChild, UiState};
mod devices;
pub use devices::{Shared, Version};

use cambium::{TextInput, caret_text_field, clickable, el, lens, text};

pub(crate) const CSS: &str = r#"
.start { height: 100%; background-color: #14161d; display: flex; justify-content: center; align-items: flex-start; gap: 28px; padding: 56px 40px; overflow-y: auto; box-sizing: border-box; }
.start-column { width: 420px; }
.start-title { font-size: 30px; font-weight: bold; color: #e8ebf2; margin-bottom: 6px; }
.start-sub { font-size: 14px; color: #aeb8cf; margin-bottom: 22px; }
.start-head { font-size: 16px; font-weight: bold; color: #e8ebf2; margin: 0 0 10px; }
.start-join { margin-top: 28px; }
.start-label { font-size: 12px; color: #8a90a0; margin: 14px 0 5px; }
.start-row { display: flex; flex-wrap: wrap; gap: 6px; }
.start-choice { font-size: 13px; color: #cfd3dd; background-color: #232734; border: 1px solid #343c52; border-radius: 3px; padding: 6px 11px; cursor: pointer; }
.start-choice-on { color: #fff; background-color: #31527a; border-color: #4d79ab; }
.start-go { font-size: 14px; color: #eaffea; background-color: #2c6e49; border: 1px solid #3c8a5f; border-radius: 3px; padding: 9px 18px; margin-top: 20px; cursor: pointer; }
.start-campaign { display: block; width: 100%; text-align: left; font-size: 15px; color: #e8ebf2; background-color: #1b1e27; border: 1px solid #2c3347; border-radius: 4px; padding: 12px 14px; margin-bottom: 8px; cursor: pointer; box-sizing: border-box; }
.start-small { font-size: 12px; color: #aeb8cf; background-color: transparent; border: 1px solid #2c3347; border-radius: 3px; padding: 3px 9px; cursor: pointer; }
.start-manage { display: flex; flex-wrap: wrap; gap: 6px; margin: -2px 0 12px; }
.start-saved { font-size: 11px; color: #8a90a0; margin-top: 3px; }
.start-devices { font-size: 12px; color: #aeb8cf; margin: -2px 0 8px; }
.start-name { display: flex; align-items: center; min-height: 32px; padding: 5px 9px; background-color: #232734; border: 1px solid #343c52; border-radius: 3px; }
.start-name [role="textbox"] { flex: 1; color: #e8ebf2; background-color: transparent; border: 0; font-size: 14px; }
.start-status { font-size: 13px; color: #d6b36a; margin-top: 14px; min-height: 18px; }
"#;

const RENAME: &str = "start:rename";

pub const SIZES: [(&str, [u32; 2]); 3] = [
    ("Small, 1 km across", [2, 2]),
    ("Medium, 2.5 km across", [4, 4]),
    ("Large, 5 km across", [8, 8]),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavedCampaign {
    pub name: String,
    pub file: String,
    pub saved: String,
    pub away: bool,
    /// Set when the campaign is kept on all the person's devices.
    pub shared: Option<Shared>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartRequest {
    Create {
        name: String,
        edition: String,
        land: usize,
        regions: [u32; 2],
        everywhere: bool,
        living: bool,
    },
    Open(String),
    Rename {
        file: String,
        name: String,
    },
    PutAway(String),
    BringBack(String),
    KeepEverywhere(String),
    GoOnWith {
        session: String,
        version: Version,
    },
    KeepApart {
        session: String,
        name: String,
        version: Version,
    },
    /// Whether this device takes part in keeping campaigns level.
    Devices(bool),
    Join,
}

#[derive(Default)]
pub struct StartScreen {
    pub campaigns: Vec<SavedCampaign>,
    pub editions: Vec<(String, String)>,
    pub lands: Vec<String>,
    pub worlds: Vec<String>,
    pub request: Option<StartRequest>,
    /// Shared campaigns this device has no file of yet.
    pub coming: Vec<(String, Shared)>,
    pub devices_on: bool,
    pub devices_trouble: Option<String>,
    everywhere: Option<bool>,
    living: bool,
    warned: Option<String>,
    renaming: Option<String>,
    showing_away: bool,
    name: TextInput,
    edition: usize,
    land: usize,
    size: usize,
}

impl StartScreen {
    pub fn offering(
        campaigns: Vec<SavedCampaign>,
        editions: Vec<(String, String)>,
        lands: Vec<String>,
    ) -> Self {
        Self {
            campaigns,
            editions,
            lands,
            ..Self::default()
        }
    }

    pub fn with_worlds(mut self, worlds: Vec<String>) -> Self {
        self.worlds = worlds;
        self
    }

    fn made(&self) -> Option<usize> {
        self.land
            .checked_sub(self.lands.len())
            .filter(|index| *index < self.worlds.len())
    }

    fn problem_with(&self, name: &str) -> Option<String> {
        if !name.chars().any(char::is_alphanumeric) {
            return Some("Give the campaign a name first.".into());
        }
        let taken = self
            .campaigns
            .iter()
            .any(|held| held.name.eq_ignore_ascii_case(name));
        taken.then(|| format!("You already have a campaign called {name}."))
    }
}

impl UiState {
    pub fn create_campaign(&mut self) {
        let Some(start) = &mut self.start else { return };
        let name = start.name.text().trim().to_owned();
        if let Some(problem) = start.problem_with(&name) {
            self.status = problem;
            return;
        }
        let Some((edition, _)) = start.editions.get(start.edition).cloned() else {
            self.status = "No rules editions were found beside the app.".into();
            return;
        };
        self.status = format!("Making {name}…");
        start.request = Some(StartRequest::Create {
            name,
            edition,
            land: start.land,
            regions: SIZES[start.size % SIZES.len()].1,
            everywhere: start.keeps_everywhere(),
            living: start.made().is_none() && start.living,
        });
    }
}

fn choices<'a>(
    labels: impl Iterator<Item = &'a str>,
    chosen: usize,
    choose: fn(&mut StartScreen, usize),
) -> UiChild {
    let buttons: Vec<UiChild> = labels
        .enumerate()
        .map(|(index, label)| {
            let on = index == chosen;
            let class = if on {
                "start-choice start-choice-on"
            } else {
                "start-choice"
            };
            Box::new(clickable(
                el("button", text(label.to_owned()))
                    .attr("type", "button")
                    .attr("class", class)
                    .attr("aria-pressed", if on { "true" } else { "false" })
                    .attr("aria-label", label.to_owned()),
                move |ui: &mut UiState, _| {
                    if let Some(start) = &mut ui.start {
                        choose(start, index);
                    }
                },
            )) as UiChild
        })
        .collect();
    Box::new(el("div", buttons).attr("class", "start-row"))
}

impl UiState {
    fn begin_rename(&mut self, campaign: &SavedCampaign) {
        self.fields.set(RENAME, &campaign.name);
        self.status.clear();
        if let Some(start) = &mut self.start {
            start.renaming = Some(campaign.file.clone());
        }
    }

    fn stop_rename(&mut self) {
        self.fields.clear("start:");
        if let Some(start) = &mut self.start {
            start.renaming = None;
        }
    }

    pub(crate) fn rename_campaign(&mut self) {
        let name = self.fields.text(RENAME).trim().to_owned();
        let Some(start) = &mut self.start else { return };
        let Some(file) = start.renaming.clone() else {
            return;
        };
        let kept = start
            .campaigns
            .iter()
            .any(|held| held.file == file && held.name == name);
        if !kept {
            if let Some(problem) = start.problem_with(&name) {
                self.status = problem;
                return;
            }
            start.request = Some(StartRequest::Rename { file, name });
        }
        self.stop_rename();
    }

    fn ask_start(&mut self, request: StartRequest) {
        if let Some(start) = &mut self.start {
            start.request = Some(request);
        }
    }
}

fn small(label: &'static str, about: String, act: impl Fn(&mut UiState) + 'static) -> UiChild {
    Box::new(clickable(
        el("button", text(label))
            .attr("type", "button")
            .attr("class", "start-small")
            .attr("aria-label", about),
        move |ui: &mut UiState, _| act(ui),
    ))
}

fn manage(start: &StartScreen, campaign: &SavedCampaign) -> Vec<UiChild> {
    let (name, file) = (&campaign.name, campaign.file.clone());
    if campaign.away {
        let back = small("Bring back", format!("Bring back {name}"), move |ui| {
            ui.ask_start(StartRequest::BringBack(file.clone()));
        });
        return vec![row(vec![back])];
    }
    if start.renaming.as_ref() == Some(&campaign.file) {
        let buttons = vec![
            small(
                "Save name",
                format!("Save the new name of {name}"),
                UiState::rename_campaign,
            ),
            small(
                "Cancel",
                format!("Keep the name {name}"),
                UiState::stop_rename,
            ),
        ];
        return vec![crate::fields::field(RENAME, "New name"), row(buttons)];
    }
    let held = campaign.clone();
    let keep = campaign.shared.is_none().then(|| devices::keep(campaign));
    let mut buttons = vec![
        small("Rename", format!("Rename {name}"), move |ui| {
            ui.begin_rename(&held)
        }),
        small("Put away", format!("Put away {name}"), move |ui| {
            ui.ask_start(StartRequest::PutAway(file.clone()));
        }),
    ];
    buttons.extend(keep);
    vec![row(buttons)]
}

fn row(children: Vec<UiChild>) -> UiChild {
    Box::new(el("div", children).attr("class", "start-manage"))
}

fn line(class: &'static str, words: impl Into<String>) -> UiChild {
    Box::new(el("div", text(words.into())).attr("class", class))
}

fn go(label: &'static str, act: fn(&mut UiState)) -> UiChild {
    Box::new(clickable(
        el("button", text(label))
            .attr("type", "button")
            .attr("class", "start-go")
            .attr("aria-label", label),
        move |ui: &mut UiState, _| act(ui),
    ))
}

fn choice(label: &'static str, request: StartRequest) -> UiChild {
    Box::new(clickable(
        el("button", text(label))
            .attr("type", "button")
            .attr("class", "start-choice")
            .attr("aria-label", label),
        move |ui: &mut UiState, _| {
            if let Some(start) = &mut ui.start {
                start.request = Some(request.clone());
            }
        },
    ))
}

fn saved(campaign: &SavedCampaign) -> UiChild {
    let file = campaign.file.clone();
    let name = campaign.name.clone();
    let warning = campaign
        .shared
        .as_ref()
        .and_then(|shared| shared.warning.clone());
    Box::new(clickable(
        el(
            "button",
            (
                el("div", text(campaign.name.clone())),
                el("div", text(campaign.saved.clone())).attr("class", "start-saved"),
            ),
        )
        .attr("type", "button")
        .attr("class", "start-campaign")
        .attr("aria-label", format!("Open {name}")),
        move |ui: &mut UiState, _| {
            ui.open_campaign(&name, &file, warning.as_deref());
        },
    ))
}

pub(crate) fn root(ui: &UiState) -> Option<UiChild> {
    let start = ui.start.as_ref()?;
    let mut held = vec![
        line("start-title", "Isocosm"),
        line(
            "start-sub",
            "Build a world with friends, then play in it together.",
        ),
        line("start-head", "Your campaigns"),
        row(vec![small(
            "Meres",
            "Choose a campaign shelf or browse its graph".into(),
            |ui| {
                ui.request_mere = true;
            },
        )]),
    ];
    let (away, near): (Vec<_>, Vec<_>) = start.campaigns.iter().partition(|held| held.away);
    if near.is_empty() {
        held.push(line(
            "start-sub",
            "None yet. Make your first one on the right.",
        ));
    }
    for campaign in near {
        held.push(saved(campaign));
        held.extend(devices::about(campaign));
        held.extend(manage(start, campaign));
    }
    held.extend(devices::rest(start));
    if !away.is_empty() {
        let label = if start.showing_away {
            "Hide campaigns put away"
        } else {
            "Show campaigns put away"
        };
        held.push(row(vec![small(label, label.into(), |ui| {
            if let Some(start) = &mut ui.start {
                start.showing_away = !start.showing_away;
            }
        })]));
        for campaign in away.into_iter().filter(|_| start.showing_away) {
            held.push(line("start-label", campaign.name.clone()));
            held.extend(manage(start, campaign));
        }
    }
    held.push(line("start-head start-join", "Join a friend's table"));
    held.push(line(
        "start-sub",
        "A friend is hosting. You will need the invitation they sent you.",
    ));
    held.push(choice("Join a friend's table", StartRequest::Join));
    let name = el(
        "div",
        lens(
            |field: &mut TextInput| caret_text_field(field, &[]),
            |ui: &mut UiState| ui.start_name_mut(),
        ),
    )
    .attr("class", "start-name");
    let editions = start.editions.iter().map(|(_, label)| label.as_str());
    let lands = start.lands.iter().map(String::as_str);
    let worlds = start.worlds.iter().map(String::as_str);
    let made = start.made();
    let mut make = vec![
        line("start-head", "Start a new campaign"),
        line("start-label", "Name"),
        Box::new(name),
        line("start-label", "Rules"),
        choices(editions, start.edition, |start, index| {
            start.edition = index
        }),
        line("start-label", "Empty land to build on"),
        choices(lands, start.land, |start, index| start.land = index),
    ];
    if !start.worlds.is_empty() {
        make.push(line(
            "start-label",
            "Or a place with people already living there",
        ));
        make.push(choices(
            worlds,
            made.unwrap_or(usize::MAX),
            |start, index| {
                start.land = start.lands.len() + index;
            },
        ));
    }
    if made.is_none() {
        make.push(line("start-label", "Size"));
        make.push(choices(
            SIZES.iter().map(|(label, _)| *label),
            start.size,
            |start, index| {
                start.size = index;
            },
        ));
        make.push(line("start-label", "Living world"));
        make.push(choices(
            ["Off", "On"].into_iter(),
            usize::from(start.living),
            |start, index| {
                start.living = index == 1;
            },
        ));
        make.push(line(
            "start-saved",
            "Plants and creatures live, move and die as time passes at the table.",
        ));
    }
    make.push(line("start-label", "Where to keep it"));
    let places = ["This device only", "All my devices"].into_iter();
    make.push(choices(
        places,
        usize::from(start.keeps_everywhere()),
        |start, index| {
            start.everywhere = Some(index == 1);
        },
    ));
    make.push(go("Make campaign", UiState::create_campaign));
    make.push(line("start-status", ui.status.clone()));
    let columns = (
        el("div", held).attr("class", "start-column"),
        el("div", make).attr("class", "start-column"),
    );
    Some(Box::new(el("div", columns).attr("class", "app start")))
}

impl UiState {
    pub fn name_campaign(&mut self, name: String) {
        self.table_map.campaign = name;
    }

    pub fn campaign_name(&self) -> &str {
        &self.table_map.campaign
    }

    pub fn start_name(&self) -> &TextInput {
        self.start
            .as_ref()
            .map_or(&self.vtt_action_payload, |start| &start.name)
    }

    pub fn start_name_mut(&mut self) -> &mut TextInput {
        match &mut self.start {
            Some(start) => &mut start.name,
            None => &mut self.vtt_action_payload,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn starting(names: &[&str]) -> UiState {
        let mut ui = UiState::default();
        let campaigns = names.iter().map(|name| SavedCampaign {
            name: (*name).into(),
            file: format!("{name}.cosm"),
            ..Default::default()
        });
        ui.start = Some(StartScreen::offering(
            campaigns.collect(),
            Vec::new(),
            Vec::new(),
        ));
        ui
    }

    #[test]
    fn a_campaign_is_renamed_only_to_a_name_that_is_free() {
        let mut ui = starting(&["Vale", "Marsh"]);
        let vale = ui.start.as_ref().unwrap().campaigns[0].clone();
        ui.begin_rename(&vale);
        assert_eq!(ui.fields.text(RENAME), "Vale");
        for (tried, said) in [
            ("marsh", "You already have a campaign called marsh."),
            (" ?! ", "Give the campaign a name first."),
        ] {
            ui.fields.set(RENAME, tried);
            ui.rename_campaign();
            assert_eq!(ui.status, said);
            assert!(ui.start.as_ref().unwrap().request.is_none());
        }
        ui.fields.set(RENAME, " Harrow Vale ");
        ui.field_entered(RENAME);
        let start = ui.start.as_ref().unwrap();
        let wanted = StartRequest::Rename {
            file: "Vale.cosm".into(),
            name: "Harrow Vale".into(),
        };
        assert_eq!(start.request, Some(wanted));
        assert!(start.renaming.is_none());
        assert_eq!(ui.fields.text(RENAME), "");
    }
}
