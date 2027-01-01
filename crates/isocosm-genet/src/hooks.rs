use std::cell::RefCell;
use std::rc::Rc;

use cambium_genet_winit_host::{HostWake, HostWindow, Init, Key, KeyPress, NamedKey};

use super::*;

mod text;

pub(crate) use text::focused_text;
use text::{Lane, focused_lane};

fn named(press: &KeyPress, want: NamedKey) -> bool {
    matches!(&press.key, Key::Named(k) if *k == want)
}

pub(crate) fn key_intercept(runner: &mut Runner, press: &KeyPress) -> bool {
    if runner.state().mere.visible() || runner.state().mere_confirm || runner.state().mere_waiting {
        return false;
    }
    if let Some((_, lane)) = focused_lane(runner) {
        if named(press, NamedKey::Escape) {
            match lane {
                Lane::VttPayload | Lane::StartName | Lane::Field(_) => {},
                Lane::MapName => runner.update(|ui| {
                    ui.map_key("escape", false);
                }),
            }
            return true;
        }
        if named(press, NamedKey::Enter) {
            match lane {
                Lane::VttPayload => {},
                Lane::MapName => runner.update(|ui| ui.map_name_entered()),
                Lane::StartName => runner.update(|ui| ui.create_campaign()),
                Lane::Field(key) => runner.update(|ui| ui.field_entered(&key)),
            }
            return true;
        }
        return false;
    }
    if runner.state().start.is_some() {
        return false;
    }
    if runner.state().table_map_shown() {
        let command = press.modifiers.ctrl || press.modifiers.meta;
        let key = match &press.key {
            Key::Character(character) => character.to_string(),
            Key::Named(NamedKey::ArrowLeft) => "left".into(),
            Key::Named(NamedKey::ArrowRight) => "right".into(),
            Key::Named(NamedKey::ArrowUp) => "up".into(),
            Key::Named(NamedKey::ArrowDown) => "down".into(),
            Key::Named(NamedKey::Escape) => "escape".into(),
            _ => return false,
        };
        let mut taken = false;
        runner.update(|ui| taken = ui.map_key(&key, command));
        return taken;
    }
    false
}

pub(crate) fn init(
    app: &Rc<RefCell<App>>,
    window: &dyn HostWindow,
    commands: &cambium_genet_winit_host::WindowCommands,
    wake: &HostWake,
) -> Init<UiState, Logic> {
    let mut app = app.borrow_mut();
    app.family_wake = Some(wake.clone());
    app.devices.start(wake.callback());
    let mut ui = UiState::default();
    ui.appearance = app.pack_appearance.clone();
    let invited = matches!(app.net_intent, Some(NetIntent::Join(_) | NetIntent::ResumeHandoff(_)));
    ui.mere_waiting = app.devices.waiting() && !invited;
    let (width, height) = window.inner_size();
    let device = window.scale_factor() as f32;
    let available = (width as f32 / device, height as f32 / device);
    let zoom = cambium_genet_winit_host::fit_zoom(WINDOW_DESIGN_SIZE, available);
    ui.viewport = board_viewport((available.0 / zoom, available.1 / zoom), Some(window), zoom);
    app.last_viewport = ui.viewport;
    if !ui.mere_waiting {
        app.launch_table(&mut ui);
    }

    Init {
        state: ui,
        logic: Box::new({
            let commands = commands.clone();
            move |ui| isomere::host::game_window("I", "Isocosm", &commands, app_root(ui))
        }),
        sheet: app.sheet.clone(),
        fonts: Vec::new(),
        images: Vec::new(),
    }
}

impl App {
    /// A personal --campaign and a hosted table must wait for the same
    /// address as the shelf. An invitation has its own authority.
    pub(crate) fn launch_table(&mut self, ui: &mut UiState) {
        let hosting = matches!(self.net_intent, None | Some(NetIntent::Host));
        if let Some(name) = self.campaign_arg.take().filter(|_| hosting) {
            self.open_named(ui, &name);
        }
        if self.family_table.is_none() && ui.start.is_none() && hosting {
            self.offer_start(ui);
        }
        crate::peer_session::start(self, ui);
    }

    pub(crate) fn sync_viewport(&mut self, ctx: &mut Ctx<'_>) {
        let viewport = board_viewport(ctx.logical_size, ctx.window, ctx.ui_zoom);
        if self.last_viewport == viewport {
            return;
        }
        self.last_viewport = viewport;
        ctx.runner.update(|ui| ui.viewport = viewport);
    }
}
