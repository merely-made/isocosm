//! Puts the community that a campaign recognises its players through on the
//! person's list of communities, which Turnstone shows.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use community_list::records::{Access, Moot, Standing};
use community_list::{Event, Found, Keeper, Note, persona_of};
use gemot::moot::{MootAccessLevel, MootMember, MootRoster};

const LOOK_EVERY: Duration = Duration::from_secs(3);

pub(crate) struct Communities {
    keeper: Keeper,
    last: Option<Note>,
}

impl Communities {
    pub(crate) fn start(folder: &Path, wake: Arc<dyn Fn() + Send + Sync>) -> Result<Self, String> {
        let open = || {
            let declared = crate::peer_session::custody::for_communities();
            let used = community_list::used("isocosm", declared);
            let endpoint = domain_store::Resident::configured().endpoint;
            let mere = domain_store::Attached::open(&used, endpoint, None, None)?;
            let persona = mere.persona().to_owned();
            Ok((mere, persona))
        };
        let keeper = Keeper::start(folder, open, Default::default, LOOK_EVERY, wake)?;
        Ok(Self { keeper, last: None })
    }

    pub(super) fn tell(&mut self, note: Note) {
        for report in self.keeper.reports.try_iter() {
            if let community_list::Report::Waiting(reason) = report {
                eprintln!("[isocosm] the list of communities waits for Djinn: {reason}");
            }
        }
        if !self
            .last
            .as_ref()
            .is_some_and(|last| last.says_the_same(&note))
        {
            self.keeper.notes.command(note.clone());
            self.last = Some(note);
        }
    }
}

impl super::AuthoringOptions {
    /// Keeps the community this campaign recognises players through on the
    /// person's list. Without one, Djinn is not asked.
    pub(crate) fn list_community(
        &mut self,
        folder: &Path,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(), String> {
        if self.recognition.is_some() {
            self.communities = Some(Communities::start(folder, wake)?);
        }
        Ok(())
    }
}

/// What the community's own records say of the person, if they are in it.
pub(super) fn recognised(
    moot: [u8; 32],
    root: [u8; 32],
    roster: &MootRoster,
    authors: &[MootMember],
    at_ms: u64,
) -> Option<Note> {
    let own = authors.iter().find(|member| member.member == root);
    if own.is_none() && !roster.members.contains_key(&root) {
        return None;
    }
    let access = own.map(|own| match own.access {
        MootAccessLevel::Pull => Access::Pull,
        MootAccessLevel::Read => Access::Read,
        MootAccessLevel::Write => Access::Write,
        MootAccessLevel::Manage => Access::Manage,
    });
    Some(Note {
        event: Event::Open,
        persona: persona_of(&root),
        moot: Moot(moot),
        at_ms,
        found: Some(Found {
            founder: None,
            name: roster.declaration.as_ref().map(|said| said.name.clone()),
            standing: Standing::Member { access },
            place: None,
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gemot::moot::{MootEvent, MootStore};
    use personae::Ed25519Keypair;

    #[tokio::test]
    async fn only_a_community_the_person_is_in_is_listed() {
        const MOOT: [u8; 32] = [0x6d; 32];
        let store = MootStore::in_memory();
        let own = Ed25519Keypair::from_seed([51; 32]);
        let joined = MootEvent::Joined {
            name: "Ada".into(),
            at_ms: 1,
        };
        store
            .author_seed(own.to_seed(), MOOT, &joined)
            .await
            .unwrap();
        let roster = store.roster(MOOT).await.unwrap();
        let root = own.public_key().to_bytes();
        assert!(recognised(MOOT, [9; 32], &roster, &[], 2).is_none());
        let standing = |authors: &[MootMember]| {
            let note = recognised(MOOT, root, &roster, authors, 2).unwrap();
            assert_eq!((note.moot, note.persona), (Moot(MOOT), persona_of(&root)));
            note.found.unwrap().standing
        };
        assert_eq!(standing(&[]), Standing::Member { access: None });
        let writes = [MootMember {
            member: root,
            access: MootAccessLevel::Write,
        }];
        assert_eq!(
            standing(&writes),
            Standing::Member {
                access: Some(Access::Write)
            }
        );
    }
}
