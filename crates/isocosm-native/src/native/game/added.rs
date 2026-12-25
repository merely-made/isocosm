use super::{ADDED_VERSION, ASIDE_VERSION, GameBindings};
use cosmograph::schema::{Id, Key};

impl GameBindings {
    pub(in crate::native) fn record_added(&mut self, body: Id, player: Id) {
        self.version = self.version.max(ADDED_VERSION);
        self.added.insert(body, player);
    }

    pub(in crate::native) fn added_by(&self, player: Id) -> impl Iterator<Item = Id> + '_ {
        self.added
            .iter()
            .filter(move |(_, by)| **by == player)
            .map(|(body, _)| *body)
    }

    pub(in crate::native) fn record_aside(&mut self, character: Key, site: Id, at: [i64; 3]) {
        self.version = self.version.max(ASIDE_VERSION);
        self.aside.insert(character, (site, at));
    }

    pub(in crate::native) fn aside(&self, character: &str) -> Option<(Id, [i64; 3])> {
        self.aside.get(character).copied()
    }
}
