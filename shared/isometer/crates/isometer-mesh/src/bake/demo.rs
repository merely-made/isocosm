use crate::bake::recipe::Palette;
use crate::voxel::Voxels;

pub fn hero() -> (Voxels, Palette) {
    const SKIN: u8 = 0;
    const SHIRT: u8 = 1;
    const PANTS: u8 = 2;
    const BELT: u8 = 3;
    const HAIR: u8 = 4;
    const BOOT: u8 = 5;
    const EYE: u8 = 6;
    let palette = Palette::new(vec![
        [240, 195, 155],
        [205, 65, 60],
        [60, 72, 130],
        [40, 40, 52],
        [110, 72, 42],
        [52, 42, 40],
        [30, 28, 34],
    ]);

    let mut m = Voxels::new(10, 24, 8);
    m.fill(2, 4, 2, 9, 2, 6, PANTS);
    m.fill(6, 8, 2, 9, 2, 6, PANTS);
    m.fill(2, 4, 0, 2, 2, 6, BOOT);
    m.fill(6, 8, 0, 2, 2, 6, BOOT);
    m.fill(2, 8, 9, 10, 2, 6, BELT);
    m.fill(2, 8, 10, 17, 2, 6, SHIRT);
    m.fill(0, 2, 10, 16, 3, 5, SHIRT);
    m.fill(8, 10, 10, 16, 3, 5, SHIRT);
    m.fill(0, 2, 10, 11, 3, 5, SKIN);
    m.fill(8, 10, 10, 11, 3, 5, SKIN);
    m.fill(3, 7, 17, 22, 2, 6, SKIN);
    m.fill(3, 7, 21, 24, 2, 6, HAIR);
    m.fill(3, 7, 21, 22, 2, 3, HAIR);
    m.set(4, 19, 2, EYE);
    m.set(6, 19, 2, EYE);
    (m, palette)
}

pub fn tile() -> (Voxels, Palette) {
    const GRASS: u8 = 0;
    const GRASS2: u8 = 1;
    const DIRT: u8 = 2;
    let palette = Palette::new(vec![[86, 150, 74], [66, 122, 58], [120, 92, 62]]);

    let (w, d) = (8, 8);
    let mut m = Voxels::new(w, 2, d);
    m.fill(0, w, 0, 1, 0, d, DIRT);
    m.fill(0, w, 1, 2, 0, d, GRASS);
    let mut n: u32 = 0x9e37_79b9;
    for x in 0..w {
        for z in 0..d {
            n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            if (n >> 28) & 3 == 0 {
                m.set(x, 1, z, GRASS2);
            }
        }
    }
    (m, palette)
}
