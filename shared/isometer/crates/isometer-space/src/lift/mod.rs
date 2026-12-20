pub mod check;
mod bounds;
mod chunk;
mod cliff;
mod corners;
mod lattice;
mod profile;
#[cfg(test)]
mod tests;

pub use chunk::{CHUNK, Chunk, Exception, Materials};
pub(crate) use chunk::{chunk, chunks, soil_depth};
pub use cliff::{CLIFF, Cliff, cliff_spans};
pub use corners::CornerKey;
pub(crate) use corners::{corner_class, corner_height};
pub use lattice::{Lattice, POINTS, fading};
pub(crate) use lattice::lattice_with;
pub use profile::{EdgeProfile, SPANS};
pub(crate) use profile::{border_height, canonical, edge_profile};

fn signed(draw: u64, amplitude: i64) -> i64 {
    if amplitude <= 0 {
        return 0;
    }
    (draw % (2 * amplitude as u64 + 1)) as i64 - amplitude
}
