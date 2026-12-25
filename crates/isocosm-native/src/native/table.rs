use super::Replay;
use cosmograph::Session;
use cosmograph_overlay::OrdinaryAccess;

impl Replay {
    pub(crate) fn with_table_pack(&self, game: Vec<u8>, access: OrdinaryAccess,
        private: &std::collections::BTreeSet<cosmograph::schema::Key>, input: &super::pack::PackEnvelope)
        -> Result<(Self, Vec<u8>, String), String> {
        let mut session = self.session.clone();
        let (accepted, game) = super::pack::submit_pack(&mut session,game,access,private,input)?;
        Ok((Self { session },game,accepted))
    }
    pub(crate) fn table_session(&self) -> &Session { &self.session }

    pub(crate) fn with_table_commands<T>(&self, act: impl FnOnce(&mut Session) -> Result<T, String>)
        -> Result<(Self, T), String> {
        let mut session = self.session.clone();
        let value = act(&mut session)?;
        Ok((Self { session }, value))
    }

    pub(crate) fn with_table_input(&self, game: Vec<u8>, access: OrdinaryAccess, bytes: &[u8])
        -> Result<(Self, Vec<u8>, String), String> {
        let mut session = self.session.clone();
        let (accepted, game) = super::submit_external_table_access(&mut session, game, bytes, access)?;
        Ok((Self { session }, game, accepted))
    }

    pub(crate) fn with_table_edit(&self, game: Vec<u8>, access: OrdinaryAccess,
        input: &super::edits::EditInput, initiative: bool) -> Result<(Self, Vec<u8>, String), String> {
        let mut session = self.session.clone();
        let (accepted, game) = super::submit_edit(&mut session, game, access, input, initiative)?;
        Ok((Self { session }, game, accepted))
    }

    pub(crate) fn with_table_time(&self, game: Vec<u8>, access: OrdinaryAccess,
        roster: &super::time::Roster, envelope: &cosmograph_overlay::vtt::VttIntentEnvelope)
        -> Result<(Self, Vec<u8>, String), String> {
        let mut session = self.session.clone();
        let (accepted, game) = super::submit_time(&mut session, game, access, roster, envelope)?;
        Ok((Self { session }, game, accepted))
    }

    pub(crate) fn with_table_journey(&self, game: Vec<u8>, access: OrdinaryAccess,
        roster: &super::time::Roster, input: &super::joint_journey::JourneyEnvelope)
        -> Result<(Self, Vec<u8>, String), String> {
        let mut session = self.session.clone();
        let (accepted, game) = super::joint_journey::submit_journey(&mut session,game,access,roster,input)?;
        Ok((Self { session },game,accepted))
    }
}
