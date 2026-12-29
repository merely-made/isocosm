use std::path::{Path, PathBuf};

use mesocosm_runtime::Runtime;
use serde::Serialize;

pub mod layout;
pub mod history;
pub mod components;
pub mod scene;
pub use scene::site_scene;

pub type PlayedTrace = cosmograph::history::Saved;

const NUDGE_EVERY: u64 = 40;

#[derive(Clone, Debug, Serialize)]
pub struct PartSelectionReceipt {
    pub organism: u64,
    pub part: u32,
    pub revision: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct FrameGraphReceipt {
    pub tenant_name: String,
    pub producer_path: String,
    pub fallback_count: u64,
    pub scene_op_boundary: usize,
    pub caller_reported_physical_submission_count: Option<u64>,
    pub logical_opaque_producer_boundaries: usize,
    pub graph_encoder_batches: usize,
    pub graph_submission_boundaries: usize,
    pub logical_plan_dump: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct PlayedReceipt {
    pub mode: &'static str,
    pub seed: u64,
    pub population: u64,
    pub run: mesocosm_runtime::Receipt,
    pub steps: u64,
    pub frames: u32,
    pub refused: usize,
    pub fault: Option<String>,
    pub adapter: String,
    pub backend: String,
    pub site: Option<u64>,
    pub ground_revision: u64,
    pub body_parts: usize,
    pub body_capsules_dropped: u32,
    pub section_roster: u32,
    pub roster_capsules_dropped: u32,
    pub slab_half_height: f32,
    pub camera: &'static str,
    pub terrain_style: &'static str,
    pub bodies: &'static str,
    pub body_budget: usize,
    pub body_light: f32,
    pub body_projection: crate::section::BodyFrameStats,
    pub inspecting: bool,
    pub selected_part: Option<PartSelectionReceipt>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_graph: Option<FrameGraphReceipt>,
    pub trace: Option<String>,
    pub capture: Option<String>,
    pub dev: bool,
    pub dev_intents: u64,
    pub frame_intervals_us: Vec<u64>,
}

pub fn default_out_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .map(|code| code.join("testing").join("mesocosm"))
        .unwrap_or_else(|| PathBuf::from("testing/mesocosm"))
}

pub const DEFAULT_STEM: &str = "scratch_played";

pub fn default_trace_path() -> PathBuf {
    default_out_dir().join(format!("{DEFAULT_STEM}.trace.json"))
}

pub fn default_receipt_path() -> PathBuf {
    default_out_dir().join(format!("{DEFAULT_STEM}.json"))
}

pub fn default_capture_path() -> PathBuf {
    default_out_dir().join(format!("{DEFAULT_STEM}.png"))
}

pub fn assisted_label(dev_intents: u64) -> String {
    if dev_intents > 0 {
        format!("assisted ({dev_intents} dev intents)")
    } else {
        String::new()
    }
}

fn ensure_parent(path: &Path) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    std::fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    ensure_parent(path)?;
    let json = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    std::fs::write(path, json).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn write_world_trace(path: &Path, runtime: &Runtime) -> Result<(), String> {
    ensure_parent(path)?;
    let bytes = runtime.save_world()?.encode()?;
    cosmograph_host::file_save::replace(path, &bytes).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn read_trace(path: &Path) -> Result<PlayedTrace, String> {
    Ok(read_game_trace(path)?.native)
}

pub fn read_game_trace(path: &Path) -> Result<mesocosm_runtime::GameSave, String> {
    mesocosm_runtime::GameSave::from_world(&read_world_trace(path)?)
}

fn read_world_trace(path: &Path) -> Result<cosmograph_host::save::WorldSave, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    history::decode(path, &bytes).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn resume(path: &Path, ticks_per_second: u32) -> Result<Runtime, String> {
    resume_with_mode(path,ticks_per_second,None)
}

pub fn resume_with_mode(path: &Path, ticks_per_second: u32,
    mode: Option<cosmograph::directing::readings::Mode>) -> Result<Runtime, String> {
    Runtime::resume_world(read_world_trace(path)?,ticks_per_second,mode)
}

pub fn replay(path: &Path) -> Result<(u64, u64), String> {
    let saved = read_game_trace(path)?;
    let recorded = saved.native.state_hash;
    let replayed = Runtime::replayed_game(saved)?;
    Ok((recorded, replayed.state_hash))
}

pub fn write_png(path: &Path, width: u32, height: u32, pixels: &[u8]) -> Result<(), String> {
    ensure_parent(path)?;
    let file =
        std::fs::File::create(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(pixels))
        .map_err(|error| error.to_string())
}

pub fn demo_step(runtime: &mut Runtime, step: u64) {
    if let Some(intent) = demo_intent(runtime, step) {
        let envelope = runtime.envelope(intent);
        runtime.queue(envelope);
    }
    runtime.step(1);
}

fn demo_intent(runtime: &Runtime, step: u64) -> Option<cosmograph_overlay::mesocosm::MesocosmIntent> {
    use mesocosm_runtime::{Context, Named, Press};
    let context = Context::default();
    if let Some(checkpoint) = runtime.checkpoint() {
        let press = match checkpoint.occasion {
            mesocosm_runtime::Occasion::Loss(_) => Press::Char('t'),
            _ => Press::Named(Named::Enter),
        };
        return runtime.keyed(&press, &context);
    }
    (step % NUDGE_EVERY == 0).then(|| runtime.keyed(&Press::Char('e'), &context)).flatten()
}
