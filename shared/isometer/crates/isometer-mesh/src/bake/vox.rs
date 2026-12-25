use crate::bake::recipe::Palette;
use crate::voxel::Voxels;

pub fn load_vox(bytes: &[u8]) -> Option<(Voxels, Palette)> {
    let model = crate::vox::model(bytes).ok()?;
    let [dx, dy, dz] = model.size.map(|side| side.max(1) as i32);
    let mut vox = Voxels::new(dx, dy, dz);
    for ([x, y, z], index) in &model.cells {
        vox.set(*x as i32, *y as i32, *z as i32, index - 1);
    }
    let colors = model.palette.iter().skip(1).map(|c| [c[0], c[1], c[2]]).collect();
    Some((vox, Palette::new(colors)))
}
