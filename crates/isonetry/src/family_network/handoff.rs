//! Signed sequencing-role transfers (cases 1325 and 1326). The signed route
//! can redirect an admitted client; it is not itself an invitation to play,
//! a replica voucher, or authorization to access a private save.

use chirograph::ContentHash;
use graphshell_native::invitation::{Card, Contact, Invitation, InvitationTerms, Signer};
use insigne::delegation::{
    CapabilityScope, DelegationCertificate, DelegationParent, SignedDelegationCertificate,
};
use serde::{Deserialize, Serialize};

use super::FamilyRecordAccess;
use crate::family::{FamilyHost, FamilyLedgerLimits, FamilyLimits, FamilyReplica, SessionId};

const FORMAT: u16 = 1;

/// Accepted record (not the live projection's local render revision).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandoffHead {
    pub sequence: u64,
    pub digest: String,
}

/// The one body signed by the previous lease holder and presented both on
/// the admitted stream and in the handoff folder. A successor's Card names
/// its own contact and transport, while the original seat invitation still
/// names the campaign's grant issuer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandoffRoute {
    format: u16,
    pub head: HandoffHead,
    pub previous: Option<ContentHash>,
    pub successor: Card,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedHandoff {
    pub route: HandoffRoute,
    pub signature: SignedDelegationCertificate,
}

/// Explicit willingness from the named replica's already-bound window. It
/// grants neither an invitation nor write authority; the current host must
/// independently select it and verify the replica has its own live grant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandoffRequest {
    pub candidate: Card,
    signature: SignedDelegationCertificate,
}

impl HandoffRequest {
    pub fn issue(
        signer: &dyn Signer,
        terms: &InvitationTerms,
        candidate: Card,
        now_ms: u64,
        expires_at_ms: u64,
    ) -> Result<Self, String> {
        if !Contact::create(signer, terms)?.same_party(&candidate.owner) || now_ms >= expires_at_ms
        {
            return Err("only the candidate's live named carrier can opt into handoff".into());
        }
        candidate_peer(terms, &candidate)?;
        let root = candidate.owner.root();
        let (scope, nonce) = request_commitment(terms, &candidate)?;
        let signature = signer.certificate(DelegationCertificate::new(
            DelegationParent::Root(root),
            root,
            root,
            scope,
            now_ms,
            now_ms,
            Some(expires_at_ms),
            0,
            nonce,
        ))?;
        Ok(Self {
            candidate,
            signature,
        })
    }

    pub fn check(
        &self,
        terms: &InvitationTerms,
        session: uuid::Uuid,
        now_ms: u64,
    ) -> Result<(), String> {
        candidate_peer(terms, &self.candidate)?;
        let (scope, nonce) = request_commitment(terms, &self.candidate)?;
        let root = self.candidate.owner.root();
        let cert = &self.signature.certificate;
        self.signature
            .check()
            .map_err(|error| format!("invalid opt-in signature: {error:?}"))?;
        if self.candidate.session != session
            || cert.issuer != root
            || cert.subject != root
            || cert.parent != DelegationParent::Root(root)
            || cert.scope != scope
            || cert.nonce != nonce
            || cert.not_before_ms > now_ms
            || !cert.expires_at_ms.is_some_and(|end| end >= now_ms)
            || cert.remaining_delegation_depth != 0
        {
            return Err("the opt-in does not name this table and the willing replica".into());
        }
        Ok(())
    }
}

fn request_commitment(
    terms: &InvitationTerms,
    candidate: &Card,
) -> Result<(CapabilityScope, [u8; 32]), String> {
    let bytes = chirograph::wire::encode(candidate).map_err(|error| error.to_string())?;
    let digest = ContentHash::of(&bytes);
    Ok((
        CapabilityScope {
            domain: terms.domain.into(),
            resource: digest.0.to_vec(),
            path_prefix: format!("{}/accept-handoff", terms.path(candidate.session)),
            actions: ["accept-handoff".into()].into_iter().collect(),
        },
        digest.0,
    ))
}

impl SignedHandoff {
    /// The frozen host advertises its accepted route, not a merely prepared
    /// signature or a previous route from the active successor's ledger.
    pub fn frozen_route(host: &FamilyHost) -> Result<Option<Self>, String> {
        host.ensure_confirmed()?;
        host.frozen_handoff()?
            .map(|bytes| chirograph::wire::decode(&bytes).map_err(|error| error.to_string()))
            .transpose()
    }

    /// Sign a sequencing grant against the precise accepted head. Calling
    /// this prepares the transfer; the caller must persist its frozen state
    /// before advertising this card or handing over the record authority.
    pub fn issue(
        holder: &dyn Signer,
        terms: &InvitationTerms,
        predecessor: Option<&Self>,
        successor: Card,
        head: HandoffHead,
        now_ms: u64,
    ) -> Result<Self, String> {
        let issuer = holder.master_public_key().to_bytes();
        if let Some(previous) = predecessor {
            if previous.route.successor.owner.root() != issuer {
                return Err("only the current sequencer signs its successor".into());
            }
            if previous.route.successor.session != successor.session
                || previous.route.head.sequence >= head.sequence
            {
                return Err("the handoff does not advance the same accepted session".into());
            }
        }
        let route = HandoffRoute {
            format: FORMAT,
            head,
            previous: predecessor.map(Self::id).transpose()?,
            successor,
        };
        validate_route(terms, &route)?;
        let subject = route.successor.owner.root();
        let (scope, nonce) = commitment(terms, &route)?;
        let signature = holder.certificate(DelegationCertificate::new(
            DelegationParent::Root(issuer),
            issuer,
            subject,
            scope,
            now_ms,
            now_ms,
            None,
            0,
            nonce,
        ))?;
        Ok(Self { route, signature })
    }

    pub fn id(&self) -> Result<ContentHash, String> {
        chirograph::wire::encode(self)
            .map(|bytes| ContentHash::of(&bytes))
            .map_err(|error| error.to_string())
    }

    /// Commit the signed route on the current host and freeze its writer.
    /// `replica` must be its existing separately admitted record grant for
    /// this successor. Publishing a route cannot create or extend that grant.
    pub fn freeze_host(
        &self,
        terms: &InvitationTerms,
        host: &FamilyHost,
        holder: &Contact,
        previous: Option<&Self>,
        replica: FamilyRecordAccess,
        now_ms: u64,
    ) -> Result<(), String> {
        let (sequence, digest) = host.handoff_head();
        let head = HandoffHead { sequence, digest };
        self.check(terms, host.session(), holder, previous, Some(&head), now_ms)?;
        if !replica.permits(self.route.successor.owner.peer(), now_ms) {
            return Err("the named successor has no independent live replication grant".into());
        }
        let prior = previous.map(encode).transpose()?;
        if prior != host.kept_handoff()? {
            return Err("the handoff does not extend the host's accepted lease".into());
        }
        host.publish_handoff((head.sequence, &head.digest), encode(self)?)
    }

    /// Activate only on the named holder's carrier and on an independently
    /// verified replica of the ledger that accepted this signed transfer.
    /// Causing a record to be signed does not export any private state.
    pub fn take_host(
        &self,
        terms: &InvitationTerms,
        host: &FamilyHost,
        predecessor: &Contact,
        previous: Option<&Self>,
        successor: &dyn Signer,
        now_ms: u64,
    ) -> Result<(), String> {
        self.check(terms, host.session(), predecessor, previous, None, now_ms)?;
        if !Contact::create(successor, terms)?.same_party(&self.route.successor.owner) {
            return Err("only the named successor device can take the sequencing lease".into());
        }
        if host.sequence() <= self.route.head.sequence {
            return Err("the successor has not reached the accepted transfer record".into());
        }
        host.activate_verified_handoff(&encode(self)?)
    }

    /// Save the independently verified replica as the new holder's durable
    /// baseline. A cut that has not applied the transfer is not sufficient.
    pub fn save_successor(
        &self,
        terms: &InvitationTerms,
        path: &std::path::Path,
        replica: FamilyReplica,
        predecessor: &Contact,
        previous: Option<&Self>,
        successor: &dyn Signer,
        now_ms: u64,
    ) -> Result<FamilyHost, String> {
        self.check(
            terms,
            replica.session(),
            predecessor,
            previous,
            None,
            now_ms,
        )?;
        if !Contact::create(successor, terms)?.same_party(&self.route.successor.owner) {
            return Err("only the named successor device can save the sequencing baseline".into());
        }
        let signed = encode(self)?;
        let sequence = self
            .route
            .head
            .sequence
            .checked_add(1)
            .ok_or("family sequence overflow")?;
        let host = FamilyHost::save_successor_baseline(
            path,
            replica,
            sequence,
            &self.route.head.digest,
            &signed,
            FamilyLimits::default(),
            FamilyLedgerLimits::default(),
        )?;
        self.take_host(terms, &host, predecessor, previous, successor, now_ms)?;
        Ok(host)
    }

    /// Verify a card from the old connection or the handoff folder. A seat
    /// must still hold its original, live invitation; transfer alone gives no
    /// access. `known_head` is the previous accepted head when the caller has
    /// full records. Ordinary seats learn the cut from its authorized signer.
    pub fn check_seat(
        &self,
        terms: &InvitationTerms,
        known: Option<&Self>,
        invitation: &Invitation,
        carrier_key: [u8; 32],
        known_head: Option<&HandoffHead>,
        now_ms: u64,
    ) -> Result<(), String> {
        invitation.check(terms)?;
        invitation.guest_access(carrier_key, false, false, now_ms)?;
        if invitation.grant.certificate.not_before_ms > now_ms {
            return Err("the seat grant is not active yet".into());
        }
        let holder = known.map_or(&invitation.owner, |card| &card.route.successor.owner);
        self.check(
            terms,
            SessionId(*invitation.session.as_bytes()),
            holder,
            known,
            known_head,
            now_ms,
        )
    }

    pub fn check(
        &self,
        terms: &InvitationTerms,
        session: SessionId,
        holder: &Contact,
        previous: Option<&Self>,
        known_head: Option<&HandoffHead>,
        now_ms: u64,
    ) -> Result<(), String> {
        holder.check(terms)?;
        validate_route(terms, &self.route)?;
        if self.route.successor.session.as_bytes() != &session.0
            || self.route.previous != previous.map(Self::id).transpose()?
            || previous.is_some_and(|step| step.route.head.sequence >= self.route.head.sequence)
            || known_head.is_some_and(|head| head != &self.route.head)
        {
            return Err("the successor card names another accepted predecessor".into());
        }
        let cert = &self.signature.certificate;
        let (scope, nonce) = commitment(terms, &self.route)?;
        self.signature
            .check()
            .map_err(|error| format!("invalid handoff signature: {error:?}"))?;
        if cert.issuer != holder.root()
            || cert.parent != DelegationParent::Root(holder.root())
            || cert.subject != self.route.successor.owner.root()
            || cert.scope != scope
            || cert.nonce != nonce
            || cert.not_before_ms > now_ms
            || cert.expires_at_ms.is_some()
            || cert.remaining_delegation_depth != 0
        {
            return Err(
                "the handoff is not this holder's sequencing grant to this successor".into(),
            );
        }
        Ok(())
    }
}

fn validate_route(terms: &InvitationTerms, route: &HandoffRoute) -> Result<(), String> {
    candidate_peer(terms, &route.successor)?;
    if route.format != FORMAT
        || route.head.sequence == 0
        || ContentHash::from_hex(&route.head.digest).is_err()
    {
        return Err("the successor card has no supported accepted cut".into());
    }
    Ok(())
}

fn candidate_peer(terms: &InvitationTerms, card: &Card) -> Result<(), String> {
    card.owner.check(terms)?;
    let (peer, _) = transport::parse_ticket(&card.ticket).map_err(|error| error.to_string())?;
    if card.version != graphshell_native::invitation::VERSION
        || peer.to_bytes() != card.owner.peer()
    {
        return Err("the successor card names an unsupported version or another carrier".into());
    }
    Ok(())
}

fn commitment(
    terms: &InvitationTerms,
    route: &HandoffRoute,
) -> Result<(CapabilityScope, [u8; 32]), String> {
    let bytes = chirograph::wire::encode(route).map_err(|error| error.to_string())?;
    let digest = ContentHash::of(&bytes);
    Ok((
        CapabilityScope {
            domain: terms.domain.into(),
            resource: digest.0.to_vec(),
            path_prefix: format!("{}/sequencer", terms.path(route.successor.session)),
            actions: ["sequence".into()].into_iter().collect(),
        },
        digest.0,
    ))
}

fn encode(handoff: &SignedHandoff) -> Result<Vec<u8>, String> {
    chirograph::wire::encode(handoff).map_err(|error| error.to_string())
}
