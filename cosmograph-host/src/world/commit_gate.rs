use std::collections::BTreeMap;

use cosmograph::Session;

pub trait CommitGate {
    fn before_publish(
        &self,
        before: &Session,
        before_sections: &BTreeMap<String, Vec<u8>>,
        before_revision: u64,
        candidate: &Session,
        candidate_sections: &BTreeMap<String, Vec<u8>>,
        candidate_revision: u64,
    ) -> Result<(), String>;
}
