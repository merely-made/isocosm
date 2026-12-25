use super::*;

pub(crate) fn screen(ui: &UiState) -> Option<UiChild> {
    let arrived = ui.vtt_projections.iter().any(|view| view.id == crate::table_map::MAP);
    if !ui.share.joining || arrived {
        return None;
    }
    let view = &ui.share.view;
    let mut body = vec![line("map-title", "Join a friend's table")];
    if ui.invited_table {
        body.extend(guest(ui));
    } else {
        body.push(line("map-head", "1. Send your code to the host"));
        body.push(crate::fields::field("share:name", "Your name"));
        body.push(row(vec![go("Make my code", |ui| {
            let name = ui.fields.text("share:name").trim().to_owned();
            ui.share.ask(ShareRequest::FriendCode { name });
        })]));
        body.extend(outgoing(ui));
        body.push(line("map-head", "2. Paste the invitation they send back"));
        body.push(row(vec![go("Paste the invitation and join", |ui| {
            ui.share.ask(ShareRequest::PasteJoin);
        })]));
        body.push(crate::fields::field("share:code", "Or type a file's location and press Enter"));
        if let Some(name) = &view.rejoin {
            body.push(line("map-head", "Or go back"));
            body.push(row(vec![asks(format!("Return to {name}"), ShareRequest::Rejoin)]));
        }
        body.push(line("map-help", view.message.clone()));
        body.push(row(vec![asks("Back", ShareRequest::Leave)]));
        body.push(line("map-person-sub", view.identity.clone()));
    }
    let side = Box::new(el("div", body).attr("class", "map-side"));
    Some(Box::new(el("div", vec![side as UiChild]).attr("class", "app vtt-family map-family")))
}
