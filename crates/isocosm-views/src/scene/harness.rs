use isometer::lens::{ATLAS_BUDGET_BYTES, AtlasLimits};
use isometer::{FrameRequest, SceneSource};
use isocosm_core::TileCoord;

use super::board::{BoardPick, BoardSource};
use super::ground::BoardGround;
use super::view::BoardHandle;
use crate::demo::{demo_map, synth_map};
use crate::state::UiState;

pub(super) const PANE: (f32, f32) = (640.0, 480.0);

pub(super) const HEADED_PANE: (f32, f32) = (972.0, 820.0);

pub(super) fn relief_map(edge: u32) -> isocosm_core::MapDocument {
    let mut map = synth_map(edge, edge);
    for row in 0..edge {
        for col in 0..edge {
            map.elevation.set(col, row, ((col / 6 + row / 9) % 8) as u8);
        }
    }
    map
}

pub(super) const CARD: AtlasLimits = AtlasLimits {
    max_texture_dimension_3d: 2048,
    max_atlas_bytes: ATLAS_BUDGET_BYTES,
};

pub(super) fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    static SHARED: std::sync::OnceLock<Option<(wgpu::Device, wgpu::Queue)>> =
        std::sync::OnceLock::new();
    SHARED
        .get_or_init(|| {
            let descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
            let instance = wgpu::Instance::new(descriptor);
            let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
            pollster::block_on(adapter.request_device(&Default::default())).ok()
        })
        .clone()
}

pub(super) struct Board {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pub(super) ui: UiState,
    handle: BoardHandle,
    source: BoardSource,
    pane: (f32, f32),
}

impl Board {
    pub(super) fn new() -> Option<Self> {
        Self::of(demo_map())
    }

    pub(super) fn of(map: isocosm_core::MapDocument) -> Option<Self> {
        Self::sized(map, PANE)
    }

    pub(super) fn sized(map: isocosm_core::MapDocument, pane: (f32, f32)) -> Option<Self> {
        Self::framed(UiState::new(map), pane)
    }

    pub(super) fn with(ui: UiState) -> Option<Self> {
        Self::framed(ui, HEADED_PANE)
    }

    fn framed(mut ui: UiState, pane: (f32, f32)) -> Option<Self> {
        let (device, queue) = device()?;
        ui.viewport = pane;
        let centre = (
            ui.map.ground.width() as i32 / 2,
            ui.map.ground.height() as i32 / 2,
        );
        let (x, y) = ui.geo.tile_to_screen(centre, 0);
        ui.camera = (pane.0 / 2.0 - x, pane.1 / 2.0 - y);
        let mut view = super::view::BoardView::new(ui.map.clone());
        view.sync(&ui);
        let handle = view.into_handle();
        let source = BoardSource::new(handle.clone());
        Some(Self {
            device,
            queue,
            ui,
            handle,
            source,
            pane,
        })
    }

    pub(super) fn draw(&mut self) {
        self.handle.borrow_mut().sync(&self.ui);
        let request = FrameRequest {
            device: &self.device,
            queue: &self.queue,
            size: [self.pane.0 as u32, self.pane.1 as u32],
            aspect: self.pane.0 / self.pane.1,
            color: None,
            needs_frame: true,
            render_scale: 1,
        };
        self.source
            .frame(&request)
            .expect("the scene board draws one frame");
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the frame completes");
    }

    pub(super) fn source(&self) -> &BoardSource {
        &self.source
    }

    pub(super) fn terrain(&self) -> isometer::lens::BrickDiagnostics {
        self.source
            .terrain_diagnostics()
            .expect("a drawn frame leaves a terrain receipt")
    }

    pub(super) fn cost(&self) -> super::ground::GroundCost {
        self.source.ground_cost().expect("the board grew a ground")
    }

    pub(super) fn ground(&self) -> &BoardGround {
        self.source.ground().expect("a drawn board read its ground")
    }

    pub(super) fn device_limits(&self) -> wgpu::Limits {
        self.device.limits()
    }

    pub(super) fn set_residency(&mut self, settings: isometer::ResidencySettings) {
        self.source.set_residency(settings);
    }

    pub(super) fn pick(&self, px: f32, py: f32) -> Option<BoardPick> {
        self.source
            .pick([2.0 * px / self.pane.0 - 1.0, 1.0 - 2.0 * py / self.pane.1])
    }

    pub(super) fn pane(&self) -> (f32, f32) {
        self.pane
    }

    pub(super) fn camera(&self) -> isometer::SlabCamera {
        self.source
            .presented_camera()
            .expect("a drawn board has a camera")
    }
}

macro_rules! board_or_skip {
    ($what:literal) => {
        match crate::scene::harness::Board::new() {
            Some(board) => board,
            None => {
                eprintln!(
                    "SKIPPED: no wgpu adapter on this machine, so no frame is drawn and {} \
                     asserts nothing.",
                    $what
                );
                return;
            },
        }
    };
}

pub(super) use board_or_skip;

pub(super) fn flat_tile(ui: &UiState) -> TileCoord {
    ui.map
        .ground
        .iter()
        .find(|(col, row, kind)| {
            kind.0 != 0 && *ui.map.elevation.get(*col, *row).unwrap_or(&0) == 0
        })
        .map(|(col, row, _)| (col as i32, row as i32))
        .expect("the demo map has flat ground")
}
