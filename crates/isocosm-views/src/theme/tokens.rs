use isometer_mesh::bake::{BakeParams, bake_facing};

use crate::appearance::Library;

pub(crate) const BOARD_BAKE: BakeParams = BakeParams {
    half_w: 2,
    cube_h: 2,
    facings: 4,
    margin: 2,
};

pub(crate) const SPRITE_FIT: &str =
    "background-size: contain; background-position: bottom center;";

pub fn class_css(library: &Library) -> String {
    use isocosm_core::Facing;
    let mut css = String::new();
    for class in library.classes() {
        let Ok(resolved) = library.resolve(class, None, &[]) else {
            continue;
        };
        for (facing, name) in [
            (Facing::South, "south"),
            (Facing::East, "east"),
            (Facing::North, "north"),
            (Facing::West, "west"),
        ] {
            let index = crate::appearance::bake_facing_of(facing);
            let uri = bake_facing(&resolved.voxels, &resolved.palette, index, &BOARD_BAKE)
                .to_png_data_uri();
            let selector = if facing == Facing::South {
                format!(".token-{class}, .token-{class}.token-facing-{name}")
            } else {
                format!(".token-{class}.token-facing-{name}")
            };
            css.push_str(&format!(
                "{selector} {{ background-image: url(\"{uri}\"); {SPRITE_FIT} }}
"
            ));
        }
    }
    css
}

pub(super) fn voxel_token_css() -> String {
    class_css(&Library::core())
}
