use super::*;
use crate::campaign_authoring::AuthoringOptions;
use crate::family_guest::FamilyGuest;
use isonetry::family_network::reach::Reach;
use std::sync::Arc;

#[path = "peer_custody.rs"]
pub(crate) mod custody;

fn arg(flag: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn authoring_options() -> Result<Option<AuthoringOptions>, String> {
    use std::path::PathBuf;
    let path = |flag| -> Result<Option<PathBuf>, String> {
        let value = arg(flag)
            .filter(|value| !value.starts_with("--"))
            .map(PathBuf::from);
        if value.is_none() && std::env::args().any(|arg| arg == flag) {
            return Err(format!("{flag} needs a file path"));
        }
        Ok(value)
    };
    let config = path("--authoring")?;
    let edit = path("--draft-edit")?;
    let output = path("--draft-output")?;
    let cut = path("--stage-author-cut")?;
    let review = path("--confirm-author-rule")?;
    let Some(config) = config else {
        if edit.is_some() || output.is_some() || cut.is_some() || review.is_some() {
            return Err("draft options need --authoring <scope.toml>".into());
        }
        return Ok(None);
    };
    let mut options = AuthoringOptions::read(&config, edit.as_deref(), output, cut.as_deref())?;
    if let Some(review) = review {
        options.review_rule(&review)?;
    }
    Ok(Some(options))
}

use graphshell_host::invitation::Contact;

struct HostOptions {
    player: Option<(Contact, u64)>,
    replica: Option<Contact>,
    successor: Option<Contact>,
}

fn host_options(args: &[String]) -> Result<HostOptions, String> {
    let value = |flag: &str| -> Result<Option<&str>, String> {
        let Some(i) = args.iter().position(|s| s == flag) else {
            return Ok(None);
        };
        args.get(i + 1)
            .filter(|s| !s.starts_with("--"))
            .map(|s| Some(s.as_str()))
            .ok_or_else(|| format!("{flag} needs a value"))
    };
    let read_contact =
        |file: &str| crate::family_table::host_net::read_json(std::path::Path::new(file));
    let player = match (value("--player-contact")?, value("--player-participant")?) {
        (None, None) => None,
        (Some(file), Some(id)) => Some((
            read_contact(file)?,
            id.parse().map_err(|_| "invalid player participant id")?,
        )),
        _ => {
            return Err("choose both --player-contact <file> and --player-participant <id>".into());
        },
    };
    let replica = value("--replica-contact")?.map(read_contact).transpose()?;
    let successor: Option<Contact> = value("--handoff-to")?.map(read_contact).transpose()?;
    if successor.as_ref().is_some_and(|next| {
        !replica
            .as_ref()
            .is_some_and(|holder: &Contact| holder.same_party(next))
    }) {
        return Err("--handoff-to must select the independently granted --replica-contact".into());
    }
    Ok(HostOptions {
        player,
        replica,
        successor,
    })
}

pub(crate) fn start(app: &mut App, ui: &mut UiState) {
    let Some(intent) = app.net_intent.take() else {
        return;
    };
    if matches!(intent, NetIntent::Join(_)) {
        ui.invited_table = true;
        ui.net_mode = NetMode::Remote;
        ui.set_vtt_projections(Vec::new());
    }
    let Some(wake) = app.family_wake.as_ref().map(|wake| wake.callback()) else {
        ui.status = "Peer sessions need the app's wake handle.".into();
        return;
    };
    let before = app
        .family_table
        .as_ref()
        .map(crate::family_table::FamilyTable::sequence);
    let listed = |mut options: Option<AuthoringOptions>| {
        if let Some(options) = &mut options {
            options.list_community(&crate::boot::device_folder(), wake.clone())?;
        }
        Ok(options)
    };
    let authoring = match authoring_options().and_then(listed) {
        Ok(options) => options,
        Err(error) => {
            ui.status = format!("Campaign authoring setup refused: {error}");
            eprintln!("[isocosm-peer] {}", ui.status);
            return;
        },
    };
    ui.status = match intent {
        NetIntent::Host => match (app.family_table.as_mut(), arg("--handoff")) {
            (None, _) => "Open a native campaign before inviting players.".into(),
            (_, None) => "Hosting needs --handoff <folder> for the card and invitations.".into(),
            (Some(table), Some(dir)) => match host_options(&std::env::args().collect::<Vec<_>>())
                .and_then(
                    |HostOptions {
                         player,
                         replica,
                         successor,
                     }| {
                        let salt = authoring.as_ref().and_then(AuthoringOptions::signing_salt);
                        let identity = Arc::new(custody::identity(true, replica.is_some(), salt)?);
                        if let Some((contact, participant)) = player {
                            let now = crate::family_table::invite::now_ms();
                            table.invite_player(
                                &*identity,
                                contact,
                                Some(participant),
                                now,
                                now + crate::family_table::host_net::INVITATION_LIFETIME_MS,
                            )?;
                        }
                        let mut host = if authoring.is_some() {
                            table.host_peers_with_authoring(
                                identity,
                                dir.clone().into(),
                                replica,
                                Reach::ThisNetwork,
                                wake,
                                authoring,
                            )?
                        } else {
                            table.host_peers(
                                identity,
                                dir.clone().into(),
                                replica,
                                Reach::ThisNetwork,
                                wake,
                            )?
                        };
                        if let Some(successor) = successor {
                            host.request_transfer(&successor)?;
                        }
                        Ok(host)
                    },
                ) {
                Ok(host) => {
                    app.family_host_net = Some(host);
                    format!(
                        "Hosting: the family card is in {dir}; guests' contact files there are invited"
                    )
                },
                Err(error) => format!("Hosting failed: {error}"),
            },
        },
        NetIntent::Join(dir) => match start_guest(dir, wake, authoring) {
            Ok((guest, contact)) => {
                app.family_guest = Some(guest);
                format!(
                    "Joining: your contact is {}; waiting for the owner's invitation",
                    contact.display()
                )
            },
            Err(error) => format!("Joining failed: {error}"),
        },
        NetIntent::ResumeHandoff(path) => {
            let result = arg("--handoff")
                .ok_or("Successor hosting needs --handoff <folder>".to_owned())
                .and_then(|dir| {
                    let salt = authoring.as_ref().and_then(AuthoringOptions::signing_salt);
                    let signer = Arc::new(custody::identity(true, false, salt)?);
                    crate::family_table::FamilyTable::resume_successor(
                        std::path::Path::new(&path),
                        signer,
                        dir.into(),
                        Reach::ThisNetwork,
                        wake,
                        authoring,
                    )
                });
            match result {
                Ok((mut table, network)) => {
                    ui.net_mode = NetMode::Remote;
                    if let Ok(views) = table.projections() {
                        ui.set_vtt_projections(views);
                    }
                    app.family_table = Some(table);
                    app.family_host_net = Some(network);
                    "Reopened as the named table sequencer; your seat has not changed".into()
                },
                Err(error) => format!("Successor reopen failed: {error}"),
            }
        },
    };
    if let Some(table) = app
        .family_table
        .as_mut()
        .filter(|t| Some(t.sequence()) != before)
    {
        match table.projections() {
            Ok(views) => ui.set_vtt_projections(views),
            Err(error) => ui
                .status
                .push_str(&format!(". Table refresh failed: {error}")),
        }
    }
    eprintln!("[isocosm-peer] {}", ui.status);
}

fn start_guest(
    dir: String,
    wake: Arc<dyn Fn() + Send + Sync>,
    authoring: Option<AuthoringOptions>,
) -> Result<(FamilyGuest, std::path::PathBuf), String> {
    let replicate = std::env::args().any(|s| s == "--replicate");
    let ledger = arg("--accept-handoff")
        .filter(|s| !s.starts_with("--"))
        .map(std::path::PathBuf::from);
    if std::env::args().any(|s| s == "--accept-handoff") && ledger.is_none() {
        return Err("--accept-handoff needs a new .cosm path".into());
    }
    if ledger.is_some() && !replicate {
        return Err(
            "--accept-handoff needs the table's independent replica grant and --replicate".into(),
        );
    }
    let salt = authoring.as_ref().and_then(AuthoringOptions::signing_salt);
    let identity = Arc::new(custody::identity(ledger.is_some(), false, salt)?);
    if authoring.is_some() {
        FamilyGuest::start_with_authoring(
            identity,
            dir.into(),
            Reach::ThisNetwork,
            replicate,
            ledger,
            wake,
            authoring,
        )
    } else if ledger.is_some() {
        FamilyGuest::start_with_transfer(
            identity,
            dir.into(),
            Reach::ThisNetwork,
            replicate,
            ledger,
            wake,
        )
    } else {
        FamilyGuest::start(identity, dir.into(), Reach::ThisNetwork, replicate, wake)
    }
}

fn spoken_note(note: &str) -> String {
    if note.starts_with("A peer joined") {
        "A friend has connected.".into()
    } else if note.starts_with("Invited ") {
        "A friend was invited.".into()
    } else {
        note.to_owned()
    }
}

impl App {
    pub(crate) fn pump_peer_host(&mut self, ctx: &mut Ctx<'_>) {
        let (Some(host), Some(table), Some(wake)) = (
            self.family_host_net.as_mut(),
            self.family_table.as_mut(),
            self.family_wake.as_ref(),
        ) else {
            return;
        };
        let mut publication = None;
        if ctx.runner.state().drafts.has_publish_request() {
            ctx.runner
                .update(|ui| publication = ui.drafts.take_publish());
        }
        let result = publication.map(|request| match host.publish_drafts(table, request) {
            Ok(()) => "Published the selected campaign records.".to_owned(),
            Err(error) => format!("Publication refused: {error}"),
        });
        let (pumps, notes) = host.tick(table, wake.callback());
        self.family_request_pumps.extend(pumps);
        for note in &notes {
            eprintln!("[isocosm-peer] {note}");
        }
        let note = result.or_else(|| notes.last().map(|note| spoken_note(note)));
        let drafts = host.take_drafts();
        if note.is_some() || drafts.is_some() {
            ctx.runner.update(|ui| {
                if let Some(note) = note {
                    ui.status = note;
                }
                if let Some(drafts) = drafts {
                    ui.drafts.update(drafts);
                }
            });
        }
    }

    pub(crate) fn pump_peer_guest(&mut self, ctx: &mut Ctx<'_>) -> bool {
        let Some(guest) = self.family_guest.as_mut() else {
            return ctx.runner.state().invited_table;
        };
        if ctx.runner.state().vtt_action_request.is_some() {
            ctx.runner.update(|ui| {
                if let Some(action) = ui.take_vtt_action_request() {
                    guest.invoke(action);
                }
            });
        }
        guest.look_at(&ctx.runner.state().vtt_selected_projection);
        let turn = guest.tick();
        let drafts = guest.take_drafts();
        if let Some(status) = &turn.status {
            eprintln!("[isocosm-peer] {status}");
        }
        if let Some(connected) = turn.connected {
            ctx.runner.update(|ui| ui.share.view.connected = Some(connected));
        }
        if turn.projections.is_some() || turn.status.is_some() || drafts.is_some() {
            ctx.runner.update(|ui| {
                if let Some(views) = turn.projections {
                    ui.set_vtt_projections(views);
                }
                if let Some(status) = turn.status {
                    ui.share.view.message.clone_from(&status);
                    ui.status = status;
                }
                if let Some(drafts) = drafts {
                    ui.drafts.update(drafts);
                }
            });
        }
        if guest.ready_to_host() {
            let guest = self
                .family_guest
                .take()
                .expect("the ready guest still owns its carrier");
            let wake = self
                .family_wake
                .as_ref()
                .expect("peer sessions require wake")
                .callback();
            match guest.become_host(wake) {
                Ok((mut table, net)) => {
                    let views = table.projections();
                    self.family_table = Some(table);
                    self.family_host_net = Some(net);
                    ctx.runner.update(|ui| {
                        ui.invited_table = false;
                        if let Ok(views) = views {
                            ui.set_vtt_projections(views);
                        }
                        ui.status =
                            "Hosting from the accepted handoff; your seat has not changed".into();
                    });
                },
                Err(error) => ctx
                    .runner
                    .update(|ui| ui.status = format!("Handoff could not open: {error}")),
            }
        }
        true
    }
}
