use super::*;
use std::collections::BTreeSet;

fn scene(cells: &[(Cell, u8)]) -> VoxScene {
    let mut palette = vec![[0; 4]; 256];
    palette[1] = [10, 20, 30, 255];
    palette[2] = [40, 50, 60, 255];
    VoxScene {
        palette,
        cells: cells.iter().copied().collect(),
    }
}

fn from_corner(cells: &BTreeMap<Cell, u8>) -> BTreeMap<Cell, u8> {
    let (low, _) = bounds(cells.keys().copied()).unwrap();
    cells
        .iter()
        .map(|(at, index)| ([0, 1, 2].map(|k| at[k] - low[k]), *index))
        .collect()
}

fn part(id: &[u8; 4], content: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    chunk(&mut out, id, content);
    out
}

fn words(values: &[i64]) -> Vec<u8> {
    let mut out = Vec::new();
    for value in values {
        word(&mut out, *value);
    }
    out
}

fn solid(size: [i64; 3], voxels: &[[u8; 4]]) -> Vec<u8> {
    let mut out = part(b"SIZE", &words(&size));
    let mut body = words(&[voxels.len() as i64]);
    for voxel in voxels {
        body.extend_from_slice(voxel);
    }
    out.extend(part(b"XYZI", &body));
    out
}

fn file(children: &[u8]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(b"MAIN");
    word(&mut out, 0);
    word(&mut out, children.len() as i64);
    out.extend_from_slice(children);
    out
}

fn moved(id: i64, child: i64, layer: i64, own: &[(&str, &str)], shift: Cell) -> Vec<u8> {
    let mut body = words(&[id, own.len() as i64]);
    for (key, value) in own {
        text(&mut body, key);
        text(&mut body, value);
    }
    body.extend(words(&[child, -1, layer, 1, 1]));
    text(&mut body, "_t");
    text(&mut body, &format!("{} {} {}", shift[0], shift[1], shift[2]));
    part(b"nTRN", &body)
}

fn shaped(id: i64, models: &[i64]) -> Vec<u8> {
    let mut body = words(&[id, 0, models.len() as i64]);
    for model in models {
        body.extend(words(&[*model, 0]));
    }
    part(b"nSHP", &body)
}

#[test]
fn a_shape_longer_than_one_model_is_split_and_comes_back_whole() {
    let cells = [
        ([0, 0, 0], 1),
        ([255, 3, 0], 2),
        ([256, 0, 2], 1),
        ([600, 1, 300], 2),
    ];
    let bytes = write(&scene(&cells)).unwrap();
    let models = bytes.windows(4).filter(|held| *held == b"XYZI").count();
    assert_eq!(models, 3);
    let back = read(&bytes).unwrap();
    assert_eq!(from_corner(&back.cells), cells.into_iter().collect());
    assert_eq!(back.palette[1], [10, 20, 30, 255]);
    assert_eq!(back.palette[2], [40, 50, 60, 255]);
}

#[test]
fn east_up_and_south_keep_their_hand_in_the_file() {
    let here = [0, 0, 0];
    let (east, up, south) = ([1, 0, 0], [0, 1, 0], [0, 0, 1]);
    let bytes = write(&scene(&[(here, 1), (east, 1), (up, 1), (south, 1)])).unwrap();
    assert_eq!(bytes.windows(4).filter(|held| *held == b"XYZI").count(), 1);
    let at = bytes.windows(4).position(|held| held == b"XYZI").unwrap();
    let voxels: BTreeSet<[u8; 3]> = bytes[at + 16..at + 32]
        .chunks_exact(4)
        .map(|voxel| [voxel[0], voxel[1], voxel[2]])
        .collect();
    let expected: BTreeSet<[u8; 3]> = [[0, 1, 0], [1, 1, 0], [0, 1, 1], [0, 0, 0]].into();
    assert_eq!(voxels, expected);
}

#[test]
fn a_small_shape_is_one_model_standing_on_the_ground_around_the_middle() {
    let bytes = write(&scene(&[([0, 0, 0], 1), ([3, 5, 1], 2)])).unwrap();
    assert_eq!(bytes.windows(4).filter(|held| *held == b"XYZI").count(), 1);
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("0 0 3"), "the model's middle sits over the origin, three up");
}

#[test]
fn a_file_without_colours_uses_the_standard_ones() {
    let bytes = file(&solid([1, 1, 3], &[[0, 0, 0, 1], [0, 0, 1, 216], [0, 0, 2, 255]]));
    let held = read(&bytes).unwrap();
    assert_eq!(held.palette.len(), 256);
    assert_eq!(held.palette[1], [255, 255, 255, 255]);
    assert_eq!(held.palette[2], [255, 255, 204, 255]);
    assert_eq!(held.palette[216], [238, 0, 0, 255]);
    assert_eq!(held.palette[255], [17, 17, 17, 255]);
}

#[test]
fn hidden_objects_hidden_layers_and_later_frames_are_left_out() {
    let mut children = solid([1, 1, 1], &[[0, 0, 0, 1]]);
    children.extend(solid([1, 1, 1], &[[0, 0, 0, 2]]));
    children.extend(solid([1, 1, 1], &[[0, 0, 0, 3]]));
    children.extend(solid([1, 1, 1], &[[0, 0, 0, 4]]));
    children.extend(moved(0, 1, 0, &[], [0, 0, 0]));
    children.extend(part(b"nGRP", &words(&[1, 0, 3, 2, 4, 6])));
    children.extend(moved(2, 3, 0, &[], [0, 0, 0]));
    children.extend(shaped(3, &[0, 1]));
    children.extend(moved(4, 5, 0, &[("_hidden", "1")], [4, 0, 0]));
    children.extend(shaped(5, &[2]));
    children.extend(moved(6, 7, 9, &[], [8, 0, 0]));
    children.extend(shaped(7, &[3]));
    let mut layer = words(&[9, 1]);
    text(&mut layer, "_hidden");
    text(&mut layer, "1");
    layer.extend(words(&[-1]));
    children.extend(part(b"LAYR", &layer));
    let held = read(&file(&children)).unwrap();
    assert_eq!(held.cells.values().copied().collect::<Vec<_>>(), vec![1]);
}

#[test]
fn an_old_file_of_frames_gives_its_first_frame() {
    let mut children = solid([1, 1, 1], &[[0, 0, 0, 1]]);
    children.extend(solid([1, 1, 1], &[[0, 0, 0, 2]]));
    let held = read(&file(&children)).unwrap();
    assert_eq!(held.cells.values().copied().collect::<Vec<_>>(), vec![1]);
}

#[test]
fn one_model_keeps_its_own_places_with_depth_turned_to_face_the_viewer() {
    let held = model(&file(&solid([2, 2, 3], &[[0, 0, 0, 1], [1, 1, 2, 2]]))).unwrap();
    assert_eq!(held.size, [2, 3, 2]);
    let expected: BTreeMap<Cell, u8> = [([0, 0, 1], 1), ([1, 2, 0], 2)].into();
    assert_eq!(held.cells, expected);
}

#[test]
fn damaged_files_are_refused() {
    let whole = write(&scene(&[([0, 0, 0], 1)])).unwrap();
    assert!(read(b"nothing").is_err());
    for length in [4, 12, 21, whole.len() - 1] {
        assert!(read(&whole[..length]).is_err(), "{length}");
    }
    let mut huge = whole;
    let at = huge.windows(4).position(|held| held == b"XYZI").unwrap();
    huge[at + 12..at + 16].copy_from_slice(&i32::MAX.to_le_bytes());
    assert!(read(&huge).is_err());
    assert!(read(&file(&solid([1, 1, 1], &[[0, 3, 0, 1]]))).is_err());
}
