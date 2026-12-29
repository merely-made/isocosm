use cosmograph::{Session, Command, directing::readings::View, schema::Id};
use cosmograph_overlay::vtt::Assertion;
use super::ContractError;

const OWN: [&str; 2] = [super::handoff::PREFIX, "journal:"];

pub(super) fn own_notes(session: &Session) -> usize {
    let notes = session.sim.state().notes.iter();
    notes.filter(|note| OWN.iter().any(|prefix| note.core.object.starts_with(prefix))).count()
}

pub(crate) fn unforged<T>(
    session: &mut Session,
    change: impl FnOnce(&mut Session) -> Result<T, String>,
) -> Result<T, String> {
    let before = own_notes(session);
    let done = change(session)?;
    check_notes(session, before)?;
    Ok(done)
}

pub(super) fn check_notes(session: &Session, before: usize) -> Result<(), String> {
    if own_notes(session) != before {
        return Err("the table writes its journal and handoffs itself".into());
    }
    Ok(())
}

pub struct WindowReading<'a> { session: &'a Session, visible: &'a View }

impl<'a> WindowReading<'a> {
    pub fn new(session: &'a Session, visible: &'a View) -> Self { Self { session, visible } }
    pub fn characters(&self) -> Vec<(String, Id)> {
        self.session.sim.state().population.groups.iter().filter_map(|(id, group)| {
            let authored = group.entity.authored.as_ref()?;
            self.visible.shows(*id).then(|| (authored.key.clone(), *id))
        }).collect()
    }
    pub fn sites(&self) -> Vec<(String, Id)> {
        self.session.sim.state().sites.iter().filter_map(|(id, site)| {
            let authored = site.authored.as_ref()?;
            self.visible.sites.contains(id).then(|| (authored.key.clone(), *id))
        }).collect()
    }
}

pub fn submit_contract_assertions(session: &mut Session,
    assertions: &[Assertion]) -> Result<(), ContractError> {
    let mut candidate = session.clone();
    for (index, assertion) in assertions.iter().enumerate() {
        let entry = crate::contract::lower(assertion, &candidate.sim)
            .map_err(|refusal| ContractError::Lowering { index, refusal })?;
        candidate.command(Command::Assert(entry))
            .map_err(|reason| ContractError::Native { index, reason })?;
    }
    *session = candidate;
    Ok(())
}
