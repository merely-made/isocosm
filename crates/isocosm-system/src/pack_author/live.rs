//! One explicit, one-use offer of a bounded part of the current draft.
//! JSONL clients drive this with poll and confirm. Local commands remain
//! available; changing the source withdraws its offer.
use super::{Edit, Proposal, Session, SourceStamp, edit_error};
use domain_store::live::{Command, Decision, Edits, Material, Owner, Request, TextEdit};
use ostiary::declaration::{AppDeclaration, NamePattern};
use serde_json::{Value, json};
use std::{ops::Range, sync::Arc};

#[derive(Default)]
pub(super) struct Offers {
    serial: u64,
    current: Option<Offer>,
}

struct Offer {
    owner: Owner,
    grant: Grant,
    pending: Option<Pending>,
    reader: Option<(String, String)>,
    approved: Option<Proposal>,
}

struct Pending {
    request: Request,
    prompt: Value,
    proposal: Option<Proposal>,
}

pub(super) struct Grant {
    source: SourceStamp,
    range: Range<usize>,
}

impl Grant {
    pub(super) fn new(session: &Session, range: Range<usize>) -> Result<Self, String> {
        if range.is_empty() || session.current.text.get(range.clone()).is_none() {
            return Err("Select a nonempty UTF-8 range of the current draft.".into());
        }
        Ok(Self {
            source: session.source_stamp(),
            range,
        })
    }

    fn window<'a>(&self, session: &'a Session) -> Result<&'a str, String> {
        if self.source != session.source_stamp() {
            return Err("The shared pack draft changed.".into());
        }
        session
            .current
            .text
            .get(self.range.clone())
            .ok_or("The selection disappeared.".into())
    }

    pub(super) fn lower(&self, session: &Session, changes: &Edits) -> Result<Proposal, String> {
        let Edits::Text(changes) = changes else {
            return Err("A pack author accepts text edits only.".into());
        };
        let source = self.window(session)?;
        let point = |window: u32, offset: u64| -> Result<usize, String> {
            let offset = usize::try_from(offset).map_err(|_| "Offset too large.")?;
            if window != 0 || !source.is_char_boundary(offset) {
                return Err("Edit outside the shared UTF-8 window.".into());
            }
            Ok(offset)
        };
        let mut edits = Vec::new();
        let edit = |start, end, text| Edit {
            start: self.range.start + start,
            end: self.range.start + end,
            text,
        };
        let mut bytes: usize = 0;
        for change in changes {
            match change {
                TextEdit::Replace {
                    window,
                    start,
                    end,
                    value,
                } => {
                    edits.push(edit(
                        point(*window, *start)?,
                        point(*window, *end)?,
                        value.clone(),
                    ));
                },
                TextEdit::Copy {
                    window,
                    start,
                    end,
                    to_window,
                    offset,
                }
                | TextEdit::Move {
                    window,
                    start,
                    end,
                    to_window,
                    offset,
                } => {
                    let start = point(*window, *start)?;
                    let end = point(*window, *end)?;
                    let to = point(*to_window, *offset)?;
                    let text = source
                        .get(start..end)
                        .filter(|s| !s.is_empty())
                        .ok_or("Expected nonempty source text.")?;
                    if matches!(change, TextEdit::Move { .. }) {
                        if (start..=end).contains(&to) {
                            return Err("A move must leave its source.".into());
                        }
                        edits.push(edit(start, end, String::new()));
                    }
                    // A compact list of copies can expand far past its
                    // transport budget. Bound materialization before cloning.
                    bytes = bytes
                        .checked_add(text.len())
                        .ok_or("Too many copied bytes.")?;
                    if bytes > 1024 * 1024 {
                        return Err("Copy exceeds the live message budget.".into());
                    }
                    edits.push(edit(to, to, text.to_owned()));
                },
            }
        }
        let proposal = Proposal::prepare(self.source.clone(), &session.current.text, edits)
            .map_err(edit_error)?;
        if proposal.preview() == session.current.text.as_ref() {
            return Err("The proposed edit does not change this draft.".into());
        }
        super::syntax::preflight(proposal.preview(), session.format)?;
        Ok(proposal)
    }
}

impl Offers {
    pub(super) fn share(
        &mut self,
        session: &Session,
        base: u64,
        range: Range<usize>,
        label: String,
    ) -> Result<Value, String> {
        session.check_base(base)?;
        if self.current.is_some() {
            return Err("Stop sharing the previous draft first.".into());
        }
        let grant = Grant::new(session, range)?;
        let material = Material::Text(vec![grant.window(session)?.to_owned()]);
        let owner = Owner::share(
            domain_store::Resident::configured().endpoint,
            "isocosm",
            AppDeclaration {
                routes: vec![NamePattern::exact("reservoir")],
                ..Default::default()
            },
            label.clone(),
            material,
            Arc::new(|| {}),
        )?;
        let announced = json!({"offering":label,"base":base,"selection":grant.range});
        self.current = Some(Offer {
            owner,
            grant,
            pending: None,
            reader: None,
            approved: None,
        });
        Ok(announced)
    }

    pub(super) fn expire_if_changed(&mut self, session: &Session) {
        if self
            .current
            .as_ref()
            .is_some_and(|o| o.grant.source != session.source_stamp())
        {
            self.close(Decision::Stale);
        }
    }

    fn close(&mut self, reason: Decision) {
        if let Some(pending) = self.current.take().and_then(|o| o.pending) {
            pending.request.reply(reason);
        }
    }

    pub(super) fn stop(&mut self) -> Value {
        self.close(Decision::Refused("Offer withdrawn.".into()));
        json!({"sharing":false})
    }

    pub(super) fn confirm(
        &mut self,
        session: &Session,
        request: u64,
        allow: bool,
    ) -> Result<Value, String> {
        self.expire_if_changed(session);
        let owner = self.current.as_mut().ok_or("No active offer.")?;
        if request != self.serial {
            return Err("That request is no longer current.".into());
        }
        let pending = owner.pending.take().ok_or("No pending request.")?;
        if !pending.request.is_live() {
            self.current = None;
            return Err("The live request expired.".into());
        }
        if allow {
            if let Some(proposal) = pending.proposal {
                owner.approved = Some(proposal);
            } else {
                owner.reader = Some((pending.request.caller.clone(), pending.request.tool.clone()));
            }
            pending.request.reply(Decision::Yes);
        } else {
            pending
                .request
                .reply(Decision::Refused("Declined by the pack author.".into()));
            self.current = None;
        }
        Ok(json!({"request":request,"accepted":allow}))
    }

    /// The JSONL caller polls again after each acknowledgement. A repeated
    /// poll of an unanswered request returns exactly the same challenge.
    pub(super) fn poll(&mut self, session: &mut Session) -> Result<Value, String> {
        self.expire_if_changed(session);
        let Some(owner) = &mut self.current else {
            return Ok(json!({"sharing":false}));
        };
        if let Some(pending) = &owner.pending {
            if pending.request.is_live() {
                return Ok(pending.prompt.clone());
            }
            self.current = None;
            return Ok(json!({"closed":"The live request expired."}));
        }
        let Some(request) = owner.owner.poll() else {
            return Ok(json!({"waiting":true}));
        };
        if let Command::Closed(message) = &request.command {
            self.current = None;
            return Ok(json!({"closed":message}));
        }
        if let Err(error) = owner.admit(&request) {
            request.reply(Decision::Refused(error.clone()));
            self.current = None;
            return Err(error);
        }
        match &request.command {
            Command::Read | Command::Review(_) => {
                let proposal = if let Command::Review(changes) = &request.command {
                    match owner.grant.lower(session, changes) {
                        Ok(proposal) => Some(proposal),
                        Err(error) => {
                            request.reply(Decision::Refused(error.clone()));
                            self.current = None;
                            return Err(error);
                        },
                    }
                } else {
                    None
                };
                self.serial = self
                    .serial
                    .checked_add(1)
                    .ok_or("Request numbers exhausted.")?;
                let prompt = json!({"request":self.serial,"caller":request.caller,"tool":request.tool,
                    "command":request.command,"base":owner.grant.source.revision,
                    "selection":owner.grant.range,"source":owner.grant.window(session)?,
                    "edits":proposal.as_ref().map(Proposal::edits)});
                owner.pending = Some(Pending {
                    request,
                    prompt: prompt.clone(),
                    proposal,
                });
                Ok(prompt)
            },
            Command::Check | Command::Apply => {
                let proposal = owner.approved.as_ref().ok_or("Review the edit first.")?;
                if proposal
                    .application(&session.source_stamp(), &session.current.text)
                    .is_err()
                {
                    request.reply(Decision::Stale);
                    self.current = None;
                    return Err("The reviewed draft changed.".into());
                }
                if matches!(request.command, Command::Check) {
                    request.reply(Decision::Yes);
                    return Ok(json!({"checked":true}));
                }
                let proposal = owner.approved.take().expect("checked reviewed proposal");
                if !request.is_live() {
                    self.current = None;
                    return Err("The handoff expired before application.".into());
                }
                let result = session.apply_reviewed(proposal, "handoff");
                request.reply(match &result {
                    Ok(_) => Decision::Applied,
                    Err(error) => Decision::Refused(error.clone()),
                });
                self.current = None;
                Ok(json!({"receipt":result?,"saved":false}))
            },
            Command::Closed(_) => unreachable!(),
        }
    }
}

impl Offer {
    fn admit(&self, request: &Request) -> Result<(), String> {
        let expected = match request.command {
            Command::Read => self.reader.is_none(),
            Command::Review(_) => self.reader.is_some() && self.approved.is_none(),
            Command::Check | Command::Apply => self.approved.is_some(),
            Command::Closed(_) => false,
        };
        if !expected
            || self
                .reader
                .as_ref()
                .is_some_and(|(app, tool)| app != &request.caller || tool != &request.tool)
        {
            return Err("This command does not match the confirmed handoff.".into());
        }
        Ok(())
    }
}
