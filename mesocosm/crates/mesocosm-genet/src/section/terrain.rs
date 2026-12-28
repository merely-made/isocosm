use super::{Grade, PALETTE, Section};
use isometer::lens::{Surface, TerrainAppearance, TerrainPalette};
use isometer::space::Materials;

pub fn terrain_cell(half_height:f32) -> i64 {
    ((half_height/96.0).ceil().max(1.0) as u32).next_power_of_two() as i64
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TerrainStyle {
    #[default]
    Auto,
    Classic,
    Habitat,
}

impl Section {
    pub fn configure_terrain(
        &mut self,
        style: TerrainStyle,
        section_centre: [f32; 3],
        clearing_y: f32,
    ) {
        let before = (self.grade, self.terrain_appearance);
        if style.resolved() == TerrainStyle::Classic {
            self.terrain_appearance = None;
            self.grade = Grade::retro(PALETTE);
            if before != (self.grade, self.terrain_appearance) {
                self.invalidate_query();
            }
            return;
        }
        self.grade = Grade {
            fog_start: 1.0,
            ..Grade::clay()
        };
        let [soil, rock, unknown] = terrain_colours(style);
        let daylight = super::light::daylight(self.body_tenant.block());
        let sky = [0.64, 0.73, 0.76];
        let night = [0.09, 0.13, 0.18];
        self.terrain_appearance = Some(TerrainAppearance {
            soil,
            rock,
            unknown,
            sky: [0, 1, 2].map(|i| night[i] + daylight * (sky[i] - night[i])),
            underground: [0.09, 0.12, 0.14],
            section_centre,
            clearing_y,
        });
        if before != (self.grade, self.terrain_appearance) {
            self.invalidate_query();
        }
    }

    pub(super) fn bind_terrain_materials(&mut self, materials: Materials) {
        let style = if self.terrain_appearance.is_some() {
            TerrainStyle::Habitat
        } else {
            TerrainStyle::Classic
        };
        self.scene
            .set_terrain_palette(Some(terrain_palette(style, materials)));
    }
}

fn terrain_palette(style: TerrainStyle, materials: Materials) -> TerrainPalette {
    let resolved = style.resolved();
    let [soil, rock, unknown] = terrain_colours(resolved);
    let water = if resolved == TerrainStyle::Habitat {
        [0.035, 0.25, 0.32]
    } else {
        [0.12, 0.34, 0.52]
    };
    let palette = TerrainPalette::new([unknown])
        .with_material(materials.water, water)
        .with_material(materials.soil, soil)
        .with_material(materials.rock, rock);
    if resolved == TerrainStyle::Habitat {
        let mut surfaces = vec![Surface::Plain; palette.len()];
        let assign = |surfaces: &mut [Surface], mat: u8, s: Surface| {
            if let Some(slot) = surfaces.get_mut(usize::from(mat)) {
                *slot = s;
            }
        };
        assign(&mut surfaces, materials.water, Surface::Water);
        assign(&mut surfaces, materials.soil, Surface::Meadow);
        assign(&mut surfaces, materials.rock, Surface::Stone);
        palette.with_surfaces([0, 0, 0], surfaces)
    } else {
        palette
    }
}

fn terrain_colours(style: TerrainStyle) -> [[f32; 3]; 3] {
    match style.resolved() {
        TerrainStyle::Habitat => [[0.23, 0.34, 0.095], [0.28, 0.25, 0.21], [0.60, 0.23, 0.58]],
        _ => [[0.38, 0.24, 0.13], [0.32, 0.34, 0.40], [0.66, 0.20, 0.72]],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_looks_resolve_world_material_ids_instead_of_tracer_constants() {
        let native = Materials {
            air: 0,
            water: 1,
            soil: 2,
            rock: 3,
        };
        let reordered = Materials {
            air: 0,
            water: 7,
            soil: 5,
            rock: 1,
        };
        for style in [
            TerrainStyle::Auto,
            TerrainStyle::Classic,
            TerrainStyle::Habitat,
        ] {
            let a = terrain_palette(style, native);
            let b = terrain_palette(style, reordered);
            for (old, new) in [
                (native.water, reordered.water),
                (native.soil, reordered.soil),
                (native.rock, reordered.rock),
            ] {
                assert_eq!(a.colour(old), b.colour(new));
                assert_ne!(a.colour(old), a.colour(0));
            }
        }
    }
}

impl TerrainStyle {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "auto" => Some(Self::Auto),
            "classic" => Some(Self::Classic),
            "habitat" => Some(Self::Habitat),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Classic => "classic",
            Self::Habitat => "habitat",
        }
    }

    pub fn resolved(self) -> Self {
        match self {
            Self::Auto => Self::Habitat,
            explicit => explicit,
        }
    }
}
