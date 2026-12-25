use super::*;
use super::invite::TERMS;
use cosmograph_overlay::{EntityHandle, OrdinaryAccess};
use graphshell_host::invitation::{Invitation, Signer};
use isocosm_native::native::{
    GameBindings, Hand, SeatAction, SeatInput, bind_shared_player, submit_game_access,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Friend {
    pub participant: cosmograph::schema::Id,
    pub peer: [u8; 32],
    pub name: Option<String>,
    pub gm: bool,
    pub builds: bool,
    pub expires: u64,
}

const NOT_A_GM: &str = "Only a GM can do that. Claim a GM seat first.";

fn gm_access(session: &Session, participant: cosmograph::schema::Id) -> Result<OrdinaryAccess, String> {
    let subject = session.sim.observer(participant, None)?;
    Ok(OrdinaryAccess {
        participant: ParticipantHandle(participant),
        seat: Seat::Dm,
        subject: subject.map(EntityHandle),
    })
}

fn submit(
    session: &mut Session,
    game: Vec<u8>,
    actor: cosmograph::schema::Id,
    input: &impl Serialize,
) -> Result<Vec<u8>, String> {
    let access = gm_access(session, actor)?;
    let bytes = serde_json::to_vec(input).map_err(|error| error.to_string())?;
    Ok(submit_game_access(session, game, &bytes, access)?.1)
}

fn seat(
    session: &mut Session,
    game: Vec<u8>,
    host: cosmograph::schema::Id,
    me: cosmograph::schema::Id,
    action: SeatAction,
) -> Result<Vec<u8>, String> {
    let mut game = game;
    let mut bindings = GameBindings::decode(&game)?;
    if bindings.seats().is_none() && me == host {
        game = submit(session, game, me, &SeatInput::new(0, SeatAction::Configure))?;
        bindings = GameBindings::decode(&game)?;
    }
    let seats = bindings.seats().filter(|seats| seats.holds_gm(me)).ok_or(NOT_A_GM)?;
    submit(session, game, me, &SeatInput::new(seats.revision, action))
}

pub(super) fn join_roster(
    session: &mut Session,
    sections: &mut BTreeMap<String, Vec<u8>>,
    participant: cosmograph::schema::Id,
) -> Result<(), String> {
    let game = sections.get(VTT_SECTION).cloned().ok_or("missing native VTT section")?;
    let game = bind_shared_player(session, game, participant, true)?;
    sections.insert(VTT_SECTION.to_owned(), game);
    Ok(())
}

impl FamilyTable {
    fn change_game(
        &mut self,
        change: impl FnOnce(&mut Session, Vec<u8>, cosmograph::schema::Id, cosmograph::schema::Id) -> Result<Vec<u8>, String>,
    ) -> Result<(), String> {
        self.host.ensure_confirmed()?;
        if !self.local_seat_live() {
            return Err(NOT_A_GM.into());
        }
        let (host, me) = (self.access.host_participant, self.local_seat.0);
        let before = self.host.world().cut()?;
        self.host.world().product_sections(before, |session, sections| {
            let game = sections.get(VTT_SECTION).cloned().ok_or("missing native VTT section")?;
            let mut next = sections.clone();
            next.insert(VTT_SECTION.to_owned(), change(session, game, host, me)?);
            Ok(((), next))
        })?;
        if let Some(wake) = &self.publication_wake {
            wake();
        }
        Ok(())
    }

    pub(crate) fn runs_seats(&self) -> Result<bool, String> {
        if !self.local_seat_live() {
            return Ok(false);
        }
        let me = self.local_seat.0;
        let game = GameBindings::decode(&self.vtt_section()?)?;
        Ok(match game.seats() {
            Some(seats) => seats.holds_gm(me),
            None => me == self.access.host_participant,
        })
    }

    fn invitation_of(&self, participant: cosmograph::schema::Id) -> Result<&Invitation, String> {
        self.access
            .invitations
            .iter()
            .find(|invitation| {
                self.participant_for_peer(invitation.guest.peer()) == Some(participant)
            })
            .ok_or_else(|| "that friend is no longer at the table".into())
    }

    pub(crate) fn shared_by(&self) -> Option<[u8; 32]> {
        self.sequencer
            .or_else(|| self.access.invitations.first().map(|invitation| invitation.owner.root()))
    }

    pub(crate) fn friends(&self) -> Result<Vec<Friend>, String> {
        let access = &self.access;
        self.host.read(|session, sections| {
            let game = sections.get(VTT_SECTION).ok_or("missing native VTT section")?;
            let game = GameBindings::decode(game)?;
            Ok(access
                .invitations
                .iter()
                .filter_map(|invitation| {
                    let peer = invitation.guest.peer();
                    let participant = access.peers.iter().find(|p| p.endpoint == peer)?.participant;
                    let seats = game.seats();
                    let gm = seats.is_some_and(|seats| seats.holds_gm(participant));
                    let hand = Hand::of(session, &game, participant, false, true);
                    Some(Friend {
                        participant,
                        peer,
                        name: seats.and_then(|seats| seats.names.get(&participant).cloned()),
                        gm,
                        builds: hand.rights.iter().any(|right| right.ops.fill || right.ops.carve),
                        expires: invitation.grant.certificate.expires_at_ms.unwrap_or_default(),
                    })
                })
                .collect())
        })?
    }

    pub(crate) fn friend_invitation(&self, participant: cosmograph::schema::Id) -> Result<Invitation, String> {
        self.invitation_of(participant).cloned()
    }

    pub(crate) fn name_player(&mut self, participant: cosmograph::schema::Id, name: &str) -> Result<(), String> {
        let action = SeatAction::Name { of: participant, name: name.to_owned() };
        self.change_game(|session, game, host, me| seat(session, game, host, me, action))
    }

    pub(crate) fn player_name(&self, participant: cosmograph::schema::Id) -> Result<Option<String>, String> {
        let game = self.vtt_section()?;
        Ok(GameBindings::decode(&game)?
            .seats()
            .and_then(|seats| seats.names.get(&participant).cloned()))
    }

    pub(crate) fn set_co_gm(&mut self, participant: cosmograph::schema::Id, gm: bool) -> Result<(), String> {
        self.invitation_of(participant)?;
        let action = if gm {
            SeatAction::GrantGm { to: participant }
        } else {
            SeatAction::RevokeGm { from: participant }
        };
        self.change_game(|session, game, host, me| {
            let game = if gm { bind_shared_player(session, game, participant, true)? } else { game };
            seat(session, game, host, me, action)
        })
    }

    pub(crate) fn renew_friend(
        &mut self,
        signer: &dyn Signer,
        participant: cosmograph::schema::Id,
        now: u64,
        expires: u64,
    ) -> Result<Invitation, String> {
        let guest = self.invitation_of(participant)?.guest.clone();
        let renewed = Invitation::issue(signer, &TERMS, self.invitation_session(), guest, false, now, expires)?;
        let mut access = self.access.clone();
        let slot = access
            .invitations
            .iter_mut()
            .find(|invitation| invitation.guest.peer() == renewed.guest.peer())
            .ok_or("that friend is no longer at the table")?;
        *slot = renewed.clone();
        self.save_access(access, |_, _| Ok(()))?;
        Ok(renewed)
    }

    pub(crate) fn remove_friend(&mut self, participant: cosmograph::schema::Id) -> Result<[u8; 32], String> {
        let peer = self.invitation_of(participant)?.guest.peer();
        let mut access = self.access.clone();
        access.invitations.retain(|invitation| invitation.guest.peer() != peer);
        let (host, me) = (access.host_participant, self.local_seat.0);
        let live = self.local_seat_live();
        self.save_access(access, |session, sections| {
            let mut game = sections.get(VTT_SECTION).cloned().ok_or("missing native VTT section")?;
            let held = GameBindings::decode(&game)?.seats().cloned();
            let gm = held.as_ref().is_some_and(|seats| seats.holds_gm(participant));
            let edits = held.is_some_and(|seats| seats.edits.contains_key(&participant));
            if (gm || edits) && !live {
                return Err(NOT_A_GM.into());
            }
            if gm {
                game = seat(session, game, host, me, SeatAction::RevokeGm { from: participant })?;
            }
            if edits {
                game = seat(session, game, host, me, SeatAction::RevokeEdits { from: participant })?;
            }
            game = bind_shared_player(session, game, participant, false)?;
            game = isocosm_native::native::handoff::put_all_down(session, game, participant)?;
            sections.insert(VTT_SECTION.to_owned(), game);
            Ok(())
        })?;
        self.peer_endpoints.remove(&peer);
        Ok(peer)
    }

    pub(crate) fn invitation_ran_out(&self, peer: [u8; 32], now: u64) -> bool {
        self.access.invitations.iter().any(|invitation| {
            invitation.guest.peer() == peer
                && invitation.guest_access(peer, false, false, now).is_err()
        })
    }

    pub(crate) fn invited(&self, peer: [u8; 32]) -> bool {
        self.access.invitations.iter().any(|invitation| invitation.guest.peer() == peer)
    }

    fn save_access(
        &mut self,
        access: TableAccess,
        change: impl FnOnce(&mut Session, &mut BTreeMap<String, Vec<u8>>) -> Result<(), String>,
    ) -> Result<(), String> {
        self.host.ensure_confirmed()?;
        let before = self.host.world().cut()?;
        self.host.world().product_sections(before, |session, sections| {
            let mut next = sections.clone();
            change(session, &mut next)?;
            next.insert(
                ACCESS_SECTION.to_owned(),
                serde_json::to_vec(&access).map_err(|error| error.to_string())?,
            );
            Ok(((), next))
        })?;
        self.access = access;
        if let Some(wake) = &self.publication_wake {
            wake();
        }
        Ok(())
    }
}
