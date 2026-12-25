use super::*;

const CHUNK: u32 = 512 * 1024;

impl Session<'_> {
    pub(super) fn bootstrap_replica(
        &mut self,
        carrier: &TableCarrier,
        owner: transport::PeerID,
        card: &Card,
        send: &dyn Fn(Event),
    ) {
        let settings = self.settings;
        let Some(path) = settings.offer_path.as_deref() else {
            return;
        };
        let bootstrap: Result<Event, String> = (|| {
            let overlay = carrier
                .overlay()
                .ok_or("a backup copy needs the internet or this network")?;
            let offer: ReplicaOffer = read_json(path)?;
            if offer.card.card != *card {
                return Err("replica offer belongs to a different hosting session".into());
            }
            let pinned = offer.verify(&self.invitation, settings.peer, now_ms())?;
            let expires = offer
                .grant
                .grant
                .certificate
                .expires_at_ms
                .ok_or("replica grant lacks expiry")?;
            let topic = invited::topic(&TERMS, card.owner.root(), self.invitation.session);
            let records = settings.handle.block_on(Records::join(
                overlay,
                murm_replication::MunimentStore::new(muniment::MemoryBackend::new()),
                &offer.card.checkpoint,
                topic,
                pinned,
                FamilyRecordAccess::until(owner.to_bytes(), expires),
                WireLimits::default(),
                64,
            ))?;
            settings
                .handle
                .block_on(carrier.add_topic(owner, murm_sync::sync_overlay_topic(topic)))?;
            let response = fetch_checkpoint(&mut self.link, &offer.card.checkpoint)?;
            Ok(Event::Bootstrap {
                response,
                descriptor: offer.card.checkpoint,
                pinned,
                records: Box::new(records),
            })
        })();
        match bootstrap {
            Ok(event) => {
                send(event);
                self.following = true;
                if let Err(error) = self.offer_to_take_over(carrier, send) {
                    send(Event::Status(format!("Handoff unavailable: {error}")));
                }
            },
            Err(error) => send(Event::Status(format!(
                "Full replication unavailable: {error}"
            ))),
        }
    }

    fn offer_to_take_over(
        &mut self,
        carrier: &TableCarrier,
        send: &dyn Fn(Event),
    ) -> Result<(), String> {
        let settings = self.settings;
        let Some(path) = settings.request_path.as_deref() else {
            return Ok(());
        };
        let contact = Contact::create(&*settings.identity, &TERMS)?;
        let overlay = carrier.overlay().ok_or("hosting needs this network")?;
        let ticket = settings
            .handle
            .block_on(overlay.ticket())
            .map_err(|e| e.to_string())?;
        let card = Card {
            version: graphshell_host::invitation::VERSION,
            session: self.invitation.session,
            owner: contact,
            ticket,
        };
        let expires = self
            .invitation
            .grant
            .certificate
            .expires_at_ms
            .ok_or("seat invitation has no expiry")?;
        let request = HandoffRequest::issue(&*settings.identity, &TERMS, card, now_ms(), expires)?;
        write_json(path, &request)?;
        send(Event::Status(format!(
            "Willing replica: handoff request is {}",
            path.display()
        )));
        Ok(())
    }

    pub(super) fn follow_redirect(
        &mut self,
        willing: bool,
    ) -> Result<Option<PendingTransfer>, String> {
        let Some(offer) = self
            .descriptor
            .projections
            .iter()
            .find(|offer| redirect::is_route(&offer.request.session))
        else {
            return Ok(None);
        };
        let CarrierResponseBody::Snapshot(snapshot) = self
            .link
            .request(CarrierRequestBody::Snapshot(offer.request.clone()))?
        else {
            return Err("table returned no sequencer route snapshot".into());
        };
        let next = redirect::fetch(&snapshot, |request: ResourceRequest| {
            match self.link.request(CarrierRequestBody::Resource(request))? {
                CarrierResponseBody::Resource(response) => Ok(response),
                _ => Err("table returned no signed successor resource".into()),
            }
        })?;
        let Some(next) = next else {
            return Ok(None);
        };
        let peer = self.settings.peer;
        if self.successors.last() == Some(&next) {
            return Ok(None);
        }
        next.check_seat(
            &TERMS,
            self.successors.last(),
            &self.invitation,
            peer,
            None,
            now_ms(),
        )?;
        let previous = self.successors.last().cloned();
        self.successors
            .save_next(&self.settings.route_path, next.clone())?;
        if willing && next.route.successor.owner.peer() == peer {
            let predecessor = previous.as_ref().map_or_else(
                || self.invitation.owner.clone(),
                |prior| prior.route.successor.owner.clone(),
            );
            return Ok(Some(PendingTransfer {
                handoff: next,
                predecessor,
                previous,
            }));
        }
        Err("Following the signed successor card".into())
    }
}

fn fetch_checkpoint(
    link: &mut Link,
    descriptor: &FamilyCheckpointDescriptor,
) -> Result<ResourceResponse, String> {
    if descriptor.byte_size == 0 || descriptor.byte_size > WireLimits::default().max_bytes as u64 {
        return Err("checkpoint size is outside the family wire limit".into());
    }
    let mut assembly = chirograph::ResourceAssembly::new();
    loop {
        let offset = assembly.received();
        let CarrierResponseBody::ResourceChunk(chunk) =
            link.request(CarrierRequestBody::ResourceChunk(ResourceChunkRequest {
                session: descriptor.projection_session.clone(),
                resource: descriptor.resource,
                offset,
                length: CHUNK,
            }))?
        else {
            return Err("the owner answered another request".into());
        };
        if chunk.session != descriptor.projection_session
            || chunk.resource != descriptor.resource
            || chunk.offset != offset
            || chunk.total_len != descriptor.byte_size
        {
            return Err("checkpoint chunk differs from its descriptor".into());
        }
        if let Some(bytes) = assembly.accept(&chunk).map_err(|e| e.to_string())? {
            if bytes.len() as u64 != descriptor.byte_size {
                return Err("checkpoint length differs from its descriptor".into());
            }
            return Ok(ResourceResponse::new(
                descriptor.projection_session.clone(),
                bytes,
            ));
        }
        if assembly.received() <= offset || assembly.received() >= descriptor.byte_size {
            return Err("checkpoint chunk did not advance within its descriptor".into());
        }
    }
}
