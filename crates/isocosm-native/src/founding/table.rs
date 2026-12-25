use super::Campaign;
use cosmograph::Session;
use cosmograph_overlay::OrdinaryAccess;

impl Campaign {
    pub fn with_table_pack(&self, game: Vec<u8>, access: OrdinaryAccess,
        private: &std::collections::BTreeSet<cosmograph::schema::Key>, input: &crate::native::pack::PackEnvelope)
        -> Result<(Self, Vec<u8>, String), String> {
        let (replay,game,accepted) = self.replay.with_table_pack(game,access,private,input)?;
        Ok((Self { replay,..self.clone() },game,accepted))
    }
    pub fn table_session(&self) -> &Session { self.replay.table_session() }

    pub fn with_table_commands<T>(&self, act: impl FnOnce(&mut Session) -> Result<T, String>)
        -> Result<(Self, T), String> {
        let (replay, value) = self.replay.with_table_commands(act)?;
        Ok((Self { replay, ..self.clone() }, value))
    }

    pub fn with_table_input(&self, game: Vec<u8>, access: OrdinaryAccess, bytes: &[u8])
        -> Result<(Self, Vec<u8>, String), String> {
        let (replay, game, accepted) = self.replay.with_table_input(game, access, bytes)?;
        Ok((Self { replay, ..self.clone() }, game, accepted))
    }

    pub fn with_table_edit(&self, game: Vec<u8>, access: OrdinaryAccess,
        input: &crate::native::EditInput, initiative: bool) -> Result<(Self, Vec<u8>, String), String> {
        let (replay, game, accepted) = self.replay.with_table_edit(game, access, input, initiative)?;
        Ok((Self { replay, ..self.clone() }, game, accepted))
    }

    pub fn with_table_time(&self, game: Vec<u8>, access: OrdinaryAccess,
        roster: &crate::native::time::Roster, envelope: &cosmograph_overlay::vtt::VttIntentEnvelope)
        -> Result<(Self, Vec<u8>, String), String> {
        let (replay, game, accepted) = self.replay.with_table_time(game, access, roster, envelope)?;
        Ok((Self { replay, ..self.clone() }, game, accepted))
    }

    pub fn with_table_journey(&self, game: Vec<u8>, access: OrdinaryAccess,
        roster: &crate::native::time::Roster, input: &crate::native::joint_journey::JourneyEnvelope)
        -> Result<(Self, Vec<u8>, String), String> {
        let (replay, game, accepted) = self.replay.with_table_journey(game,access,roster,input)?;
        Ok((Self { replay, ..self.clone() },game,accepted))
    }
}
