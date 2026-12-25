use super::GameBindings;
use cosmograph::{Session, schema::Id};
use cosmograph_overlay::{OrdinaryAccess, Seat};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const KIND: &str = "vtt:seat";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seats {
    pub gms: BTreeSet<Id>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub claims: BTreeMap<Id, Claim>,
    pub revision: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub edits: BTreeMap<Id, Vec<super::edit_rights::EditRight>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<Id, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<Id>,
}

pub const NAME_LIMIT: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub consenters: BTreeSet<Id>,
    pub yeses: BTreeSet<Id>,
    pub seats_revision: u64,
    pub roster_revision: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeatInput {
    pub kind: String,
    pub version: u32,
    pub expected_revision: u64,
    pub action: SeatAction,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeatAction {
    Configure,
    Claim,
    Withdraw,
    Consent { claimant: Id },
    Release,
    GrantEdit { to: Id, right: super::edit_rights::EditRight },
    RevokeEdits { from: Id },
    GrantGm { to: Id },
    RevokeGm { from: Id },
    Name { of: Id, name: String },
}

impl SeatInput {
    pub fn new(expected_revision: u64, action: SeatAction) -> Self {
        Self { kind: KIND.into(), version: 1, expected_revision, action }
    }
}

impl Seats {
    pub fn holds_gm(&self, participant: Id) -> bool { self.gms.contains(&participant) }

    pub fn current(&self, claim: &Claim, roster_revision: u64) -> bool {
        claim.seats_revision == self.revision && claim.roster_revision == roster_revision
    }

    pub fn validate(&self, session: &Session) -> Result<(), String> {
        let native = |id: &Id| session.sim.state().population.get(*id).is_some_and(cosmograph::directing::is_participant);
        if !self.gms.iter().all(native) || !self.claims.keys().all(native) || !self.edits.keys().all(native)
            || !self.names.keys().all(native) || !self.owner.iter().all(native) {
            return Err("saved seats name no actual native participant".into());
        }
        if self.claims.iter().any(|(claimant, claim)| self.gms.contains(claimant)
            || !claim.yeses.is_subset(&claim.consenters) || claim.consenters.contains(claimant)) {
            return Err("saved GM claim is held, self-consented or has a stray yes".into());
        }
        if !self.names.values().all(|name| is_name(name)) {
            return Err("a saved player name is empty, untrimmed or too long".into());
        }
        Ok(())
    }
}

pub fn require_held(game: &[u8], access: OrdinaryAccess) -> Result<(), String> {
    if access.seat != Seat::Dm { return Ok(()); }
    match GameBindings::decode(game)?.seats() {
        Some(seats) if !seats.holds_gm(access.participant.0) => Err("this participant holds no GM grant".into()),
        _ => Ok(()),
    }
}

pub(super) fn submit(session: &Session, game: Vec<u8>, access: OrdinaryAccess, input: &SeatInput)
    -> Result<(String, Vec<u8>), String> {
    super::movement::current_access(session, access)?;
    if input.kind != KIND || input.version != 1 { return Err("seat input has another kind or version".into()); }
    let mut bindings = GameBindings::decode(&game)?;
    bindings.validate(session)?;
    let me = access.participant.0;
    let roster_revision = bindings.roster_revision();
    let players = bindings.shared_players().cloned().unwrap_or_default();
    let Some(mut seats) = bindings.seats().cloned() else {
        if input.action != SeatAction::Configure || access.seat != Seat::Dm || input.expected_revision != 0 {
            return Err("this table keeps no seats yet; its DM window configures them first".into());
        }
        bindings.record_seats(Seats { gms: BTreeSet::from([me]), claims: BTreeMap::new(), revision: 1,
            edits: BTreeMap::new(), names: BTreeMap::new(), owner: Some(me) });
        bindings.validate(session)?;
        return Ok(("seats configured; this participant holds the GM grant".into(), bindings.encode()?));
    };
    if input.expected_revision != seats.revision { return Err("seat input names a stale grant revision".into()); }
    let note = match &input.action {
        SeatAction::Configure => return Err("this table already keeps seats".into()),
        SeatAction::Claim => {
            if seats.holds_gm(me) { return Err("this participant already holds the GM grant".into()); }
            let consenters: BTreeSet<Id> = if seats.gms.is_empty() { &players - &BTreeSet::from([me]) }
                else { seats.gms.clone() };
            if consenters.is_empty() {
                grant(&mut seats, me);
                "GM grant taken: no one seated or bound to ask".to_string()
            } else {
                seats.claims.insert(me, Claim { consenters, yeses: BTreeSet::new(),
                    seats_revision: seats.revision, roster_revision });
                "GM claim opened; it waits for each yes".to_string()
            }
        },
        SeatAction::Withdraw => {
            seats.claims.remove(&me).ok_or("this participant has no open GM claim")?;
            "GM claim withdrawn".to_string()
        },
        SeatAction::Consent { claimant } => {
            let current = seats.claims.get(claimant).is_some_and(|claim| seats.current(claim, roster_revision));
            let claim = seats.claims.get_mut(claimant).ok_or("no open GM claim by that participant")?;
            if !current { return Err("that GM claim is stale: the grants or roster changed since it was made".into()); }
            if !claim.consenters.contains(&me) { return Err("this participant's yes is not one this claim needs".into()); }
            let wanted = if claim.consenters == seats.gms { Seat::Dm } else { Seat::Player };
            if access.seat != wanted { return Err("give this yes from the seat the claim asks".into()); }
            claim.yeses.insert(me);
            if claim.yeses == claim.consenters {
                grant(&mut seats, *claimant);
                "GM claim granted".to_string()
            } else { "yes recorded on the GM claim".to_string() }
        },
        SeatAction::GrantEdit { to, right } => {
            if access.seat != Seat::Dm || !seats.holds_gm(me) {
                return Err("only a GM window grants edit rights".into());
            }
            if seats.holds_gm(*to) || !players.contains(to) {
                return Err("edit rights go to a bound player without the GM grant".into());
            }
            seats.edits.entry(*to).or_default().push(right.clone());
            seats.revision = seats.revision.checked_add(1).ok_or("seat revision overflow")?;
            "edit right granted".to_string()
        },
        SeatAction::RevokeEdits { from } => {
            if access.seat != Seat::Dm || !seats.holds_gm(me) {
                return Err("only a GM window takes back edit rights".into());
            }
            seats.edits.remove(from).ok_or("that participant holds no granted edit right")?;
            seats.revision = seats.revision.checked_add(1).ok_or("seat revision overflow")?;
            "edit rights taken back".to_string()
        },
        SeatAction::GrantGm { to } => {
            if access.seat != Seat::Dm || !seats.holds_gm(me) {
                return Err("only a GM window shares the GM grant".into());
            }
            if !players.contains(to) || seats.holds_gm(*to) {
                return Err("the GM grant goes to a bound player who does not hold it".into());
            }
            if seats.owner.is_none() && seats.gms.len() == 1 {
                seats.owner = Some(me);
            }
            seats.edits.remove(to);
            grant(&mut seats, *to);
            "GM grant shared".to_string()
        },
        SeatAction::RevokeGm { from } => {
            if access.seat != Seat::Dm || !seats.holds_gm(me) {
                return Err("only a GM window takes back the GM grant".into());
            }
            if seats.owner == Some(*from) {
                return Err("whoever founded this table keeps their GM grant until they release it".into());
            }
            if *from == me || !seats.gms.remove(from) {
                return Err("the GM grant is taken back from another GM".into());
            }
            seats.revision = seats.revision.checked_add(1).ok_or("seat revision overflow")?;
            "GM grant taken back".to_string()
        },
        SeatAction::Name { of, name } => {
            if *of != me && (access.seat != Seat::Dm || !seats.holds_gm(me)) {
                return Err("only a GM window names another player".into());
            }
            let name = name.trim();
            if !is_name(name) {
                return Err("a name is one to forty characters".into());
            }
            seats.names.insert(*of, name.to_owned());
            "name recorded".to_string()
        },
        SeatAction::Release => {
            if access.seat != Seat::Dm || !seats.gms.remove(&me) {
                return Err("only a GM window releases its own GM grant".into());
            }
            seats.revision = seats.revision.checked_add(1).ok_or("seat revision overflow")?;
            "GM grant released".to_string()
        },
    };
    bindings.record_seats(seats);
    bindings.validate(session)?;
    Ok((note, bindings.encode()?))
}

fn is_name(name: &str) -> bool {
    !name.is_empty() && name == name.trim() && name.chars().count() <= NAME_LIMIT
        && !name.chars().any(char::is_control)
}

fn grant(seats: &mut Seats, claimant: Id) {
    seats.claims.remove(&claimant);
    seats.gms.insert(claimant);
    seats.revision = seats.revision.saturating_add(1);
}
