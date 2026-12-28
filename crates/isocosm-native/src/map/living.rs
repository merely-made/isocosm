use super::*;
use cosmograph::attention::{Region, WindowAttention};
use cosmograph::population::dynamics::Doing;
use isocosm_core::table_map::Wildlife;
use isometer_core::figure::{Figure, Posture};

pub(super) fn whereabouts(game: &[u8], body: Id) -> Result<Option<Look>, String> {
    let game = GameBindings::decode(game)?;
    let held = game.positions().values().find(|held| held.entity == body);
    Ok(held.map(|held| {
        let [x, _, z] = held.placement.at;
        Look {
            site: held.placement.site,
            at: [x, z],
        }
    }))
}

pub(super) fn look(
    endpoint: &mut VttEndpoint,
    access: OrdinaryAccess,
    site: Id,
) -> Result<(), String> {
    if access.seat != Seat::Dm {
        return Ok(());
    }
    let change = endpoint.world.read(|session| {
        session.sim.daily_running().is_some()
            && current(session, access.participant.0) != Some(site)
    })?;
    if change {
        let mut requested = endpoint.window.binding().clone();
        requested.attention.examined = Some(cosmograph_overlay::PlaceHandle(site));
        let prepared = endpoint.window.prepare_commit(requested)?;
        endpoint.window.commit_binding(prepared)?;
    }
    Ok(())
}

fn current(session: &Session, participant: Id) -> Option<Id> {
    let w = session.sim.window_for(participant, super::super::MODE)?;
    let (_, _, value) = session.sim.attention_window(participant, w.id()).ok()?;
    match value.examined {
        Some(Region::Site(site)) => Some(site),
        _ => None,
    }
}

pub(super) fn examined(session: &Session, access: OrdinaryAccess, side: i64) -> Option<Look> {
    if access.seat != Seat::Dm || session.sim.daily_running().is_none() {
        return None;
    }
    Some(Look {
        site: current(session, access.participant.0)?,
        at: [side / 2; 2],
    })
}

fn watch(session: &mut Session, participant: Id, site: Option<Id>) -> Result<(), String> {
    let profile = super::super::MODE;
    let examined = site.map(Region::Site);
    if let Some(w) = session.sim.window_for(participant, profile) {
        let (_, _, mut value) = session.sim.attention_window(participant, w.id())?;
        if value.examined != examined {
            value.examined = examined;
            session.replace_attention(participant, w, profile.into(), value)?;
        }
    } else if site.is_some() {
        let value = WindowAttention {
            examined,
            ..Default::default()
        };
        session.attach_window(participant, profile.into(), value)?;
    }
    Ok(())
}

pub(super) fn follow(
    session: &mut Session,
    bytes: &[u8],
    access: OrdinaryAccess,
    walked: Option<Look>,
) -> Result<(), String> {
    if session.sim.daily_running().is_none() {
        return Ok(());
    }
    let game = GameBindings::decode(bytes)?;
    if let (Seat::Dm, Some(look)) = (access.seat, walked) {
        watch(session, access.participant.0, Some(look.site))?;
    }
    let mut players: std::collections::BTreeSet<_> =
        game.shared_players().cloned().unwrap_or_default();
    let mut places = BTreeMap::new();
    for position in game.positions().values() {
        for player in native::handoff::holders(session, position.entity) {
            players.insert(player);
            places.entry(player).or_insert(position.placement.site);
        }
    }
    for player in players {
        if !game.seats().is_some_and(|s| s.holds_gm(player)) {
            watch(session, player, places.get(&player).copied())?;
        }
    }
    Ok(())
}

pub(super) fn wildlife(
    view: &View,
    volume: &Volume,
    cx: &super::super::Cx,
) -> Result<Vec<Wildlife>, String> {
    let mut out = Vec::new();
    let sim = &view.session.sim;
    if sim.daily_running() != Some(true) {
        return Ok(out);
    }
    let gm = view.access.seat == Seat::Dm;
    let mut draw = |id, site, at, count, activity| {
        let Some(life) = sim.state().population.get(id) else {
            return;
        };
        if !life.alive
            || life.authored.is_some()
            || cosmograph::directing::is_participant(life)
            || view
                .game
                .characters()
                .values()
                .any(|person| person.entity == id)
        {
            return;
        }
        let Some(doc) = life.body.as_ref() else {
            return;
        };
        let (pose, doing) = match activity {
            None => (Posture::Upright, ""),
            Some(Doing::Growing) => (Posture::Upright, "growing"),
            Some(Doing::Feeding) => (Posture::Bent, "feeding"),
            Some(Doing::Searching) => (Posture::Reaching, "searching"),
            Some(Doing::Resting) => (Posture::Low, "resting"),
            Some(Doing::Dormant) => (Posture::Curled, "dormant"),
            Some(Doing::Dead) => return,
        };
        let figure = Figure::of(doc, pose);
        out.push(Wildlife {
            name: view::named(view.session, id).unwrap_or_else(|| life.lineage.clone()),
            at,
            site,
            count,
            doing: doing.into(),
            outlines: figure
                .outlines
                .into_iter()
                .map(|part| part.map(|point| point.map(|v| (v * 1024.).round() as i16)))
                .collect(),
        });
    };
    for (&id, resident) in &sim.state().spatial_poses {
        let at = resident.pose.at;
        if resident.site == view.site && (gm || cx.cut.visible.shows(id) && view.sees(volume, at)) {
            draw(id, view.site, at, 1, None);
        }
    }
    if gm {
        let near = view::neighbours(view.session, cx, view.site)
            .into_iter()
            .flatten()
            .collect();
        let side = sim.atlas()?.footprint.side as i64;
        for (site, bands) in sim.bands_in(&near)? {
            for band in bands {
                let [x, z] = band.at.map(|v| i64::from(v) * side / 65536);
                draw(band.first, site, [x, 0, z], band.count, Some(band.doing));
            }
        }
    }
    Ok(out)
}
