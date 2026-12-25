use serde::{Deserialize, Serialize};

pub type TileCoord = (i32, i32);

pub type ScreenPoint = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct IsoGeometry {
    pub tile_w: f32,
    pub tile_h: f32,
    pub elev_step: f32,
}

impl Default for IsoGeometry {
    fn default() -> Self {
        Self {
            tile_w: 32.0,
            tile_h: 16.0,
            elev_step: 8.0,
        }
    }
}

impl IsoGeometry {
    pub fn tile_to_screen(&self, (col, row): TileCoord, elevation: i32) -> ScreenPoint {
        let x = (col - row) as f32 * (self.tile_w / 2.0);
        let y = (col + row) as f32 * (self.tile_h / 2.0) - elevation as f32 * self.elev_step;
        (x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbors_project_to_expected_screen_offsets() {
        let geo = IsoGeometry::default();
        let (x0, y0) = geo.tile_to_screen((0, 0), 0);
        assert_eq!(geo.tile_to_screen((1, 0), 0), (x0 + 16.0, y0 + 8.0));
        assert_eq!(geo.tile_to_screen((0, 1), 0), (x0 - 16.0, y0 + 8.0));
    }

    #[test]
    fn elevation_raises_straight_up() {
        let geo = IsoGeometry::default();
        let (x0, y0) = geo.tile_to_screen((2, 2), 0);
        let (x1, y1) = geo.tile_to_screen((2, 2), 3);
        assert_eq!(x1, x0);
        assert_eq!(y1, y0 - 3.0 * geo.elev_step);
    }
}
