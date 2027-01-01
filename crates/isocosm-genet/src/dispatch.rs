use super::*;
use cambium::Clipboard;

impl App {
    pub(crate) fn after_dispatch(&mut self, ctx: &mut Ctx<'_>) {
        if self.pump_places(ctx) {
            // A host browsing a personal graph must still service its seats.
            if self.family_table.is_some() {
                self.pump_tables(ctx);
                self.pump_devices(ctx);
            }
            return;
        }
        self.pump_files(ctx);
        if let Some(address) = ctx.runner.state().address_to_copy() {
            let copied = ctx.clipboard.get_or_insert_with(cambium_genet_winit_host::system_clipboard)
                .write_text(address).is_ok();
            ctx.runner.update(|ui| ui.address_copied(copied));
        }
        self.pump_tables(ctx);
        self.pump_devices(ctx);
        self.pump_files(ctx);
    }

    fn pump_tables(&mut self, ctx: &mut Ctx<'_>) {
        self.pump_share(ctx);
        if self.pump_peer_guest(ctx) { return; }
        if self.pump_start(ctx) { return; }
        let before_peers = self.family_table.as_ref().map(family_table::FamilyTable::sequence);
        self.pump_peer_host(ctx);
        if self.family_table.is_some() {
            let mut network_error = None;
            let mut closed_pumps = Vec::new();
            let mut budget = 4;
            if let Some(table) = self.family_table.as_mut() {
                for (index, pump) in self.family_request_pumps.iter().enumerate() {
                    if budget == 0 {
                        break;
                    }
                    match table.pump_admitted_requests(pump, budget) {
                        Ok(count) => {
                            budget -= count;
                        },
                        Err(error) => {
                            closed_pumps.push(index);
                            network_error.get_or_insert(error);
                        },
                    }
                }
            }
            for index in closed_pumps.into_iter().rev() {
                self.family_request_pumps.remove(index);
            }
            let network_projections = self.family_table.as_mut()
                .filter(|table| Some(table.sequence()) != before_peers)
                .map(family_table::FamilyTable::projections);
            let mut action = None;
            if ctx.runner.state().vtt_action_request.is_some() {
                ctx.runner.update(|ui| action = ui.take_vtt_action_request());
            }
            if let Some(error) = network_error {
                ctx.runner.update(|ui| {
                    ui.status = format!("Peer session ended: {error}");
                });
            }
            if let Some(result) = network_projections {
                ctx.runner.update(|ui| match result {
                    Ok(projections) => ui.set_vtt_projections(projections),
                    Err(error) => ui.status = format!("The table could not be refreshed: {error}"),
                });
            }
            if let Some(request) = action {
                let table = self.family_table.as_mut().expect("checked above");
                let outcome = table.invoke(request);
                let projections = table.projections();
                ctx.runner.update(|ui| {
                    ui.status = match outcome {
                        Ok(chirograph::IntentResult::Accepted) => String::new(),
                        Ok(chirograph::IntentResult::Rejected { reason }) => {
                            format!("Not possible: {reason}")
                        },
                        Ok(chirograph::IntentResult::Stale { .. }) => {
                            "That view changed before the action was applied. Review the refreshed table.".into()
                        },
                        Err(error) => format!("That did not work: {error}"),
                    };
                    match projections {
                        Ok(projections) => ui.set_vtt_projections(projections),
                        Err(error) => {
                            ui.status = format!("The table could not be refreshed: {error}")
                        },
                    }
                });
            }
        }
    }
}
