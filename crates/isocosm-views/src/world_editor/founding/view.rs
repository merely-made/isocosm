// SPDX-License-Identifier: MPL-2.0
use super::{UiState, Child, Entry, Page, Panel, Version};
use crate::world_editor::{button, input};
use cambium::{clickable, el, focusable, text};

mod adaptations;
mod anatomy;
mod growth;
mod worldgen;

fn action(
    label: impl Into<String>,
    act: impl Fn(&mut Panel) -> Result<(), String> + 'static,
) -> Child {
    let label = label.into();
    Box::new(focusable(clickable(
        el("button", text(label.clone())).attr("aria-label", label),
        move |ui: &mut UiState, _| {
            if let Some(p) = &mut ui.founding {
                p.notice = act(p).err().unwrap_or_default();
            }
        },
    )))
}
fn row(items: Vec<Child>) -> Child {
    Box::new(el("div", items).attr("class", "toolbar author-row"))
}
fn words(t: impl Into<String>) -> Child {
    Box::new(el("p", text(t.into())))
}
fn heading(t: impl Into<String>) -> Child {
    Box::new(el("h2", text(t.into())))
}
fn small(t: &str) -> &str {
    t.split_once(':').map_or(t, |(_, name)| name)
}

pub(in crate::world_editor) fn view(p: &Panel) -> Child {
    let mut content: Vec<Child> = vec![
        Box::new(el("h1", text("Found a world"))),
        row(vec![
            button("Back", |ui| { ui.founding = None; }),
            action("World conditions", |p| {
                p.page = Page::World;
                Ok(())
            }),
            action("Lineage body maps", |p| {
                p.page = Page::Body;
                Ok(())
            }),
            action("Project founding", Panel::project),
        ]),
    ];
    if p.draft.map.is_some() { content.push(words(p.flooded.clone())); }
    if matches!(p.page, Page::World | Page::Body) {
        content.push(row(vec![action("Compare edit", Panel::compare_edit)]));
    }
    match p.page {
        Page::World => world(p, &mut content),
        Page::Body => anatomy::show(p, &mut content),
        Page::Watch => watch(p, &mut content),
        Page::Play => deployment(p, &mut content),
    }
    if !p.notice.is_empty() {
        content.push(Box::new(
            el("p", text(p.notice.clone())).attr("role", "status"),
        ));
    }
    Box::new(el("div", content).attr("class", "authoring"))
}

fn world(p: &Panel, out: &mut Vec<Child>) {
    out.push(heading("World conditions"));
    if p.draft.composed() {
        out.push(row(vec![action("Find a persistent ecology", Panel::search)]));
        if let Some(summary) = p.candidate() {
            out.push(words(summary));
            out.push(row(vec![action("Open suggested world", Panel::open_candidate)]));
        } else {
            for message in p.outlook_words() { out.push(words(message)); }
        }
    }
    worldgen::settings(p,out);
    if let Some(density) = &p.draft.density {
        let last = &p.session.sim.genesis().population;
        let founders: u64 = last.groups.values()
            .filter(|group| matches!(group.entity.provenance, cosmograph::schema::Provenance::Born(_)))
            .map(|group| group.count).sum();
        let unit = p.draft.base_unit_micrometres as f64 / 1_000_000.;
        out.push(words(format!(
            "Bodies per {} suitable columns ({:.4} m²) · last projection: {founders} bodies · habitat sampled at founding",
            density.columns, density.columns as f64 * unit * unit
        )));
    }
    out.push(row(vec![
        input("World seed", |b| &mut b.founding.as_mut().unwrap().seed),
        input(if p.draft.density.is_some() { "Founding density" } else { "Starting body population" }, |b| {
            &mut b.founding.as_mut().unwrap().population
        }),
        input("Founder cohort size", |b| {
            &mut b.founding.as_mut().unwrap().cohort
        }),
        input("Minimum stock", |b| {
            &mut b.founding.as_mut().unwrap().stock_min
        }),
        input("Maximum stock", |b| {
            &mut b.founding.as_mut().unwrap().stock_max
        }),
    ]));
    out.push(row(vec![
        action("Change climate", |p| {
            p.next_preset();
            Ok(())
        }),
        words(p.draft.preset.map_or("Seeded climate".into(), |c| {
            format!("{} · {}", c.name(), c.question())
        })),
    ]));
    if let Some(cosmograph::map::Layout::Grid(grid)) = &p.draft.map {
        out.push(row(vec![
            words(format!(
                "{} · {} sites · {} lineages · sea height in cells from datum",
                small(&grid.shape),
                p.draft.sites,
                p.draft.lineages,
            )),
            input("Sea height", |b| &mut b.founding.as_mut().unwrap().sea_height),
            action(
                if grid.shape == "shape:sphere" {
                    "Use a plane"
                } else {
                    "Use a planet"
                },
                |p| {
                    p.change_outline();
                    Ok(())
                },
            ),
        ]));
        out.push(row(vec![
            input("Sites across", |b| &mut b.founding.as_mut().unwrap().columns),
            input("Sites deep", |b| &mut b.founding.as_mut().unwrap().rows),
            words(format!("{} × {} cells", u64::from(grid.width) * grid.side, u64::from(grid.height) * grid.side)),
        ]));
        let millimetres = grid.side as f64 * p.draft.base_unit_micrometres as f64 / 1000.0;
        out.push(row(vec![
            words(format!("Site width {millimetres} mm")),
            action("Double site width", |p| {
                if let Some(cosmograph::map::Layout::Grid(g)) = &mut p.draft.map {
                    g.side = (g.side * 2).min(cosmograph::map::SITE_SIDE);
                }
                Ok(())
            }),
            action("Halve site width", |p| {
                if let Some(cosmograph::map::Layout::Grid(g)) = &mut p.draft.map {
                    g.side = (g.side / 32).max(1) * 16;
                }
                Ok(())
            }),
        ]));
    } else {
        out.push(words(format!(
            "{} sites · {} lineages",
            p.draft.sites, p.draft.lineages
        )));
    }
    out.push(heading("Found from your own template"));
    out.push(row(vec![
        input("Template or save path", |b| {
            &mut b.founding.as_mut().unwrap().path
        }),
        action("Load template", Panel::load),
        action("Reopen projection", Panel::reopen),
    ]));
    out.push(words("Load a Cosmograph founding, edit its lineages, then project the world. Saving a projection also saves its editable template."));
}

fn watch(p: &Panel, out: &mut Vec<Child>) {
    let state = p.session.sim.state();
    let rules = &p.session.sim.genesis().rules;
    out.push(heading(format!(
        "Seed {} · tick {}",
        p.session.sim.genesis().seed,
        state.tick
    )));
    let move_time = |label, delta: i64| {
        action(label, move |p| {
            p.seek(p.session.sim.state().tick.saturating_add_signed(delta))
        })
    };
    out.push(row(vec![
        action(
            if p.playing() {
                "Pause time"
            } else {
                "Watch time pass"
            },
            |p| {
                p.next_tick = if p.playing() {
                    None
                } else {
                    Some(std::time::Instant::now())
                };
                Ok(())
            },
        ),
        move_time("Back 12 ticks", -12),
        move_time("Back one tick", -1),
        move_time("Advance one tick", 1),
        move_time("Advance 12 ticks", 12),
        button(
            if p.original.is_some() {
                "Save edited"
            } else {
                "Save projection"
            },
            |b| {
                if let Err(e) = b.store_projection(Version::Edited, Entry::Save) {
                    b.founding.as_mut().unwrap().notice = e;
                }
            },
        ),
        button(
            if p.original.is_some() {
                "Watch edited"
            } else {
                "Watch this world"
            },
            |b| {
                if let Err(e) = b.store_projection(Version::Edited, Entry::Watch) {
                    b.founding.as_mut().unwrap().notice = e;
                }
            },
        ),
        action(if p.original.is_some() { "Play edited" } else { "Play this world" }, |p| {
            p.next_tick = None;
            p.page = Page::Play;
            Ok(())
        }),
    ]));
    if let Err(reason) = &p.entry.range {
        out.push(words(format!("Play unavailable: {reason}")));
    }
    worldgen::atlas(p,out);
    let (previous,next) = if let Some(grid) = p.session.sim.genesis().grid() {
        let count=u64::from(grid.width)*u64::from(grid.height);
        ((p.site + count - 1) % count, (p.site + 1) % count)
    } else {
        let sites: Vec<_> = state.sites.keys().copied().collect();
        let index = sites.iter().position(|s| *s == p.site).unwrap_or(0);
        (sites[(index + sites.len() - 1) % sites.len()], sites[(index + 1) % sites.len()])
    };
    out.push(row(vec![
        action("Previous site", move |p| {
            p.select_site(previous);
            Ok(())
        }),
        heading(p.session.sim.genesis().address(p.site)
            .map_or_else(|| format!("Site {}", p.site), |a| format!("Site {} · {a}", p.site))),
        action("Next site", move |p| {
            p.select_site(next);
            Ok(())
        }),
    ]));
    let mut forecast = vec![action("Forecast this ecology", Panel::forecast), action("Visit selected lineage", Panel::visit_lineage), words(format!("Selected {}", p.lineage))];
    if let Some((_, specimen)) = p.specimen()
        && specimen.lineage != p.lineage
    {
        let lineage = specimen.lineage.clone();
        forecast.push(action(format!("Select {}", lineage), move |p| {
            p.lineage.clone_from(&lineage);
            p.run = 0;
            Ok(())
        }));
    }
    out.push(row(forecast));
    for line in p.outlook_words() {
        out.push(words(line));
    }
    if let Some(original) = &p.original {
        super::comparison::display(original, &p.session, p.site, out);
        out.push(row(vec![
            button("Save original", |b| {
                if let Err(e) = b.store_projection(Version::Original, Entry::Save) {
                    b.founding.as_mut().unwrap().notice = e;
                }
            }),
            button("Watch original", |b| {
                if let Err(e) = b.store_projection(Version::Original, Entry::Watch) {
                    b.founding.as_mut().unwrap().notice = e;
                }
            }),
        ]));
    }
    if let Ok(site) = p.session.sim.site(p.site) {
        if let Some(skel)=&p.session.sim.genesis().rules.skeleton {
            out.push(words(format!("Ground elevation {} · relief {} · water level {}",
                site.conditions[&skel.elevation],site.conditions[&skel.relief],site.conditions[&skel.water])));
        }
        for (k,n) in &site.conditions {
            if let Some(id)=k.strip_prefix("habitat:body-") && let Some(body)=p.habitats.get(&format!("lineage:{id}")) {
                let [elevation,relief,water]=body.contribution(*n);
                out.push(words(format!("World-class lineage {id} here · elevation {elevation:+} · relief {relief:+} · water level {water:+}")));
            }
        }
        for (k,n) in &site.accounts {
            if state.spreads.identities.contains(&cosmograph::spread::Identity::Surface(k.clone())) {
                out.push(words(format!("Microbial surface {k} · {n} mg here")));
            }
        }
        out.push(words(format!(
            "Soil {} · light {}",
            site.accounts.get("world:soil").unwrap_or(&0),
            site.accounts.get("sim:energy").unwrap_or(&0)
        )));
    }
    if let Some((id, body)) = p.specimen() {
        out.push(row(vec![
            heading(format!(
                "Specimen #{id} · {} · {} · {}",
                body.lineage,
                if body.alive { "living" } else { "dead" },
                body.resident_site()
                    .map_or_else(|| "travelling".into(), |s| format!("site {s}"))
            )),
            action("Next specimen", |p| {
                p.next_specimen();
                Ok(())
            }),
        ]));
        if let Some(parent)=state.relations.iter().find(|r|r.subject==id && r.kind=="sim:parent") {
            out.push(words(format!("Born at tick {} · parent #{}",body.born,parent.object)));
        }
        if let Some(graph) = super::diagram::view(p) {
            out.push(graph);
        }
        let mut processes = std::collections::BTreeMap::new();
        for flow in &p.flows {
            let cosmograph::flows::MadeBy::Process(key) = &flow.made_by else {
                continue;
            };
            if flow.from.1 == cosmograph::ecology::IN_PASSAGE && flow.to.1 == flow.from.1
                && !flow.internal()
                && let (Some(payer), Some(drawer)) = (flow.from.0.body(), flow.to.0.body())
                && (id == payer || id == drawer)
            {
                let bodies = (state.population.get(payer), state.population.get(drawer));
                let terms = match bodies {
                    (Some(a), Some(b)) => cosmograph::ecology::bargain(rules, a, b),
                    _ => None,
                };
                let [paid, drawn] = terms.map_or_else(
                    || ["tissue".to_owned(), "what the ground holds".to_owned()],
                    |legs| legs.map(|goods| goods.join(" or ")),
                );
                out.push(words(format!(
                    "#{payer} paid #{drawer} {} mg in {paid} for {drawn} at tick {}",
                    flow.amount, flow.tick,
                )));
            }
            for (end, direction) in [(flow.from.0, "out"), (flow.to.0, "in")] {
                if end
                    .body()
                    .is_some_and(|first| id >= first && id - first < flow.count)
                {
                    *processes.entry((key, direction)).or_insert(0u128) += u128::from(flow.amount);
                }
            }
        }
        for ((key, direction), amount) in processes {
            out.push(words(format!("#{id} · {key} · {amount} mg {direction}")));
        }
        let mut partners = std::collections::BTreeMap::new();
        for group in state.population.groups.values() {
            let other = &group.entity;
            if !other.alive || other.lineage == body.lineage || other.resident_site() != Some(p.site) {
                continue;
            }
            if let Some([paid, drawn]) = cosmograph::ecology::bargain(rules, body, other) {
                partners.entry((&other.lineage, true)).or_insert_with(|| format!(
                    "Could pay {} in {} for {}", other.lineage, paid.join(" or "), drawn.join(" or ")));
            }
            if let Some([paid, drawn]) = cosmograph::ecology::bargain(rules, other, body) {
                partners.entry((&other.lineage, false)).or_insert_with(|| format!(
                    "Could draw {} for {}, paid in {}", drawn.join(" or "), other.lineage, paid.join(" or ")));
            }
        }
        for line in partners.into_values() {
            out.push(words(line));
        }
        if let Some(id) = p.part_id.and_then(|n| u32::try_from(n).ok())
            && let Some(part) = body.parts.get(&cosmograph::schema::PartId(id))
        {
            let cells = part
                .cells
                .iter()
                .map(|(k, v)| format!("{v} {}", small(k)))
                .collect::<Vec<_>>();
            out.push(words(format!("Part {id} · {}", cells.join(", "))));
            let part_id=cosmograph::schema::PartId(id);
            if let Some([run,seg,slot])=body.situs(part_id)
                && part.graft_origin.is_none()
                && let Some(dev)=state.lineages.get(&body.lineage).and_then(|l|l.development.as_ref())
                && let Some(run)=dev.recipe.tagmata.get(usize::from(run))
                && (slot==0 || run.chain.is_empty())
                && let Some(kind)=run.kind_at(seg,slot)
                && let Some(bank)=&p.session.sim.genesis().rules.repertoire {
                let suffix=format!("-port-{}",body.lineage.trim_start_matches("lineage:"));
                if let Some(entry)=bank.kinds.get(kind.strip_suffix(&suffix).unwrap_or(&kind))
                    && let Some(named)=cosmograph::catalog::catalog().part_by_key(&entry.part) {
                    out.push(words(format!("Lineage recipe · {} · {}",small(&named.key),named.traits.join(", "))));
                }
            }
            if body.lives(part_id)
                && let Some(port)=cosmograph::mosaic::ports::active(part) {
                let goods=rules.repertoire.as_ref().map_or(&[][..],|r|&r.goods);
                let abilities=super::organ_reading(port,goods);
                if !abilities.is_empty(){out.push(words(abilities.join(" · ")));}
            }
        }
    }
    let mut forms = std::collections::BTreeMap::new();
    for group in state.population.groups.values() {
        let e = &group.entity;
        if e.resident_site() != Some(p.site) || !e.lineage.starts_with("lineage:") {
            continue;
        }
        let counts = forms
            .entry((&e.lineage, &e.soma, &e.absent))
            .or_insert([0u64; 3]);
        if e.alive {
            counts[0] += group.count;
            if e.born > 0 {
                counts[1] += group.count;
            }
        } else {
            counts[2] += group.count;
        }
    }
    out.push(heading("Inhabitants"));
    for ((line, runs, absent), [living, young, dead]) in forms {
        let build = if runs.is_empty() {
            "unmapped".into()
        } else {
            let lengths = runs.iter().map(u8::to_string).collect::<Vec<_>>().join("/");
            let missing = absent
                .iter()
                .map(|(run, seg)| format!("{}.{}", u16::from(*run) + 1, u16::from(*seg) + 1))
                .collect::<Vec<_>>()
                .join(", ");
            if missing.is_empty() {
                format!("segments {lengths}")
            } else {
                format!("segments {lengths}, absent organs {missing}")
            }
        };
        out.push(words(format!("{line} · {build} · {living} living · {young} born since founding and alive · {dead} dead here")));
    }
    if state.tick > 0 {
        out.push(heading("Matter moved this tick"));
        match p.transfers.get(&p.site) {
            Some(moves) => {
                for (process, amount) in moves {
                    out.push(words(format!("{process} · {amount} mg")));
                }
            },
            None => out.push(words("No matter moved at this site this tick.")),
        }
    }
}

fn deployment(p: &Panel, out: &mut Vec<Child>) {
    out.push(row(vec![
        action("Back to projection", |p| { p.page = Page::Watch; Ok(()) }),
        action("Use quick start", |p| {
            p.entry.site = None;
            p.entry.member = None;
            p.entry.selected.clear();
            Ok(())
        }),
    ]));
    let choice = &p.entry;
    let start = match &choice.range {
        Ok(start) => start,
        Err(why) => { out.push(words(format!("Play unavailable: {why}"))); return; }
    };
    let homes = &start.homes;
    let total = homes.values().map(|h| h.residents).sum::<u64>();
    out.push(heading(format!("{} · {total} residents at {} sites", start.lineage, homes.len())));
    out.push(words("Choose a home. Your members can report what they sense once you enter."));
    let page = choice.page;
    let pages = homes.len().div_ceil(8).max(1);
    if pages > 1 {
        out.push(row(vec![
            action("Previous homes", move |p| { p.entry.page = (page + pages - 1) % pages; Ok(()) }),
            words(format!("{} / {pages}", page + 1)),
            action("Next homes", move |p| { p.entry.page = (page + 1) % pages; Ok(()) }),
        ]));
    }
    let mut sites = Vec::new();
    for (&id, home) in homes.iter().skip(page * 8).take(8) {
        sites.push(action(format!("Site {id} · {} here", home.residents), move |p| {
            p.select_site(id);
            Ok(())
        }));
        if sites.len() == 4 { out.push(row(std::mem::take(&mut sites))); }
    }
    if !sites.is_empty() { out.push(row(sites)); }
    let label = if let Some(site) = choice.site {
        let here = p.session.sim.genesis().address(site).map(|a| format!(" · {a}")).unwrap_or_default();
        out.push(heading(format!("Site {site}{here}")));
        let residents = match start.residents(site) {
            Ok(ids) => ids,
            Err(why) => { out.push(words(why)); return; }
        };
        let number = homes[&site].residents;
        let noun = if number == 1 { "resident" } else { "residents" };
        out.push(words(format!("{number} {noun} · {} available to deploy", residents.len())));
        for group in residents.iter().copied().collect::<Vec<_>>().chunks(6) {
            out.push(row(group.iter().map(|&id| {
                let verb = if choice.selected.contains(&id) { "Remove" } else { "Add" };
                action(format!("{verb} {id}"), move |p| { p.entry.toggle(id); Ok(()) })
            }).collect()));
        }
        if choice.member.is_none() && !residents.is_empty() {
            out.push(words("Add one or more residents to begin an expedition."));
            return;
        }
        if let Some(id) = choice.member {
            if choice.selected.len() > 1 {
                let next = choice.selected.iter().copied().find(|&i| i > id)
                    .unwrap_or_else(|| *choice.selected.first().unwrap());
                out.push(row(vec![action("Next camera focus", move |p| {
                    p.entry.member = Some(next);
                    Ok(())
                })]));
            }
            out.push(words(format!("Deploy {} at site {site}. Follow member {id}.", choice.selected.len())));
            "Begin expedition"
        } else {
            out.push(words("Nobody has a stand here. Choose another home to deploy."));
            "Watch this home"
        }
    } else if let Some(id) = start.quick {
        out.push(words(format!("Quick Play follows member {id} at site {}.", start.home_of(id).unwrap())));
        "Quick Play"
    } else {
        out.push(words("Nobody has a stand. You can still watch the lineage."));
        "Watch lineage"
    };
    out.push(row(vec![button(label, |b| {
        if let Err(e) = b.store_projection(Version::Edited, Entry::Play) {
            b.founding.as_mut().unwrap().notice = e;
        }
    })]));
}
