use super::codes::{FriendCode, InviteCode, Way};
use crate::family_table::FamilyTable;
use crate::family_table::host_net::{
    Bound, CARD_FILE, HostNet, INVITATION_LIFETIME_MS, read_json, replica_file, write_json,
};
use crate::family_table::invite::{TERMS, now_ms};
use crate::peer_session::custody::TableIdentity;
use graphshell_host::invitation::{Card, Contact, Invitation};
use isocosm_views::{FriendRow, ShareWay};
use isonetry::family_network::reach::Reach;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const DAY_MS: u64 = 24 * 60 * 60 * 1000;

fn address(text: &str) -> Result<SocketAddr, String> {
    text.parse()
        .map_err(|_| format!("{text} is not an address and port, such as 192.168.1.4:4242."))
}

pub(super) fn reach(way: ShareWay, listen: &str, connect: &str) -> Result<Reach, String> {
    Ok(match way {
        ShareWay::Internet => Reach::Internet,
        ShareWay::ThisNetwork => Reach::ThisNetwork,
        ShareWay::Reticulum => Reach::Reticulum {
            listen: (!listen.is_empty()).then(|| address(listen)).transpose()?,
            connect: connect
                .split([',', ' '])
                .filter(|part| !part.is_empty())
                .map(address)
                .collect::<Result<_, _>>()?,
        },
    })
}

pub(super) fn code_way(way: ShareWay) -> Way {
    match way {
        ShareWay::Internet => Way::Internet,
        ShareWay::ThisNetwork => Way::ThisNetwork,
        ShareWay::Reticulum => Way::Reticulum,
    }
}

pub(super) struct Hosting {
    pub folder: PathBuf,
    pub way: ShareWay,
    pub table_name: String,
}

impl Hosting {
    #[cfg(test)]
    pub(super) fn open(
        &self,
        table: &mut FamilyTable,
        identity: &TableIdentity,
        listen: &str,
        connect: &str,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<HostNet, String> {
        let reach = reach(self.way, listen, connect)?;
        let bound = crate::family_table::host_net::bind(&reach, &identity.signer, false)?;
        self.finish(table, identity, bound, wake)
    }

    pub(super) fn finish(
        &self,
        table: &mut FamilyTable,
        identity: &TableIdentity,
        bound: Bound,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<HostNet, String> {
        let signer = Arc::clone(&identity.signer);
        let mut net = table.host_bound(bound, signer, self.folder.clone(), None, wake, None)?;
        net.leave_expired_invitations();
        Ok(net)
    }

    fn files(&self, contact: &Contact) -> [PathBuf; 3] {
        files(&self.folder, contact)
    }

    fn code(&self, contact: &Contact, invitation: Invitation) -> Result<String, String> {
        let [contact_file, invitation_file, _] = self.files(contact);
        write_json(&invitation_file, &invitation)?;
        write_json(&contact_file, contact)?;
        let card: Card = read_json(&self.folder.join(CARD_FILE))?;
        InviteCode::write(&self.table_name, code_way(self.way), invitation, card)
    }

    pub(super) fn invite(
        &self,
        table: &mut FamilyTable,
        identity: &TableIdentity,
        text: &str,
    ) -> Result<(String, String), String> {
        let own = Contact::create(&*identity.signer, &TERMS)?;
        let now = now_ms();
        let friend = FriendCode::read(text, &own, now)?;
        let seated = table.participant_for_peer(friend.contact.peer());
        let (invitation, participant) = table.invite_player(
            &*identity.signer,
            friend.contact.clone(),
            seated,
            now,
            now + INVITATION_LIFETIME_MS,
        )?;
        let name = friend.name.trim();
        if !name.is_empty() && table.runs_seats()? && table.player_name(participant)?.is_none() {
            table.name_player(participant, name)?;
        }
        let name = table.player_name(participant)?.unwrap_or_else(|| "your friend".into());
        Ok((name, self.code(&friend.contact, invitation)?))
    }

    pub(super) fn renew(
        &self,
        table: &mut FamilyTable,
        identity: &TableIdentity,
        player: u64,
    ) -> Result<String, String> {
        let now = now_ms();
        let invitation =
            table.renew_friend(&*identity.signer, player, now, now + INVITATION_LIFETIME_MS)?;
        let contact = invitation.guest.clone();
        self.code(&contact, invitation)
    }

    pub(super) fn remove(
        &self,
        table: &mut FamilyTable,
        net: &mut HostNet,
        player: u64,
    ) -> Result<[u8; 32], String> {
        let contact = table.friend_invitation(player)?.guest;
        let peer = table.remove_friend(player)?;
        net.disconnect(peer);
        forget(&self.files(&contact))?;
        Ok(peer)
    }
}

fn files(folder: &Path, contact: &Contact) -> [PathBuf; 3] {
    let stem = stem(contact.peer());
    [
        folder.join(format!("{stem}.contact.json")),
        folder.join(format!("{stem}.invitation.json")),
        folder.join(replica_file(contact)),
    ]
}

pub(super) fn remove_closed(
    root: &Path,
    table: &mut FamilyTable,
    player: u64,
) -> Result<[u8; 32], String> {
    let contact = table.friend_invitation(player)?.guest;
    let folder = folder(root, table);
    let peer = table.remove_friend(player)?;
    forget(&files(&folder, &contact))?;
    Ok(peer)
}

fn forget(files: &[PathBuf]) -> Result<(), String> {
    for file in files {
        match std::fs::remove_file(file) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(format!("{}: {error}", file.display()));
            },
            _ => {},
        }
    }
    Ok(())
}

fn stem(peer: [u8; 32]) -> String {
    let key: String = peer.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("guest-{key}")
}

pub(super) fn folder(root: &Path, table: &FamilyTable) -> PathBuf {
    root.join(format!("host-{}", table.invitation_session().simple()))
}

pub(super) fn rows(table: &FamilyTable, here: &[[u8; 32]], now: u64) -> Result<Vec<FriendRow>, String> {
    Ok(table
        .friends()?
        .into_iter()
        .map(|friend| FriendRow {
            player: friend.participant,
            name: friend.name.unwrap_or_else(|| "A friend".into()),
            here: here.contains(&friend.peer),
            gm: friend.gm,
            builds: friend.builds,
            days_left: friend.expires.saturating_sub(now).div_ceil(DAY_MS),
        })
        .collect())
}
