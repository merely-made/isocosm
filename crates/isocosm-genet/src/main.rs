use std::cell::RefCell;
use std::rc::Rc;

use isocosm_campaign::EntropyTape;
use isocosm_views::{NetMode, UiChild, UiState, app_css, app_root};
use isonetry::family_network::AdmittedRequestPump;

#[cfg(test)]
mod bench;
mod boot;
mod campaign_authoring;
mod devices;
mod dispatch;
mod exchange;
mod editor;
mod family_guest;
mod family_table;
mod hooks;
mod peer_session;
mod product;
mod scenario;
mod share;
mod start;

pub(crate) type Logic = Box<dyn FnMut(&UiState) -> UiChild>;
pub(crate) type Runner = cambium_genet_winit_host::Runner<UiState, Logic, UiChild>;
pub(crate) type Ctx<'a> = cambium_genet_winit_host::AppCtx<'a, UiState, Logic, UiChild>;

const DESIGN_SIZE: (f32, f32) = (1_100.0, 820.0);
const TITLE_HEIGHT: f32 = 36.0;
const WINDOW_DESIGN_SIZE: (f32, f32) = (DESIGN_SIZE.0, DESIGN_SIZE.1 + TITLE_HEIGHT);

fn board_viewport(
    size: (f32, f32),
    window: Option<&dyn cambium_genet_winit_host::HostWindow>,
    zoom: f32,
) -> (f32, f32) {
    let title_height = window.map_or(0.0, |window| {
        (window.titlebar_insets().height / zoom).max(TITLE_HEIGHT)
    });
    (size.0.max(0.0), (size.1 - title_height).max(0.0))
}

struct App {
    sheet: String,
    profile: bool,
    net_intent: Option<NetIntent>,
    campaign_arg: Option<String>,
    last_viewport: (f32, f32),
    family_scenes: isocosm_views::FamilyScenes,
    editor: editor::Presentation,
    family_table: Option<family_table::FamilyTable>,
    family_request_pumps: Vec<AdmittedRequestPump>,
    pub(crate) family_wake: Option<cambium_genet_winit_host::HostWake>,
    family_host_net: Option<family_table::host_net::HostNet>,
    family_guest: Option<family_guest::FamilyGuest>,
    sharing: share::Sharing,
    devices: devices::Devices,
    pack_appearance: Rc<isocosm_views::appearance::Library>,
    generation_tape: EntropyTape,
}

enum NetIntent {
    Host,
    Join(String),
    ResumeHandoff(String),
}

fn main() {
    let app = Rc::new(RefCell::new(App::boot()));
    let init_app = app.clone();
    let options = cambium_genet_winit_host::HostOptions {
        title: "Isocosm".into(),
        initial_logical_size: (
            f64::from(WINDOW_DESIGN_SIZE.0),
            f64::from(WINDOW_DESIGN_SIZE.1),
        ),
        fit_design: Some(WINDOW_DESIGN_SIZE),
        window_frame: cambium_genet_winit_host::WindowFrame::App,
        ..Default::default()
    };
    isomere::host::Assembly::new(product::Isocosm(app))
        .with_optional_lane(scenario::lane())
        .with_capture(scenario::capture())
        .run(options, move |window, commands, wake| {
            hooks::init(&init_app, window, commands, wake)
        })
        .expect("run app");
}
