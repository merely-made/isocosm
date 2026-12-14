// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;
use super::super::diagram;
use cosmograph::rules::Facing;

pub(super) fn show(p: &Panel, out: &mut Vec<Child>) {
    out.push(heading("Lineages"));
    let genesis = p.session.sim.genesis();
    let mut lines = Vec::new();
    let mut all:Vec<_>=genesis.lineages.iter().filter_map(|(k,l)|Some((k.strip_prefix("lineage:")?.parse::<u32>().ok()?,k,l))).collect();
    all.sort_by_key(|(i,_,_)|*i);
    let pages=all.len().div_ceil(6);
    if pages>1 {out.push(row(vec![
        action("Previous lineages",move |p|{p.lineage_page=p.lineage_page.saturating_sub(1);Ok(())}),
        words(format!("Lineages · page {} of {pages}",p.lineage_page+1)),
        action("Next lineages",move |p|{p.lineage_page=(p.lineage_page+1).min(pages-1);Ok(())}),
    ]));}
    for (_,key,line) in all.into_iter().skip(p.lineage_page*6).take(6) {
        let key = key.clone();
        lines.push(action(
            format!("{} · {}", key, small(&line.kingdom)),
            move |p| {
                p.lineage.clone_from(&key);
                p.run = 0;
                p.bank_page = 0;
                Ok(())
            },
        ));
    }
    out.push(row(lines));
    if let Some(played) = p.draft.played
        && p.generated_maps.contains_key(&p.lineage)
        && let Some(index) = p.lineage.strip_prefix("lineage:").and_then(|s| s.parse::<u32>().ok())
    {
        if played.lineage == index {
            out.push(words(format!("You can direct members of {} in this founding.", p.lineage)));
        } else {
            out.push(row(vec![
                words(format!("Played lineage · lineage:{}", played.lineage)),
                action("Play this lineage", move |p| {
                    if let Some(played) = &mut p.draft.played { played.lineage = index; }
                    Ok(())
                }),
            ]));
        }
    }
    out.push(row(vec![
        input("Body map path", |b| &mut b.founding.as_mut().unwrap().path),
        action("Load body map", Panel::load_map),
    ]));
    let Some(map) = p.map() else {
        if let Some(line)=genesis.lineages.get(&p.lineage) {
            if line.kingdom=="kingdom:world" || line.kingdom=="kingdom:micro" {
                if let Some(body)=p.habitats.get(&p.lineage) {
                    out.push(words(format!("{} shapes the ground across up to {} borders. Edit its terrain recipe in World conditions.",p.lineage,body.reach)));
                    return;
                }
                let facts=line.traits.iter().map(|s|small(s)).collect::<Vec<_>>().join(", ");
                let habitat=if line.kingdom=="kingdom:world" {"World-class habitat"}else{"Microbial surface"};
                out.push(words(format!("{} · {habitat} · {facts}",p.lineage)));
                return;
            }
        }
        out.push(words(format!("{} uses its generated anatomy.", p.lineage)));
        if genesis.lineages.get(&p.lineage).is_some_and(|l| {
            matches!(
                l.kingdom.as_str(),
                "kingdom:flora" | "kingdom:fauna" | "kingdom:myco"
            )
        }) && p.draft.bodies.is_some()
        {
            out.push(row(vec![action("Create body map", |p| {
                p.add_map();
                Ok(())
            })]));
        }
        return;
    };
    out.push(heading(format!("{} · body map", p.lineage)));
    // What a grown body of this recipe does, read off the body: its
    // kingdom is what it was drawn as and decides none of it.
    if let Some(line) = genesis.lineages.get(&p.lineage)
        && let Some(development) = &line.development
        && let Ok(sheet) = cosmograph::lineage::sheet::of(&genesis.rules, &genesis.lineages, &p.lineage, development)
    {
        use cosmograph::process::FeedingMode;
        let mut does = Vec::new();
        if sheet.functions.get("function:fix").is_some_and(|cells| *cells > 0) {
            does.push("fixes light".to_owned());
        }
        does.extend(match sheet.feeding {
            FeedingMode::Grazer => Some("eats living plants".to_owned()),
            FeedingMode::Predator => Some("eats living flesh".to_owned()),
            FeedingMode::Omnivore => Some("eats living plants and flesh".to_owned()),
            FeedingMode::Scavenger => Some("eats the dead".to_owned()),
            FeedingMode::Producer => None,
        });
        if sheet.functions.get("function:sense").is_some_and(|cells| *cells > 0) {
            does.push("senses the sites around it".to_owned());
        }
        does.extend(sheet.emits.iter().map(|good| format!("gives off {good}")));
        does.extend(sheet.admits.iter().map(|good| format!("takes up {good}")));
        out.push(words(format!("{} · {} mg grown · {}", small(&line.kingdom), sheet.mass, does.join(" · "))));
    }
    if let Some(policy) = genesis.lineages.get(&p.lineage).and_then(|line| line.policy.as_ref()) {
        let mind = cosmograph::directing::policy::Leaning::of(&genesis.rules, policy);
        out.push(words(format!("Mind · {}", mesocosm_views::mind_words(&mind))));
    }
    for rule in &map.grammar.rules {
        out.push(words(growth::describe(rule)));
    }
    if let Some(graph) = diagram::view(p) {
        out.push(graph);
    }
    out.push(words(
        "Select a run to edit it. Drag a branch around its parent to change its growth direction.",
    ));
    let runs = &map.grammar.seed;
    let mut nodes = Vec::new();
    for (i, r) in runs.iter().enumerate() {
        let parent = r.parent.map(usize::from).or_else(|| i.checked_sub(1));
        let attachment = parent.map_or("root".into(), |a| {
            format!("{:?} of run {}", r.facing, a + 1)
        });
        let tissue = r
            .bears
            .as_ref()
            .map(|k| map.regions.get(k).unwrap_or(k))
            .map_or(String::new(), |k| format!(" + {}", small(k)));
        nodes.push(action(
            format!(
                "Run {} · {}{} · {attachment}",
                i + 1,
                small(&r.segment),
                tissue
            ),
            move |p| {
                p.run = i;
                p.bank_page = 0;
                Ok(())
            },
        ));
    }
    out.push(row(nodes));
    let run = &runs[p.run];
    let repeat = map
        .grammar
        .rules
        .iter()
        .find_map(|r| match r {
            cosmograph::rules::Rule::Repeat { tagma, by } if usize::from(*tagma) == p.run => {
                Some(*by)
            },
            _ => None,
        })
        .unwrap_or(0);
    out.push(heading(format!("Run {} · development", p.run + 1)));
    out.push(words(format!("{} seed segments · {repeat} added by repeat · segment variation ±{} · borne tissue faces {:?}",
        run.segments, run.variance.unwrap_or(map.variance), run.socket)));
    out.push(row(vec![
        action("Add branch here", |p| {
            let i = p.run;
            p.run = p.map_mut().branch_from(i)?;
            Ok(())
        }),
        action("Increase repeat", |p| {
            p.repeat(true);
            Ok(())
        }),
        action("Decrease repeat", |p| {
            p.repeat(false);
            Ok(())
        }),
        action("Change variation", |p| {
            let i = p.run;
            let map = p.map_mut();
            let v = map.grammar.seed[i].variance.unwrap_or(map.variance);
            map.grammar.seed[i].variance = Some(if v >= 3 { 0 } else { v + 1 });
            Ok(())
        }),
        action("Turn tissue socket", |p| {
            let i = p.run;
            let r = &mut p.map_mut().grammar.seed[i];
            r.socket = next_facing(r.socket);
            Ok(())
        }),
    ]));
    let odds = map.absence;
    out.push(row(vec![
        words(format!(
            "Optional appendages omitted on {} of {} draws",
            odds[0], odds[1]
        )),
        action("Change presence odds", |p| {
            let map = p.map_mut();
            map.absence = match map.absence {
                [0, 1] => [1, 4],
                [1, 4] => [1, 2],
                [1, 2] => [3, 4],
                [3, 4] => [1, 1],
                _ => [0, 1],
            };
            Ok(())
        }),
        action("Turn branch", |p| {
            let i = p.run;
            if i == 0 {
                return Err("Choose a branch attached to the root.".into());
            }
            let r = &mut p.map_mut().grammar.seed[i];
            r.facing = next_facing(r.facing);
            Ok(())
        }),
    ]));
    out.push(heading("Tissue and traits"));
    let chosen = run
        .bears
        .as_deref()
        .map(|k| map.regions.get(k).map_or(k, String::as_str));
    if let Some(k) = chosen {
        let info = cosmograph::catalog::catalog().part_by_key(k);
        out.push(words(info.map_or_else(
            || format!("Attached tissue · {}", small(k)),
            |part| {
                format!(
                    "{} · {} mg · {} · {}",
                    small(k),
                    part.cost_mg,
                    small(&part.process),
                    part.traits.join(", ")
                )
            },
        )));
    }
    let mut bank: Vec<String> = cosmograph::bodied::default_kinds()
        .into_keys()
        .filter(|key| genesis.rules.kinds.contains_key(key))
        .collect();
    if let (Some(rep), Some(line)) = (&genesis.rules.repertoire, genesis.lineages.get(&p.lineage)) {
        bank.extend(
            rep.kinds
                .iter()
                .filter(|(kind, entry)| entry.root_of.is_none() && rep.reaches(&line.kingdom, kind))
                .map(|(_, entry)| entry.part.clone()),
        );
    }
    let last = bank.len().saturating_sub(1) / 8;
    let page = p.bank_page.min(last);
    let mut choices: Vec<_> = bank
        .into_iter()
        .skip(page * 8)
        .take(8)
        .map(|k| {
            action(format!("Attach {}", small(&k)), move |p| {
                p.bind(k.clone());
                Ok(())
            })
        })
        .collect();
    if page > 0 {
        choices.push(action("Previous tissues", move |p| {
            p.bank_page = page - 1;
            Ok(())
        }));
    }
    if page < last {
        choices.push(action("More tissues", move |p| {
            p.bank_page = page + 1;
            Ok(())
        }));
    }
    out.push(row(choices));
}

fn next_facing(facing: Facing) -> Facing {
    match facing {
        Facing::Above => Facing::Right,
        Facing::Right => Facing::Below,
        Facing::Below => Facing::Left,
        Facing::Left => Facing::Front,
        Facing::Front => Facing::Back,
        Facing::Back => Facing::Above,
    }
}
