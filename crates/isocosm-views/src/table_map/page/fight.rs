use super::*;
use isocosm_core::table_sheet::{FIGHT_VALUE, FightView};

struct Ending {
    projection: String,
    card: String,
    action: String,
    cut: (u64, u64),
}

fn held(ui: &UiState) -> Option<(FightView, Option<Ending>)> {
    let (fight, at) = ui.vtt_projections.iter().find_map(|view| {
        view.cards.iter().find_map(|card| {
            let value = card.values.iter().find(|value| value.label == FIGHT_VALUE)?;
            let fight: FightView = serde_json::from_str(&value.value).ok()?;
            Some((fight, card.id.as_str()))
        })
    })?;
    let ends = ui.vtt_projections.iter().flat_map(|view| {
        view.cards.iter().flat_map(move |card| {
            let ending = card.actions.iter().filter(|action| action.id.ends_with("end-turn"));
            ending.map(move |action| (view, card, action))
        })
    });
    let ending = ends
        .min_by_key(|(_, card, _)| card.id != at)
        .map(|(view, card, action)| Ending {
            projection: view.id.clone(),
            card: card.id.clone(),
            action: action.id.clone(),
            cut: (view.epoch, view.revision),
        });
    Some((fight, ending))
}

pub(super) fn strip(ui: &UiState, shown: &Shown) -> Option<UiChild> {
    let (fight, ending) = held(ui)?;
    if fight.order.is_empty() {
        return None;
    }
    let mut out = vec![line("map-fight-head", format!("Round {}", fight.round))];
    for turn in &fight.order {
        let class = if fight.turn == Some(turn.body) {
            "map-fighter map-fighter-turn"
        } else if turn.down {
            "map-fighter map-fighter-down"
        } else {
            "map-fighter"
        };
        let words = if turn.down {
            format!("{} (down)", turn.name)
        } else {
            turn.name.clone()
        };
        out.push(line(class, words));
    }
    if let Some(turn) = fight.order.iter().find(|turn| fight.turn == Some(turn.body)) {
        let me = shown.map.me;
        let mine = shown.person(turn.body).is_some_and(|person| person.players.contains(&me));
        let whose = if mine { "Your turn".to_owned() } else { format!("{}'s turn", turn.name) };
        out.push(line("map-fight-head", whose));
        if !turn.left.is_empty() {
            out.push(line("map-fight-left", crate::vtt_page::plain_words(&turn.left)));
        }
    }
    if let Some(end) = ending {
        out.push(go("End turn", move |ui| {
            ui.press_vtt_action(&end.projection, &end.card, &end.action, end.cut);
        }));
    }
    let class = match sheet::open(ui, shown) {
        Some(_) => "map-fight map-fight-narrow",
        None => "map-fight",
    };
    Some(Box::new(el("div", out).attr("class", class)))
}
