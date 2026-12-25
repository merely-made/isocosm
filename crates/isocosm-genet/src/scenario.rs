use cambium_genet_winit_host::{HostPointer, Key, KeyPress, Modifiers, NamedKey};
use mandrake::{Checkpoints, Lane, LaneConfig};
use taproot::{ProbeSnapshot, Selector};

use crate::{Ctx, Logic, UiChild, UiState, hooks, product};

#[cfg(feature = "rehearsal")]
pub(crate) mod elsewhere;

const PREFIX: &str = "ISOCOSM";

pub(crate) struct Table;

pub(crate) fn lane() -> Option<Lane<Table>> {
    let config = LaneConfig::from_env(PREFIX)?;
    let lane = Lane::from_config(config, Table, cambium_genet_winit_host::read_file);
    Some(lane.unwrap_or_else(|why| panic!("{why}")))
}

pub(crate) fn capture() -> Option<isomere::host::Capture> {
    LaneConfig::from_env(PREFIX)
        .is_none()
        .then(|| isomere::host::Capture::from_env(product::CAPTURE))
}

fn numbers<const N: usize>(words: &str) -> Result<[i64; N], String> {
    let read: Result<Vec<i64>, _> = words.split_whitespace().map(str::parse).collect();
    read.ok()
        .and_then(|read| read.try_into().ok())
        .ok_or_else(|| format!("wants {N} whole numbers, got '{words}'"))
}

fn point(ctx: &Ctx<'_>, column: [i64; 2]) -> Result<(f32, f32), String> {
    let ground = taproot::matching_classes(&ctx.runner.dom().borrow(), &Selector::class("map-ground"));
    let ground = ground.first().copied().ok_or("the map is not on screen")?;
    let (x, y, _, _) = ctx.painted_rect(ground).ok_or("the map is not laid out")?;
    let (dx, dy) = ctx.runner.state().map_point(column).ok_or("that place is out of view")?;
    Ok((x + dx, y + dy))
}

impl mandrake::Product for Table {
    type State = UiState;
    type Logic = Logic;
    type View = UiChild;

    const KIND: &'static str = "isocosm-table";
    const SURFACE: &'static str = "isocosm";
    const LOG_PREFIX: &'static str = "isocosm";

    fn sheet(&self) -> &str {
        ""
    }

    fn snapshot(&self, ctx: &Ctx<'_>, _captures: usize, _opacity: f32) -> ProbeSnapshot {
        let read = ctx.runner.state().map_reading();
        read.into_iter()
            .fold(ProbeSnapshot::default(), |snapshot, (name, value)| snapshot.with_field(name, value))
    }

    fn app_step(
        &mut self,
        ctx: &mut Ctx<'_>,
        _checkpoints: Checkpoints<'_>,
        line: &str,
    ) -> Result<(), String> {
        let (verb, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        match verb {
            #[cfg(feature = "rehearsal")]
            "elsewhere" => elsewhere::step(rest),
            "type" => {
                let slot = hooks::focused_text(ctx.runner).ok_or("nothing is ready for typing")?;
                ctx.runner.update(|ui| (slot.get_mut)(ui).insert_str(rest));
                Ok(())
            },
            "enter" | "escape" | "press" => {
                let key = match verb {
                    "enter" => Key::Named(NamedKey::Enter),
                    "escape" => Key::Named(NamedKey::Escape),
                    _ => Key::Character(rest.into()),
                };
                let press = KeyPress {
                    key,
                    text: None,
                    modifiers: Modifiers::default(),
                    repeat: false,
                };
                let taken = hooks::key_intercept(ctx.runner, &press);
                taken.then_some(()).ok_or_else(|| format!("nothing answered {line}"))
            },
            "check-top" => {
                let (column, wanted) = rest.rsplit_once(' ').ok_or("expected x z material")?;
                let ui = ctx.runner.state();
                let actual = ui.map_surface(numbers::<2>(column)?);
                if actual != Some(wanted) {
                    return Err(format!("expected {wanted} at {column}, got {actual:?}: {}", ui.status));
                }
                Ok(())
            },
            "tap" => {
                let (x, y) = point(ctx, numbers::<2>(rest)?)?;
                ctx.pointer.extend([
                    HostPointer::Moved(x, y),
                    HostPointer::Press(x, y),
                    HostPointer::Release(x, y),
                ]);
                Ok(())
            },
            "stroke" => {
                let [a, b, c, d] = numbers::<4>(rest)?;
                let (from, to) = (point(ctx, [a, b])?, point(ctx, [c, d])?);
                ctx.pointer.extend([
                    HostPointer::Moved(from.0, from.1),
                    HostPointer::Press(from.0, from.1),
                    HostPointer::Moved((from.0 + to.0) / 2., (from.1 + to.1) / 2.),
                    HostPointer::Moved(to.0, to.1),
                    HostPointer::Release(to.0, to.1),
                ]);
                Ok(())
            },
            _ => Err(format!("unknown scenario step: {line}")),
        }
    }
}
