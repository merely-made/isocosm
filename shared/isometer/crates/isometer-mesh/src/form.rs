// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! The form grammar's volumes (creature lineages brief §5.1). The grammar
//! itself, `express` and its primitives, lives in `isometer_core::form`,
//! where the sim reaches it; this is its presentation face: a part's form
//! as a [`Volume`] of palette slots, the bytes a content pack carries.

pub use isometer_core::form::{FORM_GRAMMAR_V2, FormPart, address, express, solid};

use crate::Volume;

/// The volume of `part` in a box of `2 · half` voxels: each solid voxel
/// its primitive's material slot (`MATERIAL_BODY` to `MATERIAL_EDGE`).
/// Pattern domains are not written into it; a bake reads them from
/// [`solid`].
pub fn voxelize(part: &FormPart, half: [i32; 3]) -> Volume {
    let size = half.map(|h| 2 * h.max(1) as u32);
    let mut volume = Volume::empty(size);
    for (v, slot, _) in solid(part, half) {
        volume.set(v[0], v[1], v[2], slot);
    }
    volume
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MATERIAL_BODY, MATERIAL_EDGE};
    use isometer_core::Role;

    #[test]
    fn a_volume_holds_the_grammars_voxels_as_palette_slots() {
        for (shape, half) in [
            ("wing", [6, 4, 1]),
            ("lump", [3, 3, 3]),
            ("horn", [5, 2, 2]),
        ] {
            let part = express(Role::Limb, shape, half, &[], 4);
            let volume = voxelize(&part, half);
            let cells = solid(&part, half);
            assert_eq!(volume.size, half.map(|h| 2 * h as u32));
            assert_eq!(volume.solid_count(), cells.len(), "{shape}");
            for (v, slot, _) in cells {
                assert_eq!(volume.get(v[0], v[1], v[2]), slot);
                assert!((MATERIAL_BODY..=MATERIAL_EDGE).contains(&slot));
            }
        }
    }
}
