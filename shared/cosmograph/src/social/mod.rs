use crate::schema::*;
use serde::{Deserialize, Serialize};

mod answer;
mod asks;
mod companions;
mod deed;
pub mod ladder;
mod settlement;
mod terms;
pub mod willing;

pub use answer::{Premise, Response, Ruling, RulingKind, Standing, Verdict, cited_deeds};
pub use asks::standing_in;
pub use companions::{AgreementLife, CompanionPolicy, CompanionProof, CompanionRule, Direction, Range, StandingRule};
pub use deed::{
    AGREEMENT_ENDED, AGREEMENT_FORMED, Deed, DeedKind, DeedRule, OFFER_ACCEPTED, OFFER_COUNTERED,
    OFFER_REFUSED, PERFORMED, RECORDED, RENEGOTIATED, Vocabulary, processes, vocabulary,
};
pub use settlement::{DailyRound, TENANT};
pub use terms::{
    Agreement, AgreementChange, AgreementEvent, AgreementState, CAUTION, Confidence, EndReason,
    Offer, Terms, Work, caution_of, craft_name, grade_of,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Social {
    Deed { doer: Id, toward: Option<Id>, kind: DeedKind },
    Consider(Offer),
    Form(Offer),
    Exercise { agreement: Id, work: Work },
    Renegotiate { agreement: Id, by: Id, terms: Terms },
    End { agreement: Id, by: Id, why: EndReason },
    OfferHome { offer: Offer, dwelling: Id },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    Deed(Key),
    Response(Response),
    Ruling(Ruling),
}

impl crate::simulation::Simulation {
    pub(crate) fn social(&mut self, act: &Social) -> crate::Result<Answer> {
        Ok(match act {
            Social::Deed { doer, toward, kind } => Answer::Deed(self.record_deed(*doer, *toward, kind)?),
            Social::Consider(offer) => Answer::Response(self.weigh_offer(offer)?),
            Social::Form(offer) => Answer::Ruling(self.form(offer)?),
            Social::Exercise { agreement, work } => Answer::Ruling(self.exercise(*agreement, work)?),
            Social::Renegotiate { agreement, by, terms } => {
                Answer::Ruling(self.propose_change(*agreement, *by, *terms)?)
            },
            Social::End { agreement, by, why } => Answer::Ruling(self.end(*agreement, *by, *why)?),
            Social::OfferHome { offer, dwelling } => Answer::Ruling(self.offer_home(offer, *dwelling)?),
        })
    }
}
