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
    if runner.state().picking_target() && named(press, NamedKey::Escape) {
        runner.update(|ui| ui.cancel_action_pick());
        return true;
    }
    if runner.state().context_menu.is_some() && named(press, NamedKey::Escape) {
        runner.update(|ui| ui.close_context_menu());
        return true;
    }
    if let Some((_, lane)) = focused_lane(runner) {
        if named(press, NamedKey::Escape) {
            match lane {
                Lane::Command => runner.update(|ui| ui.command_cancel()),
                Lane::Whisper => runner.update(|ui| ui.compose_cancel()),
                Lane::Search => runner.update(|ui| ui.compendium_escape()),
                Lane::CharacterName | Lane::CharacterOwner => {
                    runner.update(|ui| ui.close_character())
                },
                Lane::VttPayload | Lane::StartName | Lane::Field(_) => {},
                Lane::MapName => runner.update(|ui| {
                    ui.map_key("escape", false);
                }),
            }
            return true;
        }
        if named(press, NamedKey::Enter) {
            match lane {
                Lane::Command => runner.update(|ui| ui.command_submit()),
                Lane::Whisper => runner.update(|ui| ui.compose_send()),
                Lane::Search => {},
                Lane::CharacterName | Lane::CharacterOwner => {
                    runner.update(|ui| ui.create_character())
                },
                Lane::VttPayload => {},
                Lane::MapName => runner.update(|ui| ui.map_name_entered()),
                Lane::StartName => runner.update(|ui| ui.create_campaign()),
                Lane::Field(key) => runner.update(|ui| ui.field_entered(&key)),
            }
            return true;
        }
        return false;
    }
    if runner.state().compendium_open {
        if named(press, NamedKey::Escape) {
            runner.update(|ui| ui.compendium_escape());
        }
        return true;
    }
    if runner.state().character_open {
        if named(press, NamedKey::Escape) {
            runner.update(|ui| ui.close_character());
        }
        return true;
    }
    if runner.state().look_open {
        if named(press, NamedKey::Escape) {
            runner.update(|ui| ui.cancel_look());
        }
        return true;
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
    let mut ui = UiState::new(demo_map());
    ui.appearance = app.pack_appearance.clone();
    let hosting = matches!(app.net_intent, None | Some(NetIntent::Host));
    if let Some(name) = app.campaign_arg.take().filter(|_| hosting) {
        app.open_named(&mut ui, &name);
    }
    let invited = matches!(app.net_intent, Some(NetIntent::Join(_) | NetIntent::ResumeHandoff(_)));
    if app.family_table.is_none() && ui.start.is_none() && !invited {
        app.offer_start(&mut ui);
    }
    let (width, height) = window.inner_size();
    let device = window.scale_factor() as f32;
    let available = (width as f32 / device, height as f32 / device);
    let zoom = cambium_genet_winit_host::fit_zoom(WINDOW_DESIGN_SIZE, available);
    ui.viewport = board_viewport((available.0 / zoom, available.1 / zoom), Some(window), zoom);
    app.last_viewport = ui.viewport;
    crate::peer_session::start(&mut app, &mut ui);

    Init {
        state: ui,
        logic: Box::new({
            let commands = commands.clone();
            move |ui| isomere::host::game_window("I", "Isocosm", &commands, board_root(ui))
        }),
        sheet: app.sheet.clone(),
        fonts: Vec::new(),
        images: Vec::new(),
    }
}

impl App {
    pub(crate) fn sync_viewport(&mut self, ctx: &mut Ctx<'_>) {
        let viewport = board_viewport(ctx.logical_size, ctx.window, ctx.ui_zoom);
        if self.last_viewport == viewport {
            return;
        }
        self.last_viewport = viewport;
        ctx.runner.update(|ui| ui.viewport = viewport);
    }
}
