use eponym_play::identity::{SubjectId, Tick};
use cosmograph::schema::Id as AgreementId;
use cosmograph::social::{Response, RulingKind, Terms, Verdict, Work};

use crate::society::{SocialError, Society};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part {
    Scout { under: AgreementId },
    Healer { under: AgreementId },
}

impl Part {
    pub fn under(&self) -> AgreementId {
        match self {
            Self::Scout { under } | Self::Healer { under } => *under,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pact {
    pub under: AgreementId,
    pub successor: SubjectId,
}

#[derive(Clone, Debug)]
pub struct Departure {
    pub answers: Vec<Response>,
    pub parts: Vec<(SubjectId, Part)>,
    pub outing: Option<AgreementId>,
}

pub fn negotiate_scout(
    society: &mut Society,
    asked_by: SubjectId,
    asked_of: SubjectId,
    work: Work,
    terms: Terms,
    at: Tick,
) -> Result<(Response, Option<Part>), SocialError> {
    let offer = society.offer(asked_by, asked_of, work, terms);
    let answer = society.consider(&offer, at)?;
    if answer.verdict != Verdict::Accept {
        return Ok((answer, None));
    }
    let ruling = society.form(&offer, at)?;
    let RulingKind::Formed(id) = ruling.kind else {
        return Ok((answer, None));
    };
    Ok((answer, Some(Part::Scout { under: id })))
}

pub fn healer_part(society: &Society, under: AgreementId, tend: &Work) -> Option<Part> {
    let agreement = society.agreement(under)?;
    (agreement.standing() && agreement.covers(tend)).then_some(Part::Healer { under })
}
