use super::*;

impl HostNet {
    pub(crate) fn attach_authoring(
        &mut self,
        options: Option<AuthoringOptions>,
        host: &FamilyHost,
        founded_here: bool,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(), String> {
        if let Some(options) = options {
            let overlay = self
                .transport
                .overlay()
                .ok_or("Campaign drafts need the internet or this network.")?;
            let mut port = self
                .runtime
                .block_on(options.attach(overlay, self.signer.clone()))?;
            self.runtime
                .block_on(port.confirm_pending_rule(host, founded_here))?;
            self.retain_authoring(port, wake);
        }
        Ok(())
    }

    pub(crate) fn retain_authoring(
        &mut self,
        port: AuthoringPort,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) {
        self.authoring = Some(port);
        self.runtime.spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                wake();
            }
        });
    }

    pub(crate) fn take_drafts(&mut self) -> Option<Option<isocosm_views::DraftPane>> {
        self.authoring.as_mut().and_then(AuthoringPort::take_drafts)
    }

    pub(crate) fn publish_drafts(
        &mut self,
        table: &FamilyTable,
        request: isocosm_views::DraftPublish,
    ) -> Result<(), String> {
        let editor = self
            .authoring
            .as_mut()
            .ok_or("This window has no authoring scope.")?;
        self.runtime.block_on(editor.publish(&table.host, request))
    }
    pub(crate) fn tick(
        &mut self,
        table: &mut FamilyTable,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> (Vec<AdmittedRequestPump>, Vec<String>) {
        let mut notes = Vec::new();
        if self
            .handoff_dirty
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            if self.can_invite {
                if let Err(error) = self.invite_contacts(table, &mut notes) {
                    notes.push(error);
                }
            }
            if let Err(error) = self.try_transfer(table) {
                notes.push(error);
            }
        }
        if let Err(error) = self.publish_redirect(table) {
            notes.push(error);
        }
        let mut pumps = Vec::new();
        while let Ok((mut session, slot)) = self.admitted.try_recv() {
            match table.admitted_endpoint(&session, Arc::clone(&wake)) {
                Ok((mut bridge, pump)) => {
                    if let Some((topic, _)) = self
                        .record_topic
                        .filter(|(_, access)| access.permits(session.principal.subject, now_ms()))
                    {
                        if let Ok(peer) = transport::PeerID::from_bytes(&session.principal.subject)
                        {
                            let _ = self.runtime.block_on(
                                self.transport
                                    .add_topic(peer, murm_sync::sync_overlay_topic(topic)),
                            );
                        }
                    }
                    if let Some(port) = &self.authoring {
                        if let Ok(peer) = transport::PeerID::from_bytes(&session.principal.subject)
                        {
                            let _ = self
                                .runtime
                                .block_on(self.transport.add_topic(peer, port.topic()));
                        }
                    }
                    pumps.push(pump);
                    notes.push(format!(
                        "A peer joined as participant {}",
                        table
                            .participant_for_peer(session.principal.subject)
                            .unwrap_or_default()
                    ));
                    let handle = self.runtime.handle().clone();
                    let expires = session
                        .claims
                        .delegations
                        .iter()
                        .filter_map(|cert| cert.certificate.expires_at_ms)
                        .min();
                    let wake = Arc::clone(&wake);
                    let (replace, replaced) = tokio::sync::oneshot::channel::<()>();
                    self.serving.insert(session.principal.subject, replace);
                    std::thread::spawn(move || {
                        let serve = async move {
                            let authority = lifecycle::SessionAuthority::retain_admitted(&session);
                            let mut resume = |bridge: &mut BridgeEndpoint, request| {
                                bridge.resume(request).map_err(|e| e.to_string())
                            };
                            let ledger =
                                std::sync::RwLock::new(notochord::RevocationLedger::default());
                            if let Err(error) = graphshell_host::session_notices::serve_admitted_session_notifying_checked(&mut session, &authority, &ledger,
                                &mut bridge, &mut resume, now_ms, std::time::Duration::from_millis(100),
                                |_| expires.is_none_or(|end| now_ms() <= end)).await {
                                eprintln!("[isocosm-family] peer session ended: {error}");
                            }
                        };
                        handle.block_on(async move {
                            tokio::select! {
                                () = serve => {},
                                _ = replaced => {},
                            }
                        });
                        drop(slot);
                        wake();
                    });
                },
                Err(error) => notes.push(format!("Peer refused: {error}")),
            }
        }
        if let Some(outbox) = self.outbox.as_ref().filter(|_| {
            self.record_topic
                .is_some_and(|(_, access)| access.is_live(now_ms()))
        }) {
            if let Err(error) = outbox.try_forward(&table.host) {
                notes.push(error);
            }
        } else {
            table.host.drain_records();
        }
        if let Some(port) = &mut self.authoring {
            match self.runtime.block_on(port.refresh(Some(&table.host))) {
                Ok(Some(count)) => notes.push(format!(
                    "Updated local campaign draft export ({count} records)"
                )),
                Ok(None) => {},
                Err(error) => notes.push(format!("Campaign draft export refused: {error}")),
            }
            notes.extend(port.take_pending_note());
        }
        (pumps, notes)
    }

    pub(crate) fn leave_expired_invitations(&mut self) {
        self.renews_expired = false;
    }

    pub(crate) fn disconnect(&mut self, peer: [u8; 32]) {
        self.serving.remove(&peer);
    }

    pub(crate) fn request_transfer(&mut self, preferred: &Contact) -> Result<(), String> {
        if !self
            .record_topic
            .is_some_and(|(_, grant)| grant.permits(preferred.peer(), now_ms()))
        {
            return Err(
                "the named successor needs this table's independent live replication grant".into(),
            );
        }
        self.transfer_to = Some(self.handoff.join(successor_request_file(preferred)));
        self.handoff_dirty
            .store(true, std::sync::atomic::Ordering::Release);
        Ok(())
    }

    fn try_transfer(&mut self, table: &mut FamilyTable) -> Result<(), String> {
        let Some(path) = self.transfer_to.as_ref().filter(|path| path.exists()) else {
            return Ok(());
        };
        if !table.durable || self.outbox.is_none() {
            return Err(
                "host transfer needs a durable table and its accepted-record publisher".into(),
            );
        }
        let request: HandoffRequest = read_json(path)?;
        let now = now_ms();
        let contact = &request.candidate.owner;
        let (_, access) = self
            .record_topic
            .ok_or("the successor needs a live replica grant")?;
        if !access.permits(contact.peer(), now)
            || table.participant_for_peer(contact.peer()).is_none()
        {
            return Err(
                "the named successor has no independently admitted seat and replica grant".into(),
            );
        }
        request.check(&TERMS, table.invitation_session(), now)?;
        let checkpoint = table.host.checkpoint()?;
        let head = HandoffHead {
            sequence: checkpoint.sequence,
            digest: checkpoint.parent_digest,
        };
        let cards = redirect::SuccessorCards::read(&self.handoff.join(redirect::FILE))?;
        let old = Contact::create(&*self.signer, &TERMS)?;
        let signed = SignedHandoff::issue(
            &*self.signer,
            &TERMS,
            cards.last(),
            request.candidate,
            head,
            now,
        )?;
        signed.freeze_host(&TERMS, &table.host, &old, cards.last(), access, now)?;
        self.transfer_to = None;
        Ok(())
    }

    fn invite_contacts(
        &self,
        table: &mut FamilyTable,
        notes: &mut Vec<String>,
    ) -> Result<(), String> {
        let entries = std::fs::read_dir(&self.handoff)
            .map_err(|e| format!("{}: {e}", self.handoff.display()))?;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(stem) = name.strip_suffix(CONTACT_SUFFIX) else {
                continue;
            };
            match self.invite_contact(table, &entry.path(), stem) {
                Ok(Some(participant)) => {
                    notes.push(format!("Invited {stem} as participant {participant}"))
                },
                Ok(None) => {},
                Err(error) => notes.push(format!("Contact {stem} not invited: {error}")),
            }
        }
        Ok(())
    }

    fn publish_redirect(&mut self, table: &FamilyTable) -> Result<(), String> {
        let Some(route) = SignedHandoff::frozen_route(&table.host)? else {
            return Ok(());
        };
        let address = route.id()?;
        if self.published_handoff != Some(address) {
            let path = self.handoff.join(redirect::FILE);
            redirect::SuccessorCards::read(&path)?.save_next(&path, route)?;
            self.published_handoff = Some(address);
        }
        Ok(())
    }

    fn invite_contact(
        &self,
        table: &mut FamilyTable,
        path: &std::path::Path,
        stem: &str,
    ) -> Result<Option<cosmograph::schema::Id>, String> {
        let contact: Contact = read_json(path)?;
        let now = now_ms();
        if !self.renews_expired && table.invitation_ran_out(contact.peer(), now) {
            return Ok(None);
        }
        let (invitation, participant) =
            table.invite(&*self.signer, contact, now, now + INVITATION_LIFETIME_MS)?;
        let invitation_path = self.handoff.join(format!("{stem}{INVITATION_SUFFIX}"));
        if read_json::<Invitation>(&invitation_path).is_ok_and(|prior| prior == invitation) {
            return Ok(None);
        }
        write_json(&invitation_path, &invitation)?;
        Ok(Some(participant))
    }

    pub(crate) fn close(self) {
        let Self {
            runtime,
            transport,
            serving,
            ..
        } = self;
        drop(serving);
        runtime.block_on(transport.close());
    }
}
