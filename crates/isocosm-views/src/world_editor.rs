// SPDX-License-Identifier: MPL-2.0
//! Founding belongs to the table window. Entry requests leave the editor as
//! typed values, never a temporary save and a command line.
use crate::{UiChild as Child, UiState};
use cambium::{TextInput, caret_text_field, clickable, el, focusable, lens, text};
use cosmograph::{Founding, Session};
use mesocosm_runtime::Runtime;

pub(crate) mod founding;

pub enum WorldRequest {
    Open,
    New,
    Save(Box<Session>),
    Watch(Box<Session>, u64),
    Play(Box<Runtime>),
}

pub fn export(session: &Session, base: &std::path::Path) -> Result<std::path::PathBuf, String> {
    founding::Panel::save(session, base)
}

pub fn field_access(key: &str) -> Option<(fn(&UiState) -> &TextInput, fn(&mut UiState) -> &mut TextInput)> {
    founding::fields::field_access(key)
}

impl UiState {
    pub fn new_world(&mut self, seed: u64) {
        match founding::Panel::new(Founding::starter(seed)) {
            Ok(panel) => self.founding = Some(Box::new(panel)),
            Err(why) => self.status = why,
        }
    }
    pub fn edit_projection(&mut self,session:Session)->Result<(),String>{
        let draft=session.sim.genesis().founding.clone().ok_or("This table has no founding recipe.")?;
        let mut panel=founding::Panel::from_session(draft,session)?;
        panel.open_watch();
        self.founding=Some(Box::new(panel));
        Ok(())
    }
    pub fn editing_world(&self) -> bool { self.founding.is_some() }
    pub fn editor_running(&self) -> bool {
        self.founding.as_ref().is_some_and(|p| p.playing() || p.forecasting())
    }
    pub fn advance_editor(&mut self) {
        if let Some(p) = &mut self.founding { p.poll_forecast(); p.advance_clock(); }
    }
    pub fn editor_message(&mut self, message: String) {
        if let Some(p) = &mut self.founding { p.notice = message; }
    }
    pub fn close_editor(&mut self) { self.founding = None; }
    pub fn editor_atlas(&self) -> Option<&Session> { self.founding.as_ref()?.atlas() }
    pub fn editor_diagram(&self) -> Option<cambium::GraphCanvasSwatch<usize, bool>> {
        self.founding.as_ref()?.diagram()
    }
}

pub const ATLAS: u64 = founding::ATLAS;
pub const DIAGRAM: u64 = founding::diagram::LEAF;

pub(crate) fn root(ui: &UiState) -> Option<Child> {
    ui.founding.as_deref().map(founding::view)
}

fn button(label: &'static str, action: impl Fn(&mut UiState) + 'static) -> Child {
    Box::new(focusable(clickable(
        el("button", text(label)).attr("aria-label", label),
        move |s: &mut UiState, _| action(s),
    )))
}
fn input(label: &'static str, get: fn(&mut UiState) -> &mut TextInput) -> Child {
    Box::new(el("label", (
        el("span", text(label)),
        el("div", lens(|value: &mut TextInput| caret_text_field(value, &[]), get))
            .attr("class", format!("sim-{}", label.to_lowercase().replace(' ', "-"))),
    )))
}

pub(crate) const CSS: &str = r#"
.authoring { height:100%; overflow-y:auto; box-sizing:border-box; background:#14161d; color:#ced6df; font:14px sans-serif; padding:20px 36px 48px; }
.authoring h1 { font-size:24px; color:#eef3fc; margin:0 0 14px; }
.authoring h2 { font-size:17px; color:#9ed2b4; margin:20px 0 8px; }
.authoring p { margin:6px 0; }
.authoring .author-row { display:flex; align-items:center; gap:8px; flex-wrap:wrap; margin:10px 0; }
.authoring button { cursor:pointer; color:#edf3fa; background:#273b51; border:1px solid #486380; border-radius:4px; padding:7px 12px; }
.authoring button:hover { background:#305c50; }
.authoring label { display:flex; flex-direction:column; gap:5px; min-width:146px; font-size:12px; }
.authoring label div { border-radius:3px; background:#222a36; padding:4px; }
.authoring [role="textbox"] { min-width:126px; color:#f8fafc; }
.authoring [role="status"] { color:#f2ce90; }
"#;
