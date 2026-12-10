//! Invited peers on the family session (isocosm case 1060, mere stack-lift D4).
//!
//! The owner's identity, never a product key, makes everything here: the
//! transport key is this device's carrier under the table's label, listed in
//! its documents (dramatis persona document D94), and the record key is
//! derived under the product's salt and signs in custody, never handed out
//! (D92). A guest reaches the table only with the owner's invitation
//! (`graphshell_host::invitation`). A seat uses the owner's Graphshell card. A
//! full replica additionally uses a [`FamilyCard`] binding the signed
//! checkpoint descriptor to the owner's attested record key.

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

/// Graphshell's projection service: an invited family peer is admitted to it
/// under the product's path, as Graphshell co-op's guests are.
pub const DOMAIN: &str = GRAPHSHELL_DOMAIN;

/// The base profile the admitted carrier speaks.
pub fn profile() -> ProfileRef {
    ProfileRef { id: "mere.base".into(), revision: 1 }
}

/// Bind the carrier on this device's carrier key under `terms.label`, the
/// key its contact lists, so it is the peer id a guest dials and admission
/// reads, and mount the overlay on it, with gossip when `records` asks for
/// the lane.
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

/// The owner's record-signing key, derived under `salt` and signed with
/// where `identity` keeps it.
pub fn record_key(identity: Arc<dyn IdentityProvider>, salt: &[u8]) -> Result<Writer, String> {
    Writer::derived(identity, salt).map_err(|e| e.to_string())
}

/// The owner's attestation of its record key under `salt`, for a [`FamilyCard`].
pub fn record_attestation(identity: &dyn IdentityProvider, salt: &[u8])
-> Result<DerivedKeyAttestation, String> {
    identity.attest_derived_key(salt).map_err(|e| e.to_string())
}

/// The accepted-record topic: the invitation's network id for this session.
pub fn topic(terms: &InvitationTerms, owner: [u8; 32], session: uuid::Uuid) -> [u8; 32] {
    terms.network(owner, session)
}

/// The owner's admission policy: its own root is the one trusted issuer.
pub fn policy(terms: &InvitationTerms, owner: [u8; 32], session: uuid::Uuid) -> LocalNetworkPolicy {
    projection_policy(NetworkId(terms.network(owner, session)),
        vec![TrustedRoot { authority: owner, issuer: owner }], vec![profile()], Some(8))
}

/// The transport-side action check: connect to this session's path. The
/// owner thread still checks the stored invitation before serving.
pub fn serves(terms: &InvitationTerms, session: uuid::Uuid, principal: &AdmittedPrincipal) -> bool {
    principal.action.domain == DOMAIN
        && principal.action.path == terms.path(session)
        && principal.action.action == CONNECT_ACTION
        && terms.path(session).starts_with(PROJECTION_SERVICE)
}

/// The owner's card, record-key attestation and checkpoint descriptor for a full replica.
/// The host and recipient separately enforce replication permission.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FamilyCard {
    pub version: u16,
    pub card: Card,
    /// The owner's attestation of the key its records are signed with.
    pub records: DerivedKeyAttestation,
    pub checkpoint: FamilyCheckpointDescriptor,
}

impl FamilyCard {
    /// The version this build writes and reads. Version 1 named the record
    /// key by a contact, which device carriers replaced (D94).
    pub const VERSION: u16 = 2;

    /// Check the card against the guest's invitation and return the pinned
    /// record key: the owner attested it under `record_salt`, and it names
    /// this session.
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

/// The guest's dial: reach the card's holder from its ticket, check it is the
/// owner, and open an admitted stream with the invitation's hello.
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
