// SPDX-License-Identifier: MPL-2.0
use super::*;
use cosmograph::{generate::Adaptations, spatial::BirthMedium};

fn alter(p: &mut Panel, change: impl FnOnce(&mut Adaptations)) -> Result<(), String> {
    let lineage = p
        .lineage
        .strip_prefix("lineage:")
        .and_then(|id| id.parse::<u32>().ok())
        .ok_or("Choose a body lineage")?;
    let density = p
        .draft
        .density
        .as_mut()
        .ok_or("This template specifies a fixed population")?;
    let traits = density
        .edits
        .entry(p.lineage.clone())
        .or_insert_with(|| Adaptations::draw(p.draft.seed, lineage));
    change(traits);
    Ok(())
}

pub(super) fn show(p: &Panel, out: &mut Vec<Child>) {
    let Some(index) = p
        .lineage
        .strip_prefix("lineage:")
        .and_then(|id| id.parse::<u32>().ok())
    else {
        return;
    };
    let Some(line) = p.session.sim.genesis().lineages.get(&p.lineage) else {
        return;
    };
    if Adaptations::from_traits(&line.traits).is_none() {
        return;
    }
    let Some(body) = p.draft.adaptations(index) else {
        return;
    };
    let habitat = match (body.suitable(false), body.suitable(true)) {
        (true, true) => "dry and submerged ground",
        (true, false) => "dry ground",
        (false, true) => "submerged ground",
        _ => "none · this lineage will have no founders",
    };
    let exchange = match body.exchange {
        BirthMedium::Air => "air",
        BirthMedium::Water => "water",
        BirthMedium::AirOrWater => "both",
    };
    out.push(row(vec![
        action(format!("Gas exchange: {exchange}"), |p| {
            alter(p, |a| {
                a.exchange = match a.exchange {
                    BirthMedium::Air => BirthMedium::Water,
                    BirthMedium::Water => BirthMedium::AirOrWater,
                    BirthMedium::AirOrWater => BirthMedium::Air,
                }
            })
        }),
        action(
            if body.needs_buoyancy {
                "Requires buoyancy"
            } else {
                "Self-supporting"
            },
            |p| alter(p, |a| a.needs_buoyancy = !a.needs_buoyancy),
        ),
        action(
            if body.tolerates_immersion {
                "Tolerates immersion"
            } else {
                "Cannot stay submerged"
            },
            |p| alter(p, |a| a.tolerates_immersion = !a.tolerates_immersion),
        ),
    ]));
    let count: u64 = p
        .session
        .sim
        .genesis()
        .population
        .groups
        .values()
        .filter(|g| g.entity.lineage == p.lineage)
        .map(|g| g.count)
        .sum();
    out.push(words(format!(
        "Suitable habitat: {habitat} · {count} founders in last projection"
    )));
}
