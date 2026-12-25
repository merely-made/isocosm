use super::FamilyCheckpointDescriptor;
use graphshell_native::{
    admission::{CONNECT_ACTION, GRAPHSHELL_DOMAIN, PROJECTION_SERVICE},
    carrier::{projection_alpn, projection_policy},
    invitation::{Card, INVITE_AGAIN, Invitation, InvitationParty, InvitationTerms},
    network_carrier::dial_projection_session,
};
use notochord::{AdmittedPrincipal, LocalNetworkPolicy, NetworkId, ProfileRef, TrustedRoot};
use insigne::DerivedKeyAttestation;
use murm_replication::Writer;
use p2panda_core::VerifyingKey;
use murm_sync::IrohOverlay;
use personae::IdentityProvider;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use transport::{IrohStream, IrohTransport, PeerID, Transport};

pub const DOMAIN: &str = GRAPHSHELL_DOMAIN;

pub const MAX_SESSIONS: u32 = 8;

pub fn profile() -> ProfileRef {
    ProfileRef { id: "mere.base".into(), revision: 1 }
}

pub async fn bind(party: &dyn InvitationParty, terms: &InvitationTerms, records: bool)
-> Result<IrohOverlay, String> {
    let key = party.carrier(terms.label)?;
    let carrier = IrohTransport::builder_for(&key).alpns(vec![projection_alpn()]).bind().await
        .map_err(|e| e.to_string())?;
    let builder = IrohOverlay::builder();
    let builder = if records { builder.gossip() } else { builder };
    builder.mount(Arc::new(carrier)).await
        .map_err(|e| e.to_string())
}

pub fn record_key(identity: Arc<dyn IdentityProvider>, salt: &[u8]) -> Result<Writer, String> {
    Writer::derived(identity, salt).map_err(|e| e.to_string())
}

pub fn record_attestation(identity: &dyn IdentityProvider, salt: &[u8])
-> Result<DerivedKeyAttestation, String> {
    identity.attest_derived_key(salt).map_err(|e| e.to_string())
}

pub fn topic(terms: &InvitationTerms, owner: [u8; 32], session: uuid::Uuid) -> [u8; 32] {
    terms.network(owner, session)
}

pub fn policy(terms: &InvitationTerms, owner: [u8; 32], session: uuid::Uuid) -> LocalNetworkPolicy {
    projection_policy(NetworkId(terms.network(owner, session)),
        vec![TrustedRoot { authority: owner, issuer: owner }], vec![profile()], Some(MAX_SESSIONS))
}

pub fn serves(terms: &InvitationTerms, session: uuid::Uuid, principal: &AdmittedPrincipal) -> bool {
    principal.action.domain == DOMAIN
        && principal.action.path == terms.path(session)
        && principal.action.action == CONNECT_ACTION
        && terms.path(session).starts_with(PROJECTION_SERVICE)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FamilyCard {
    pub version: u16,
    pub card: Card,
    pub records: DerivedKeyAttestation,
    pub checkpoint: FamilyCheckpointDescriptor,
}

impl FamilyCard {
    pub const VERSION: u16 = 2;

    pub fn check(&self, terms: &InvitationTerms, record_salt: &[u8], invitation: &Invitation)
    -> Result<VerifyingKey, String> {
        if self.version != Self::VERSION {
            return Err(INVITE_AGAIN.into());
        }
        self.card.check(terms, invitation)?;
        let records = self.records.check(record_salt)
            .map_err(|error| format!("the record key's attestation: {error:?}"))?;
        if records.master() != &self.card.owner.root()
            || self.checkpoint.family_session.0 != *invitation.session.as_bytes() {
            return Err("the family card names another owner or session".into());
        }
        VerifyingKey::from_bytes(records.derived()).map_err(|e| e.to_string())
    }
}

pub async fn dial(transport: &IrohOverlay, party: &dyn InvitationParty, terms: &InvitationTerms,
    invitation: &Invitation, card: &Card) -> Result<(PeerID, IrohStream), String> {
    let peer = transport.add_peer_ticket(&card.ticket).await.map_err(|e| e.to_string())?;
    if peer.to_bytes() != card.owner.peer() {
        return Err("the card's ticket names another holder".into());
    }
    let hello = invitation.hello(terms, party, profile(), transport.local_peer_id())?;
    let stream = dial_projection_session(transport, peer, &hello, &Default::default()).await
        .map_err(|e| e.to_string())?
        .map_err(|reason| format!("admission refused: {reason:?}"))?;
    Ok((peer, stream))
}
