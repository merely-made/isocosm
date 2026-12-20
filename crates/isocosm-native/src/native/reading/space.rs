use super::Reading;
use cosmograph::schema::Id;

impl Reading<'_> {
    pub fn lift(&self, site: Id, level: u8, at: [u32; 2]) -> Result<isometer_space::Chunk, String> {
        self.session.sim.lift(site, level, at)
    }

    pub fn volume(
        &self, site: Id, min: [i64; 2], max: [i64; 2], depth: i64,
    ) -> Result<isometer_space::volume::Volume, String> {
        self.session.sim.volume(site, min, max, depth)
    }

    pub fn position(&self, site: Id) -> Option<[u32; 2]> {
        cosmograph::map::position(self.genesis(), site)
    }
}