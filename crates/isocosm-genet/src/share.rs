use super::*;
use crate::peer_session::custody::{self, TableIdentity};
use cambium::Clipboard;
use isocosm_views::{Outgoing, ShareRequest, ShareView, ShareWay, VttActionRequest};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;

mod codes;
mod host;
mod join;
mod opening;
#[cfg(test)]
mod tests;

const WAITING: &str = "vtt:waiting";

#[derive(Default)]
pub(crate) struct Sharing {
    identity: Option<TableIdentity>,
    hosting: Option<host::Hosting>,
    opening: Option<opening::Opening>,
    joined: Option<join::Joined>,
    retiring: Option<JoinHandle<()>>,
    listed: Option<(u64, u64, Vec<[u8; 32]>)>,
}

fn root() -> Result<PathBuf, String> {
    terrain_preferences::app_folder("Isocosm", "isocosm")
        .ok_or_else(|| "This computer has no folder for Isocosm to keep its files in.".into())
}

const IDENTITY: &str = "Friends know you by your Djinn identity.";

impl Sharing {
    fn identity(&mut self, owner: Option<[u8; 32]>) -> Result<TableIdentity, String> {
        if let Some(held) = self.identity.as_ref().filter(|held| held.is(owner)) {
            return Ok(held.clone());
        }
        let found = custody::for_sharing(owner)?;
        self.identity = Some(found.clone());
        Ok(found)
    }

    fn folder() -> Result<PathBuf, String> {
        Ok(root()?.join("sharing"))
    }
}

fn table_name(ui: &UiState) -> String {
    if !ui.campaign_name().is_empty() {
        return ui.campaign_name().into();
    }
    ui.vtt_projections
        .iter()
        .find(|view| view.id == "vtt:map")
        .and_then(|view| view.cards.first())
        .map_or_else(|| "A shared table".into(), |card| card.title.clone())
}

fn waiting_act(ui: &UiState, card: String, action: String) -> Option<VttActionRequest> {
    let view = ui.vtt_projections.iter().find(|view| view.id == WAITING)?;
    Some(VttActionRequest {
        projection: view.id.clone(),
        card,
        action,
        payload: Vec::new(),
        epoch: view.epoch,
        revision: view.revision,
    })
}

impl App {
    pub(crate) fn pump_share(&mut self, ctx: &mut Ctx<'_>) {
        if ctx.runner.state().share.has_request() {
            let mut request = None;
            ctx.runner.update(|ui| request = ui.share.take_request());
            if let Some(request) = request {
                if let Err(error) = self.share_request(ctx, request) {
                    ctx.runner.update(|ui| ui.share.view.message = error);
                }
                self.sharing.listed = None;
            }
        }
        self.finish_opening(ctx);
        self.refresh_friends(ctx);
    }

    pub(crate) fn begin_joining(&mut self, ctx: &mut Ctx<'_>) {
        let rejoin = root()
            .ok()
            .and_then(|root| join::Joined::remembered(&root.join("sharing")))
            .map(|joined| joined.table);
        ctx.runner.update(|ui| {
            ui.start = None;
            ui.status.clear();
            ui.share.view = ShareView { rejoin, ..Default::default() };
            ui.share.joining = true;
        });
    }

    fn refresh_friends(&mut self, ctx: &mut Ctx<'_>) {
        let Some(table) = self.family_table.as_ref() else {
            let view = &ctx.runner.state().share.view;
            let hosted = self.sharing.hosting.take().is_some();
            let opening = self.sharing.opening.take().is_some();
            if hosted || opening || view.open.is_some() || !view.friends.is_empty() {
                self.sharing.listed = None;
                ctx.runner.update(|ui| {
                    ui.share.view.connecting = false;
                    ui.share.view.open = None;
                    ui.share.view.friends.clear();
                    ui.share.view.outgoing = None;
                    ui.share.view.message.clear();
                });
            }
            return;
        };
        let here: Vec<[u8; 32]> =
            self.family_request_pumps.iter().map(|pump| *pump.peer_key().as_bytes()).collect();
        let now = family_table::invite::now_ms();
        let seen = (table.sequence(), now / 60_000, here);
        if self.sharing.listed.as_ref() == Some(&seen) {
            return;
        }
        match host::rows(table, &seen.2, now).and_then(|rows| Ok((rows, table.runs_seats()?))) {
            Ok((friends, gm)) => {
                self.sharing.listed = Some(seen);
                let view = &ctx.runner.state().share.view;
                if view.friends != friends || view.gm != gm {
                    ctx.runner.update(|ui| {
                        ui.share.view.friends = friends;
                        ui.share.view.gm = gm;
                    });
                }
            },
            Err(error) => ctx.runner.update(|ui| ui.share.view.message = error),
        }
    }

    fn share_request(&mut self, ctx: &mut Ctx<'_>, request: ShareRequest) -> Result<(), String> {
        match request {
            ShareRequest::Open { way, listen, connect } => {
                self.open_to_friends(ctx, way, &listen, &connect)
            },
            ShareRequest::Close => {
                self.stop_hosting(ctx);
                Ok(())
            },
            ShareRequest::Invite { code } => self.invite_friend(ctx, &codes::typed_or_file(&code)),
            ShareRequest::PasteInvite => {
                let code = pasted(ctx)?;
                self.invite_friend(ctx, &code)
            },
            ShareRequest::FriendCode { name } => self.make_friend_code(ctx, &name),
            ShareRequest::Join { code } => self.join_with(ctx, &codes::typed_or_file(&code)),
            ShareRequest::PasteJoin => {
                let code = pasted(ctx)?;
                self.join_with(ctx, &code)
            },
            ShareRequest::Rejoin => self.rejoin(ctx),
            ShareRequest::Name { player, name } => self.table()?.name_player(player, &name),
            ShareRequest::CoGm { player, on } => self.table()?.set_co_gm(player, on),
            ShareRequest::Renew { player } => self.renew_invitation(ctx, player),
            ShareRequest::Remove { player } => self.remove_from_table(ctx, player),
            ShareRequest::Copy => self.copy_code(ctx),
            ShareRequest::Save => self.save_code(ctx),
            ShareRequest::Act { card, action } => {
                if let (Some(guest), Some(act)) =
                    (self.family_guest.as_mut(), waiting_act(ctx.runner.state(), card, action))
                {
                    guest.invoke(act);
                }
                Ok(())
            },
            ShareRequest::Leave => {
                self.leave_table(ctx);
                Ok(())
            },
        }
    }

    fn table(&mut self) -> Result<&mut family_table::FamilyTable, String> {
        self.family_table.as_mut().ok_or_else(|| "Open a campaign first.".into())
    }

    fn wake(&self) -> Result<Arc<dyn Fn() + Send + Sync>, String> {
        self.family_wake
            .as_ref()
            .map(|wake| wake.callback())
            .ok_or_else(|| "Isocosm cannot play together in this window.".into())
    }

    fn open_to_friends(
        &mut self,
        ctx: &mut Ctx<'_>,
        way: ShareWay,
        listen: &str,
        connect: &str,
    ) -> Result<(), String> {
        if self.family_host_net.is_some() || self.sharing.opening.is_some() {
            return Err("This table is already open.".into());
        }
        let wake = self.wake()?;
        let table_name = table_name(ctx.runner.state());
        let sharing = Sharing::folder()?;
        let owner = self.table()?.shared_by();
        let identity = self.sharing.identity(owner)?;
        let table = self.family_table.as_mut().ok_or("Open a campaign first.")?;
        let hosting =
            host::Hosting { folder: host::folder(&sharing, table), way, table_name };
        let reach = host::reach(way, listen, connect)?;
        self.sharing.opening = Some(opening::Opening::start(hosting, identity, reach, wake)?);
        ctx.runner.update(|ui| {
            ui.share.view.connecting = true;
            ui.share.view.identity = IDENTITY.into();
            ui.share.view.message.clear();
        });
        Ok(())
    }

    fn finish_opening(&mut self, ctx: &mut Ctx<'_>) {
        let Some(bound) = self.sharing.opening.as_ref().and_then(opening::Opening::poll) else {
            return;
        };
        let Some(opening) = self.sharing.opening.take() else {
            return;
        };
        let way = opening.hosting.way;
        let opened = self
            .wake()
            .and_then(|wake| opening.complete(bound, self.family_table.as_mut(), wake));
        match opened {
            Ok((hosting, net)) => {
                self.family_host_net = Some(net);
                self.sharing.hosting = Some(hosting);
                self.sharing.listed = None;
                ctx.runner.update(|ui| {
                    ui.share.view.connecting = false;
                    ui.share.view.open = Some(way);
                });
            },
            Err(error) => ctx.runner.update(|ui| {
                ui.share.view.connecting = false;
                ui.share.view.message = error;
            }),
        }
    }

    fn stop_hosting(&mut self, ctx: &mut Ctx<'_>) {
        self.family_request_pumps.clear();
        if let Some(net) = self.family_host_net.take() {
            net.close();
        }
        self.sharing.hosting = None;
        let waiting = self.sharing.opening.take().is_some();
        ctx.runner.update(|ui| {
            ui.share.view.connecting = false;
            ui.share.view.open = None;
            ui.share.view.outgoing = None;
            ui.share.view.message = if waiting {
                "Stopped connecting.".into()
            } else {
                "Your table is closed to friends.".into()
            };
        });
    }

    fn invite_friend(&mut self, ctx: &mut Ctx<'_>, code: &str) -> Result<(), String> {
        let owner = self.table()?.shared_by();
        let identity = self.sharing.identity(owner)?;
        let hosting = self.sharing.hosting.as_ref().ok_or("Open the table to friends first.")?;
        let table = self.family_table.as_mut().ok_or("Open a campaign first.")?;
        let (name, code) = hosting.invite(table, &identity, code)?;
        let projections = table.projections();
        ctx.runner.update(|ui| {
            if let Ok(projections) = projections {
                ui.set_vtt_projections(projections);
            }
            ui.share.view.outgoing =
                Some(Outgoing { title: format!("Send this invitation to {name}"), code });
            ui.share.view.message.clear();
        });
        Ok(())
    }

    fn renew_invitation(&mut self, ctx: &mut Ctx<'_>, player: u64) -> Result<(), String> {
        let owner = self.table()?.shared_by();
        let identity = self.sharing.identity(owner)?;
        let hosting = self.sharing.hosting.as_ref().ok_or("Open the table to friends first.")?;
        let table = self.family_table.as_mut().ok_or("Open a campaign first.")?;
        let code = hosting.renew(table, &identity, player)?;
        let name = table.player_name(player)?.unwrap_or_else(|| "your friend".into());
        ctx.runner.update(|ui| {
            ui.share.view.outgoing =
                Some(Outgoing { title: format!("Send this new invitation to {name}"), code });
            ui.share.view.message.clear();
        });
        Ok(())
    }

    fn remove_from_table(&mut self, ctx: &mut Ctx<'_>, player: u64) -> Result<(), String> {
        let table = self.family_table.as_mut().ok_or("Open a campaign first.")?;
        let peer = match (self.sharing.hosting.as_ref(), self.family_host_net.as_mut()) {
            (Some(hosting), Some(net)) => hosting.remove(table, net, player)?,
            _ => host::remove_closed(&Sharing::folder()?, table, player)?,
        };
        self.family_request_pumps.retain(|pump| *pump.peer_key().as_bytes() != peer);
        let projections = table.projections();
        ctx.runner.update(|ui| {
            if let Ok(projections) = projections {
                ui.set_vtt_projections(projections);
            }
            ui.share.view.outgoing = None;
            ui.share.view.message = "They are no longer at this table.".into();
        });
        Ok(())
    }

    fn make_friend_code(&mut self, ctx: &mut Ctx<'_>, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > isocosm_native::native::NAME_LIMIT {
            return Err("Give a name of up to forty letters first.".into());
        }
        let identity = self.sharing.identity(None)?;
        let code = join::friend_code(&identity, name)?;
        ctx.runner.update(|ui| {
            ui.share.view.identity = IDENTITY.into();
            ui.share.view.outgoing =
                Some(Outgoing { title: "Send this code to your host".into(), code });
            ui.share.view.message.clear();
        });
        Ok(())
    }

    fn join_with(&mut self, ctx: &mut Ctx<'_>, code: &str) -> Result<(), String> {
        let sharing = Sharing::folder()?;
        let identity = self.sharing.identity(None)?;
        if self.family_guest.is_none() {
            let joined = join::accept(&sharing, &identity, code)?;
            return self.enter_table(ctx, &identity, joined);
        }
        let wake = self.wake()?;
        let guest = &mut self.family_guest;
        if self.sharing.accept_while_joined(&sharing, &identity, code, guest, wake)? {
            show_connecting(ctx);
        } else {
            ctx.runner.update(|ui| ui.share.view.message = "New invitation saved.".into());
        }
        Ok(())
    }

    fn rejoin(&mut self, ctx: &mut Ctx<'_>) -> Result<(), String> {
        let joined = join::Joined::remembered(&Sharing::folder()?)
            .ok_or("There is no table to return to.")?;
        let identity = self.sharing.identity(Some(joined.me))?;
        self.enter_table(ctx, &identity, joined)
    }

    fn enter_table(
        &mut self,
        ctx: &mut Ctx<'_>,
        identity: &TableIdentity,
        joined: join::Joined,
    ) -> Result<(), String> {
        let wake = self.wake()?;
        let prior = self.sharing.retiring.take();
        let guest = joined.start_after(prior, &Sharing::folder()?, identity, wake)?;
        self.family_guest = Some(guest);
        self.sharing.joined = Some(joined);
        show_connecting(ctx);
        Ok(())
    }

    fn leave_table(&mut self, ctx: &mut Ctx<'_>) {
        if let Some(guest) = self.family_guest.take() {
            self.sharing.retiring = Some(guest.retire());
        }
        self.sharing.joined = None;
        ctx.runner.update(|ui| {
            ui.share.joining = false;
            ui.share.view = ShareView::default();
            ui.invited_table = false;
            ui.net_mode = NetMode::Local;
            ui.set_vtt_projections(Vec::new());
            self.offer_start(ui);
        });
    }

    fn copy_code(&mut self, ctx: &mut Ctx<'_>) -> Result<(), String> {
        let code = outgoing_code(ctx.runner.state())?;
        ctx.clipboard
            .get_or_insert_with(cambium_genet_winit_host::system_clipboard)
            .write_text(&code)
            .map_err(|_| "The clipboard would not take it. Save it as a file instead.")?;
        ctx.runner.update(|ui| ui.share.view.message = "Copied.".into());
        Ok(())
    }

    fn save_code(&mut self, ctx: &mut Ctx<'_>) -> Result<(), String> {
        let code = outgoing_code(ctx.runner.state())?;
        let downloads = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(|home| PathBuf::from(home).join("Downloads"))
            .filter(|folder| folder.is_dir());
        let folder = match downloads {
            Some(folder) => folder,
            None => Sharing::folder()?,
        };
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        let path = folder.join(if self.family_table.is_some() {
            "isocosm-invitation.txt"
        } else {
            "isocosm-friend-code.txt"
        });
        std::fs::write(&path, code).map_err(|error| format!("The file was not saved: {error}"))?;
        ctx.runner.update(|ui| ui.share.view.message = format!("Saved as {}", path.display()));
        Ok(())
    }
}

fn show_connecting(ctx: &mut Ctx<'_>) {
    ctx.runner.update(|ui| {
        ui.invited_table = true;
        ui.net_mode = NetMode::Remote;
        ui.set_vtt_projections(Vec::new());
        ui.share.view.identity = IDENTITY.into();
        ui.share.view.outgoing = None;
        ui.share.view.connected = None;
        ui.share.view.message = "Connecting…".into();
    });
}

fn outgoing_code(ui: &UiState) -> Result<String, String> {
    ui.share
        .view
        .outgoing
        .as_ref()
        .map(|outgoing| outgoing.code.clone())
        .ok_or_else(|| "There is nothing to send yet.".into())
}

fn pasted(ctx: &mut Ctx<'_>) -> Result<String, String> {
    ctx.clipboard
        .get_or_insert_with(cambium_genet_winit_host::system_clipboard)
        .read_text()
        .map(|text| codes::typed_or_file(&text))
        .map_err(|_| "There is no text on the clipboard. Copy the whole code first.".into())
}
