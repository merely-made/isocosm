use isometer::core::ground::Ground;
use modulus::{BrickMap, BrickMapError, BrickProjectionRevision};

pub(crate) fn from_ground(ground: &Ground) -> Result<BrickMap, BrickMapError> {
    from_ground_keys(ground, BrickProjectionRevision(0), ground.keys())
}

pub(crate) fn from_ground_keys(
    ground: &Ground,
    projection_revision: BrickProjectionRevision,
    keys: impl IntoIterator<Item = [i16; 3]>,
) -> Result<BrickMap, BrickMapError> {
    BrickMap::from_keys(projection_revision, keys, |key| {
        ground.brick_materials(key).map(|(brick, _)| brick.raw())
    })
}
