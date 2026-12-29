use super::*;
use mere_source_edit::authoring::{Outcome, Owner, Rejection, TextRequest};

const PACK: &str = "isocosm.pack";

// Operation labels on receipts come from the CLI dispatch, never the payload.
struct PackOwner<'a> {
    session: &'a mut Session,
    operation: &'static str,
}

impl Session {
    pub(super) fn apply_reviewed(
        &mut self,
        proposal: Proposal,
        operation: &'static str,
    ) -> Result<Receipt, String> {
        let id = format!("{}:{}:{operation}", self.instance, proposal.base().revision);
        let request = TextRequest::text(id, "pack-author", PACK, proposal);
        match (PackOwner {
            session: self,
            operation,
        })
        .submit(&request)
        {
            Outcome::Applied(receipt) => Ok(receipt),
            Outcome::Stale => Err(edit_error(EditError::StaleRevision)),
            Outcome::Refused(reason) => Err(reason),
            _ => Err("pack owner did not confirm publication".into()),
        }
    }
}

impl Owner<TextRequest> for PackOwner<'_> {
    type Receipt = Receipt;
    type Failure = String;

    fn check(&self, request: &TextRequest) -> Result<(), Rejection<String>> {
        request.check_text(
            PACK,
            &self.session.source_stamp(),
            &self.session.current.text,
        )
    }

    fn submit(&mut self, request: &TextRequest) -> Outcome<Receipt, String> {
        if let Err(rejection) = self.check(request) {
            return rejection.into();
        }
        let session = &mut self.session;
        let result = request
            .operations
            .application(&session.source_stamp(), &session.current.text)
            .map_err(edit_error)
            .and_then(|application| session.publish(application, self.operation));
        match result {
            Ok(receipt) => Outcome::Applied(receipt),
            Err(reason) => Outcome::Refused(reason),
        }
    }
}
