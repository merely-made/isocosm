use super::*;
use graphshell_host::invitation::{Contact, Invitation, InvitationTerms, Signer};
use isonetry::native_table::PeerParticipant;

pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

pub(crate) const TABLE_LABEL: &str = "isocosm-table";
pub(crate) const RECORD_SALT: &str = "isocosm/table/records/v1";

pub(crate) const TERMS: InvitationTerms = InvitationTerms {
    domain: isonetry::family_network::invited::DOMAIN,
    label: TABLE_LABEL,
    network_label: b"isocosm.table/v1",
    path_root: "/services/projection/isocosm-table",
};

pub(crate) const REPLICA_TERMS: InvitationTerms = InvitationTerms {
    path_root: "/services/projection/isocosm-full-replica",
    ..TERMS
};

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReplicaOffer {
    pub(crate) card: isonetry::family_network::invited::FamilyCard,
    pub(crate) grant: Invitation,
}

impl ReplicaOffer {
    pub(crate) fn verify(
        &self,
        seat: &Invitation,
        peer: [u8; 32],
        now: u64,
    ) -> Result<p2panda_core::VerifyingKey, String> {
        self.grant.check(&REPLICA_TERMS)?;
        self.grant.guest_access(peer, false, false, now)?;
        let cert = &self.grant.grant.certificate;
        if !self.grant.owner.same_party(&seat.owner)
            || !self.grant.guest.same_party(&seat.guest)
            || self.grant.session != seat.session
            || cert.expires_at_ms.is_none()
            || now < cert.not_before_ms
        {
            return Err("replication grant does not cover this seat and table".into());
        }
        self.card.check(&TERMS, RECORD_SALT.as_bytes(), seat)
    }
}

impl FamilyTable {
    pub(crate) fn invitation_session(&self) -> uuid::Uuid {
        uuid::Uuid::from_bytes(self.host.session().0)
    }

    pub(crate) fn invite(
        &mut self,
        signer: &dyn Signer,
        guest: Contact,
        now: u64,
        expires: u64,
    ) -> Result<(Invitation, cosmograph::schema::Id), String> {
        self.invite_player(signer, guest, None, now, expires)
    }

    pub(crate) fn invite_player(
        &mut self,
        signer: &dyn Signer,
        guest: Contact,
        player: Option<cosmograph::schema::Id>,
        now: u64,
        expires: u64,
    ) -> Result<(Invitation, cosmograph::schema::Id), String> {
        guest.check(&TERMS)?;
        if signer.master_public_key().to_bytes() != self.owner_root(signer)? {
            return Err("only the table's owner identity invites".into());
        }
        if let Some(existing) = self
            .access
            .invitations
            .iter()
            .find(|i| i.guest.same_party(&guest))
        {
            let participant = self
                .participant_for_peer(guest.peer())
                .ok_or("an invited guest has lost its participant binding")?;
            if player.is_some_and(|selected| selected != participant) {
                return Err("this contact is already invited as another participant".into());
            }
            if existing
                .guest_access(guest.peer(), false, false, now)
                .is_ok()
            {
                return Ok((existing.clone(), participant));
            }
            let renewed = Invitation::issue(
                signer,
                &TERMS,
                self.invitation_session(),
                guest,
                false,
                now,
                expires,
            )?;
            let mut access = self.access.clone();
            let slot = access
                .invitations
                .iter_mut()
                .find(|i| i.guest.peer() == renewed.guest.peer())
                .ok_or("the expiring seat grant is missing")?;
            *slot = renewed.clone();
            self.host
                .world()
                .product_sections(self.host.world().cut()?, |_, sections| {
                    let mut next = sections.clone();
                    next.insert(
                        ACCESS_SECTION.to_owned(),
                        serde_json::to_vec(&access).map_err(|e| e.to_string())?,
                    );
                    Ok(((), next))
                })?;
            self.access = access;
            return Ok((renewed, participant));
        }
        let reserved = self.participant_for_peer(guest.peer());
        if reserved.is_some() && player != reserved {
            return Err(
                "name the existing participant to invite a contact with a legacy binding".into(),
            );
        }
        let invitation = Invitation::issue(
            signer,
            &TERMS,
            self.invitation_session(),
            guest,
            false,
            now,
            expires,
        )?;
        let mut access = self.access.clone();
        let before = self.host.world().cut()?;
        let participant = self.host.world().product_sections(before, |session, sections| {
            let participant = match player {
                Some(id) => {
                    if id == access.host_participant || access.peers.iter().any(|peer| {
                        peer.participant == id && peer.endpoint != invitation.guest.peer()
                    }) {
                        return Err("the selected participant already belongs to the host or another peer".into());
                    }
                    if !session.sim.state().population.get(id).is_some_and(cosmograph::directing::is_participant) {
                        return Err("the selected player is not a native participant".into());
                    }
                    let game = sections.get(VTT_SECTION).ok_or("missing native VTT section")?;
                    if isocosm_native::native::GameBindings::decode(game)?.seats().is_some_and(|s| s.holds_gm(id)) {
                        return Err("the selected participant holds a GM grant".into());
                    }
                    id
                }
                None => {
                    let joined = session.command(cosmograph::Command::Join)?;
                    joined.strip_prefix("participant:").and_then(|id| id.parse().ok())
                        .ok_or("native join named no participant")?
                }
            };
            if reserved.is_none() {
                access.peers.push(PeerParticipant { endpoint: invitation.guest.peer(), participant });
            }
            access.invitations.push(invitation.clone());
            let mut next = sections.clone();
            next.insert(ACCESS_SECTION.to_owned(), serde_json::to_vec(&access).map_err(|e| e.to_string())?);
            super::friends::join_roster(session, &mut next, participant)?;
            Ok((participant, next))
        })?;
        self.access = access;
        Ok((invitation, participant))
    }

    #[cfg(test)]
    pub(crate) fn invitation_count(&self) -> usize {
        self.access.invitations.len()
    }

    #[cfg(test)]
    pub(crate) fn world_save(&self) -> Result<cosmograph_host::save::WorldSave, String> {
        self.host.world().save()
    }

    pub(crate) fn admits(
        &self,
        principal: &notochord::AdmittedPrincipal,
        chain: &[insigne::delegation::SignedDelegationCertificate],
        now: u64,
    ) -> Result<cosmograph::schema::Id, String> {
        let invitation = self
            .access
            .invitations
            .iter()
            .find(|i| i.guest.peer() == principal.subject)
            .ok_or("this peer holds no invitation to the table")?;
        if invitation.session != self.invitation_session() {
            return Err("the invitation names another table".into());
        }
        invitation.admits(&TERMS, principal, chain, false, now)?;
        self.participant_for_peer(principal.subject)
            .ok_or_else(|| "the invited peer has no participant".into())
    }

    pub(super) fn network_roots(&self, signer: &dyn Signer) -> Result<Vec<[u8; 32]>, String> {
        let mut roots = vec![self.owner_root(signer)?];
        for invitation in &self.access.invitations {
            if !roots.contains(&invitation.owner.root()) {
                roots.push(invitation.owner.root());
            }
        }
        Ok(roots)
    }

    pub(super) fn owner_root(&self, signer: &dyn Signer) -> Result<[u8; 32], String> {
        Ok(self.sequencer.unwrap_or_else(|| {
            self.access.invitations.first().map_or_else(
                || signer.master_public_key().to_bytes(),
                |first| first.owner.root(),
            )
        }))
    }
}

#[cfg(test)]
#[path = "family_invite/tests.rs"]
mod tests;
