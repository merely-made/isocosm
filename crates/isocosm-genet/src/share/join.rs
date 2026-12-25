use super::codes::{FriendCode, InviteCode, Way};
use crate::family_guest::FamilyGuest;
use crate::family_table::host_net::{CARD_FILE, read_json, write_json};
use crate::family_table::invite::{TERMS, now_ms};
use crate::peer_session::custody::TableIdentity;
use graphshell_host::invitation::Contact;
use isonetry::family_network::reach::Reach;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::JoinHandle;

const REMEMBERED: &str = "joined.json";

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Joined {
    pub session: uuid::Uuid,
    pub table: String,
    pub way: Way,
    pub owner: [u8; 32],
    pub me: [u8; 32],
}

impl Joined {
    pub(super) fn remembered(root: &Path) -> Option<Self> {
        read_json(&root.join(REMEMBERED)).ok()
    }

    fn folder(&self, root: &Path) -> PathBuf {
        root.join(format!("joined-{}", self.session.simple()))
    }

    pub(super) fn start_after(
        &self,
        prior: Option<JoinHandle<()>>,
        root: &Path,
        identity: &TableIdentity,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<FamilyGuest, String> {
        let reach = match self.way {
            Way::Internet => Reach::Internet,
            Way::ThisNetwork => Reach::ThisNetwork,
            Way::Reticulum => Reach::Reticulum { listen: None, connect: Vec::new() },
        };
        let signer = Arc::clone(&identity.signer);
        let (guest, _) = FamilyGuest::start_after(prior, signer, self.folder(root), reach, wake)?;
        Ok(guest)
    }

    pub(super) fn keep(&self, root: &Path) -> Result<(), String> {
        std::fs::create_dir_all(root).map_err(|error| error.to_string())?;
        write_json(&root.join(REMEMBERED), self)
    }
}

impl super::Sharing {
    pub(super) fn accept_while_joined(
        &mut self,
        root: &Path,
        identity: &TableIdentity,
        code: &str,
        guest: &mut Option<FamilyGuest>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<bool, String> {
        let held = self.joined.clone().ok_or("Leave this table first.")?;
        let joined = accept(root, identity, code)?;
        if held.session != joined.session {
            held.keep(root)?;
            return Err("That invitation is for another table. Leave this one first.".into());
        }
        if (held.way, held.me) == (joined.way, joined.me) {
            self.joined = Some(joined);
            return Ok(false);
        }
        let prior = guest.take().map(FamilyGuest::retire);
        *guest = Some(joined.start_after(prior, root, identity, wake)?);
        self.joined = Some(joined);
        Ok(true)
    }
}

pub(super) fn friend_code(identity: &TableIdentity, name: &str) -> Result<String, String> {
    FriendCode::write(name, Contact::create(&*identity.signer, &TERMS)?)
}

pub(super) fn accept(root: &Path, identity: &TableIdentity, text: &str) -> Result<Joined, String> {
    let me = Contact::create(&*identity.signer, &TERMS)?;
    let code = InviteCode::read(text, &me, now_ms())?;
    let joined = Joined {
        session: code.invitation.session,
        table: code.table,
        way: code.way,
        owner: code.invitation.owner.root(),
        me: identity.signer.master_public_key().to_bytes(),
    };
    let folder = joined.folder(root);
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let stem: String = me.peer().iter().map(|byte| format!("{byte:02x}")).collect();
    write_json(&folder.join(CARD_FILE), &code.card)?;
    write_json(&folder.join(format!("guest-{stem}.invitation.json")), &code.invitation)?;
    joined.keep(root)?;
    Ok(joined)
}
