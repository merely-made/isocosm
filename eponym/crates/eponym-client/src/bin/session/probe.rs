use std::{cell::Cell, path::PathBuf, rc::Rc};

use cambium_genet_winit_host::AppCtx;
use mandrake::{CostObservation, Totals, Viewport};
use taproot::{ProbeSnapshot, Scenario};

use super::SessionApp;
use super::view::{Child, Logic, SHEET};

#[path = "probe_act.rs"]
mod act;
#[path = "probe_pixels.rs"]
mod pixels;
#[path = "probe_state.rs"]
mod state;

pub(super) type Context<'a> = AppCtx<'a, SessionApp, Logic, Child>;

pub(super) struct SessionProduct {
    drained: usize,
}

impl mandrake::Product for SessionProduct {
    type State = SessionApp;
    type Logic = Logic;
    type View = Child;

    const KIND: &'static str = "paredros-session";
    const SURFACE: &'static str = "paredros-session";
    const LOG_PREFIX: &'static str = "session";

    fn sheet(&self) -> &'static str {
        SHEET.as_str()
    }

    fn snapshot(&self, ctx: &Context<'_>, captures: usize, opacity: f32) -> ProbeSnapshot {
        state::snapshot(ctx, captures, opacity)
    }

    fn drain_events(&mut self, ctx: &mut Context<'_>) -> Vec<String> {
        let (events, seen) = state::events_since(ctx, self.drained);
        self.drained = seen;
        events
    }

    fn default_capture_path(&self) -> PathBuf {
        default_out_dir().join("scratch_session.png")
    }

    fn act(&mut self, ctx: &mut Context<'_>, label: &str) -> bool {
        let mut done = false;
        ctx.runner.update(|state| done = act::act(state, label));
        done
    }

    fn busy(&self, ctx: &Context<'_>, capture_pending: bool) -> Option<bool> {
        let rendered = ctx.runner.state().scene.borrow().renders() > 0;
        Some(capture_pending || !rendered)
    }

    fn viewport(&self, ctx: &Context<'_>) -> Option<Viewport> {
        pixels::viewport(ctx)
    }

    fn cost_observation(&self, ctx: &Context<'_>) -> CostObservation {
        let scene = ctx.runner.state().scene.borrow();
        let stats = scene.body_stats();
        CostObservation {
            totals: Totals {
                redraws: scene.renders(),
                mesh_bytes: stats.mesh_upload_bytes + stats.march_upload_bytes,
                instance_bytes: stats.instance_upload_bytes,
            },
            valid: scene.last_error().is_none(),
            populated: stats.draw_parts > 0,
        }
    }
}

pub(super) fn default_out_dir() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map(|eponym| eponym.join("testing").join("session"))
        .unwrap_or_else(|| PathBuf::from("testing/session"))
}

pub(super) fn lane(
    scenario: Option<Scenario>,
    receipt: Option<PathBuf>,
    final_capture: Option<PathBuf>,
    exit_code: Rc<Cell<i32>>,
    frames: Option<u32>,
) -> mandrake::Lane<SessionProduct> {
    mandrake::Lane::new(
        SessionProduct { drained: 0 },
        scenario,
        receipt,
        final_capture,
        exit_code,
    )
    .with_frame_limit(frames)
}

pub(super) struct Options {
    pub scenario: Option<Scenario>,
    pub receipt: Option<PathBuf>,
    pub capture: Option<PathBuf>,
    pub frames: Option<u32>,
    pub size: (f64, f64),
    pub render_scale: u32,
    pub driven: bool,
}

const HELP: &str = "\
eponym-client session — one played Eponym session as a Cambium document.

  --scenario PATH  drive the run from a text scenario and exit 1 if it fails
  --receipt PATH   write the run's receipt JSON
  --capture PATH   write the final frame as a PNG, and name generated captures
  --frames N       bound scenario work to N presented frames
  --size WxH       initial window size in logical pixels (default 1240x820)
  --render-scale N draw at 1/N viewport resolution and upscale nearest (1 to 8, default 1)
  --help           this text

Without any of these the window is interactive; PAREDROS_SESSION_SMOKE=1 still
runs the scripted in-window smoke instead. Artifacts default to scratch names
under eponym/testing/session/; acceptance receipts are kept in
eponym/testing/session/receipts/<date>/.";

pub(super) fn options() -> Option<Options> {
    let (mut scenario, mut receipt, mut capture, mut frames) = (None, None, None, None);
    let mut size = (1240.0, 820.0);
    let mut render_scale = 1;
    let mut args = std::env::args().skip(1);
    let fail = |why: &str| -> ! {
        eprintln!("session: {why}");
        std::process::exit(2);
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--scenario" => {
                let path = args
                    .next()
                    .unwrap_or_else(|| fail("--scenario wants a path"));
                let text = std::fs::read_to_string(&path)
                    .unwrap_or_else(|error| fail(&format!("scenario {path}: {error}")));
                scenario = Some(
                    Scenario::parse(&text)
                        .unwrap_or_else(|error| fail(&format!("scenario {path}: {error}"))),
                );
            },
            "--receipt" => {
                receipt = Some(PathBuf::from(
                    args.next()
                        .unwrap_or_else(|| fail("--receipt wants a path")),
                ))
            },
            "--capture" => {
                capture = Some(PathBuf::from(
                    args.next()
                        .unwrap_or_else(|| fail("--capture wants a path")),
                ))
            },
            "--frames" => {
                frames = Some(
                    args.next()
                        .and_then(|value| value.parse().ok())
                        .unwrap_or_else(|| fail("--frames wants a positive count")),
                );
            },
            "--size" => {
                let value = args.next().unwrap_or_default();
                let parsed = value.split_once('x').and_then(|(width, height)| {
                    Some((width.parse::<f64>().ok()?, height.parse::<f64>().ok()?))
                });
                size = parsed
                    .filter(|(width, height)| *width >= 1.0 && *height >= 1.0)
                    .unwrap_or_else(|| fail("--size wants positive WIDTHxHEIGHT"));
            },
            "--render-scale" => {
                render_scale = args.next().and_then(|value| value.parse().ok())
                    .filter(|scale| (1..=8).contains(scale))
                    .unwrap_or_else(|| fail("--render-scale wants 1 to 8"));
            },
            "--help" | "-h" => {
                println!("{HELP}");
                return None;
            },
            other => eprintln!("session: ignoring unknown argument: {other}"),
        }
    }
    let driven = scenario.is_some() || receipt.is_some() || capture.is_some() || frames.is_some();
    Some(Options {
        scenario,
        receipt: receipt.or_else(|| driven.then(|| default_out_dir().join("scratch_session.json"))),
        capture: capture.or_else(|| driven.then(|| default_out_dir().join("scratch_session.png"))),
        frames,
        size,
        render_scale,
        driven,
    })
}
