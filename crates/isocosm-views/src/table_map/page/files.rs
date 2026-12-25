use super::*;
use isocosm_core::table_files::{
    Area, BRING, Bring, Existing, FILE_VALUE, FileNotice, SAVE, Save, pack, unpack,
};
use isocosm_core::table_map::Cell;

mod model;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderFile {
    pub name: String,
    pub placed: bool,
    pub campaign: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileAsk {
    pub name: String,
    pub existing: Option<Existing>,
    pub site: Option<u64>,
    pub at: Option<Cell>,
    pub onto: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileRequest {
    List,
    Read(FileAsk),
    Write { name: String, bytes: Vec<u8> },
    CopyCampaign,
    CopyIn(String),
}

#[derive(Default)]
pub struct FilesUi {
    pub folder: String,
    pub listed: Vec<FolderFile>,
    pub campaign: bool,
    pub request: Option<FileRequest>,
    pub message: String,
    listing: bool,
    asked: Option<FileAsk>,
    corners: Vec<(u64, Cell)>,
    written: u64,
}

impl FilesUi {
    pub fn take_request(&mut self) -> Option<FileRequest> {
        self.request.take()
    }

    pub fn list(&mut self, folder: String, listed: Vec<FolderFile>) {
        self.folder = folder;
        self.listed = listed;
        self.listing = true;
    }

    fn area(&self, ceiling: i64) -> Option<Area> {
        let [(site, a), (other, b)] = self.corners[..] else {
            return None;
        };
        (site == other).then(|| Area {
            site,
            min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
            max: [a[0].max(b[0]) + 1, ceiling, a[2].max(b[2]) + 1],
        })
    }
}

impl UiState {
    fn file_notice(&self) -> Option<FileNotice> {
        let view = self
            .vtt_projections
            .iter()
            .find(|view| view.id == super::super::MAP)?;
        let mut values = view.cards.iter().flat_map(|card| &card.values);
        let held = values.find(|value| value.label == FILE_VALUE)?;
        serde_json::from_str(&held.value).ok()
    }

    pub fn saved_file_waiting(&self) -> bool {
        matches!(self.file_notice(),
            Some(FileNotice::Ready { serial, .. }) if serial != self.files.written)
    }

    pub fn take_saved_file(&mut self) -> Option<(String, Vec<u8>)> {
        let Some(FileNotice::Ready { serial, name, data }) = self.file_notice() else {
            return None;
        };
        if serial == self.files.written {
            return None;
        }
        self.files.written = serial;
        Some((name, unpack(&data)?))
    }

    pub fn bring_file(&mut self, ask: FileAsk, bytes: &[u8]) {
        let bring = Bring {
            name: ask.name.clone(),
            data: pack(bytes),
            existing: ask.existing,
            site: ask.site,
            at: ask.at,
            onto: ask.onto,
        };
        self.files.asked = Some(ask);
        match serde_json::to_value(bring) {
            Ok(payload) => self.request_map(BRING, payload),
            Err(error) => self.status = error.to_string(),
        }
    }

    fn save_file(&mut self, what: &Save) {
        self.files.message.clear();
        match serde_json::to_value(what) {
            Ok(payload) => self.request_map(SAVE, payload),
            Err(error) => self.status = error.to_string(),
        }
    }

    fn choose_file(&mut self, file: &FolderFile) {
        self.files.message.clear();
        if file.campaign {
            self.files.request = Some(FileRequest::CopyIn(file.name.clone()));
            return;
        }
        let ask = FileAsk {
            name: file.name.clone(),
            onto: self.table_map.selected,
            ..FileAsk::default()
        };
        if file.placed {
            self.files.asked = Some(ask);
            self.table_map.dropping = Some(Dropping::File);
        } else {
            self.files.request = Some(FileRequest::Read(ask));
        }
    }

    pub(crate) fn place_file(&mut self, site: u64, at: Cell) {
        if let Some(mut ask) = self.files.asked.clone() {
            (ask.site, ask.at) = (Some(site), Some(at));
            self.files.request = Some(FileRequest::Read(ask));
        }
    }

    pub(crate) fn mark_corner(&mut self, site: u64, at: Cell) {
        if self.files.corners.len() > 1 || self.files.corners.iter().any(|held| held.0 != site) {
            self.files.corners.clear();
        }
        self.files.corners.push((site, at));
        if self.files.corners.len() < 2 {
            self.table_map.dropping = Some(Dropping::Corner);
        }
    }

    fn bring_again(&mut self, existing: Existing) {
        if let Some(mut ask) = self.files.asked.clone() {
            ask.existing = Some(existing);
            self.files.request = Some(FileRequest::Read(ask));
        }
    }
}

fn save(label: impl Into<String>, what: Save) -> UiChild {
    button(label, false, move |ui| ui.save_file(&what))
}

fn saving(ui: &UiState, shown: &Shown) -> Vec<UiChild> {
    let mut out = vec![line("map-head", "Save")];
    let gm = shown.map.gm;
    match ui.table_map.selected.and_then(|body| shown.person(body)) {
        Some(person) => {
            let (body, name) = (person.body, person.name.clone());
            let mine = gm || person.players.contains(&shown.map.me);
            let mut choices = vec![
                save(format!("Save {name}"), Save::Character { body }),
                save("Save their story file", Save::Creature { body }),
            ];
            if mine {
                choices.push(save("Save their things", Save::Items { body }));
            }
            let person = person.clone();
            choices.push(button("Save their 3D model", false, move |ui| {
                ui.save_model(&person);
            }));
            out.push(row(choices));
        },
        None => out.push(line("map-help", "Pick someone on the map to save them.")),
    }
    let site = shown.map.site;
    out.push(row(if shown.map.side > isocosm_core::table_files::AREA_SIDE {
        vec![save("Save this region's surface as .vox", Save::RegionVox { site })]
    } else {
        vec![
            save("Save this region as .vox", Save::RegionVox { site }),
            save("Save this region as a map", Save::RegionMap { site }),
        ]
    }));
    let mut boxed = vec![button("Mark a box", false, |ui| {
        ui.files.corners.clear();
        ui.table_map.dropping = Some(Dropping::Corner);
    })];
    if let Some(area) = ui
        .files
        .area(shown.map.ceiling)
        .filter(|area| area.site == site)
    {
        boxed.push(save("Save the box as .vox", Save::Vox { area }));
        boxed.push(save("Save the box as a map", Save::Map { area }));
    }
    out.push(row(boxed));
    let mut whole = vec![save("Save the journal", Save::Journal)];
    if ui.files.campaign {
        whole.push(button("Save a copy of the campaign", false, |ui| {
            ui.files.request = Some(FileRequest::CopyCampaign);
        }));
    }
    out.push(row(whole));
    out
}

fn offered(file: &FolderFile, gm: bool) -> bool {
    gm || !(file.placed || file.campaign)
}

pub(super) fn arrivals(ui: &UiState) -> Vec<UiChild> {
    let gm = ui
        .table_map
        .shown
        .as_ref()
        .is_some_and(|shown| shown.map.gm);
    let mut out = vec![line("map-head", "Bring in a file")];
    if !ui.files.listing {
        out.push(row(vec![go("Look for files", |ui| {
            ui.files.request = Some(FileRequest::List);
        })]));
        return out;
    }
    out.push(line(
        "map-help",
        format!("Put files in {}.", ui.files.folder),
    ));
    let files = ui.files.listed.iter().filter(|file| offered(file, gm));
    out.extend(files.map(|file| {
        let file = file.clone();
        row(vec![button(file.name.clone(), false, move |ui| {
            ui.choose_file(&file)
        })])
    }));
    out.push(row(vec![button("Look again", false, |ui| {
        ui.files.request = Some(FileRequest::List);
    })]));
    match ui.file_notice() {
        Some(FileNotice::Done { words, .. }) => out.push(line("map-help", words)),
        Some(FileNotice::Already { who, .. }) => {
            out.push(line("map-help", format!("{who} is already here.")));
            out.push(row(vec![
                go("Bring theirs up to date", |ui| {
                    ui.bring_again(Existing::Update)
                }),
                go("Add a separate copy", |ui| ui.bring_again(Existing::Copy)),
            ]));
        },
        _ => {},
    }
    out
}

pub(super) fn panel(ui: &UiState, shown: Option<&Shown>) -> Vec<UiChild> {
    let mut out = shown.map(|shown| saving(ui, shown)).unwrap_or_default();
    out.extend(arrivals(ui));
    if !ui.files.message.is_empty() {
        out.push(line("map-help", ui.files.message.clone()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_clicks_make_a_box_that_takes_in_what_stands_on_it() {
        let mut ui = FilesUi::default();
        ui.corners = vec![(1, [9, 4, 2]), (1, [3, 6, 8])];
        let area = ui.area(40).unwrap();
        assert_eq!((area.min, area.max), ([3, 4, 2], [10, 40, 9]));
        ui.corners.pop();
        assert_eq!(ui.area(40), None);
    }

    #[test]
    fn a_player_is_not_offered_maps_or_campaigns_to_bring_in() {
        let file = |placed, campaign| FolderFile {
            name: "a".into(),
            placed,
            campaign,
        };
        assert!(offered(&file(false, false), false));
        assert!(!offered(&file(true, false), false) && !offered(&file(false, true), false));
        assert!(offered(&file(true, false), true));
    }
}
