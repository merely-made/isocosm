use cambium_genet_winit_host::{HostPointer, Key, KeyPress, NamedKey};
use layout_dom_api::{LayoutDom as _, LocalName, Namespace};

use super::*;

pub(crate) use family::FamilySelftest;
pub(crate) use look::LookSelftest;
pub(crate) use magic::MagicSelftest;
pub(crate) use region::RegionSelftest;
pub(crate) use pathfinder::PathfinderSelftest;
pub(crate) use ars::ArsSelftest;
pub(crate) use overlays::OverlayArm;

mod adjudicate;
mod ars;
mod board;
mod family;
mod look;
mod magic;
mod painted;
mod pathfinder;
mod overlays;
mod region;
mod session;
mod surfaces;
mod terrain;
pub(crate) use terrain::TerrainReceipt;
mod watchtower;
mod world;

fn deliver_key(runner: &mut Runner, press: &KeyPress) {
    if hooks::key_intercept(runner, press) {
        return;
    }
    if let Some(event) = press.to_runner_key() {
        runner.dispatch_key(event);
    }
}

fn type_text(runner: &mut Runner, text: &str) {
    for c in text.chars() {
        let key = if c == ' ' {
            Key::Named(NamedKey::Space)
        } else {
            Key::Character(c.to_string())
        };
        deliver_key(runner, &KeyPress::new(key));
    }
}

fn caret_lane(runner: &Runner) -> Option<String> {
    let node = runner.focus()?;
    let dom = runner.dom();
    let dom = dom.borrow();
    let parent = dom.parent(node)?;
    dom.attribute(parent, &Namespace::from(""), &LocalName::from("class"))
        .map(str::to_owned)
}

fn compendium_index(runner: &Runner) -> (usize, Option<String>) {
    let dom = runner.dom();
    let dom = dom.borrow();
    let rows = dom.all_with_class(dom.document(), "compendium-link");
    let first = rows.first().and_then(|&node| {
        dom.dom_children(node)
            .find_map(|child| dom.text(child).map(str::to_owned))
    });
    (rows.len(), first)
}
