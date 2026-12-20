use crate::bake::recipe::Palette;
use crate::voxel::Voxels;

pub fn load_vox(bytes: &[u8]) -> Option<(Voxels, Palette)> {
    let data = dot_vox::load_bytes(bytes).ok()?;
    let model = data.models.first()?;

    let mv_x = model.size.x as i32;
    let mv_y = model.size.y as i32;
    let mv_z = model.size.z as i32;
    let mut vox = Voxels::new(mv_x.max(1), mv_z.max(1), mv_y.max(1));
    for v in &model.voxels {
        vox.set(v.x as i32, v.z as i32, v.y as i32, v.i);
    }

    let mut colors: Vec<[u8; 3]> = data.palette.iter().map(|c| [c.r, c.g, c.b]).collect();
    if !colors.is_empty() {
        colors.rotate_right(1);
    }
    Some((vox, Palette::new(colors)))
}
