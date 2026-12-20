use super::*;

pub const BOARD_UNIT: f32 = 8.0;

impl UiState {
    pub fn set_pixel_grid(&mut self, grid: (f32, f32)) {
        self.pixel_grid = grid;
        self.apply_pixel_grid();
    }

    pub fn toggle_integer_pixel_rounding(&mut self) {
        self.integer_pixel_rounding = !self.integer_pixel_rounding;
        self.apply_pixel_grid();
        self.status = format!(
            "pixel grid: {}",
            if self.integer_pixel_rounding {
                "on"
            } else {
                "off"
            }
        );
    }

    fn apply_pixel_grid(&mut self) {
        self.board_scale = if self.integer_pixel_rounding {
            board_scale_for(self.pixel_grid)
        } else {
            1.0
        };
        let base = IsoGeometry::default();
        self.geo = IsoGeometry {
            tile_w: base.tile_w * self.board_scale,
            tile_h: base.tile_h * self.board_scale,
            elev_step: base.elev_step * self.board_scale,
        };
    }
}

fn board_scale_for((scale, zoom): (f32, f32)) -> f32 {
    let device = BOARD_UNIT * scale * zoom;
    if !device.is_finite() || device <= 0.0 {
        return 1.0;
    }
    device.round().max(1.0) / device
}
