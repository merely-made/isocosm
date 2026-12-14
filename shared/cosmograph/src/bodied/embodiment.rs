// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use super::*;

/// Gives a generated world's flora and fauna their recipes, provisions and
/// life histories, and develops their founders, a cohort sharing a soma and
/// its own matter given to its parts as far as they hold it.
pub(crate) fn embody(g: &mut Genesis, b: &Bodies) -> Result<()> {
    embody_within(g, b, None)
}

/// A world-time founding may supply the bounds for its producer-only bodies.
pub(crate) fn embody_within(
    g: &mut Genesis,
    b: &Bodies,
    plants: Option<crate::ecology::world_time::Plants>,
) -> Result<()> {
    let root_stores = !g.rules.root_stores.is_empty();
    let aligned_food = root_stores && g.founding.as_ref().is_some_and(|f| f.web == crate::ecology::Web::Diets);
    let bounded;
    let b = if root_stores { bounded = rooted::bounds(b); &bounded } else { b };
    // The accepted rooted founding turns sensing on. Recheck the effective
    // bounds so an older, nonsensing input with unset smell fails cleanly.
    b.check()?;
    if root_stores && let Some(founding) = &mut g.founding {
        founding.bodies = Some(b.clone());
    }
    let (mut kinds, authored) = if let Some(name) = &b.founding {
        let sheets = crate::datasheet::sheets();
        let palette = &sheets.founding(name)?.palette;
        (
            {
                let mut kinds = crate::datasheet::native::kinds(palette)?;
                // Native collision/volume frames require positive half-extents.
                // A sheet's zero-width blade becomes the smallest paid solid link,
                // only in this explicit new-world route. Historical kinds stay intact.
                for kind in kinds.values_mut() {
                    kind.half_extent = kind.half_extent.map(|h| h.max(1));
                }
                kinds
            },
            crate::datasheet::native::founding(name)?,
        )
    } else {
        (default_kinds(), roster())
    };
    let maps = g.founding.as_ref().map(|f| &f.body_maps);
    let mut generated=BTreeMap::new();
    if let Some(founding)=g.founding.as_ref() {
        let compose=founding.repertoire.as_ref().is_some_and(|rule|rule.founders);
        if compose || !founding.body_maps.is_empty() {
            g.rules.repertoire=crate::repertoire::declare(founding,&mut kinds)?;
        }
        if compose {
            catalogue::growth::inert(&mut kinds);
        }
        if compose && let Some(lowered)=&g.rules.repertoire {
            generated=catalogue::maps(founding,lowered,&kinds)?;
        }
    }
    let (mut producers, mut consumers) = (0, 0);
    let mut senses = crate::senses::Senses::default();
    let affinity = g.rules.affinity.clone().unwrap_or_default();
    affinity.validate()?;
    let mut added: BTreeMap<Key, BTreeSet<Key>> = BTreeMap::new();
    let mut bodied: BTreeSet<Key> = BTreeSet::new();
    // Kingdom/provenance facts do not change when recipes and life traits
    // are assigned below; keep them available during the mutable line walk.
    let source_lineages = g.lineages.clone();
    for (index, (key, lineage)) in g.lineages.iter_mut().enumerate() {
        let index = if g.founding.as_ref().is_some_and(|f|f.repertoire.as_ref().is_some_and(|r|r.kingdom_draw.is_some())) {
            key.strip_prefix("lineage:").and_then(|n|n.parse().ok()).unwrap_or(index as u64)
        } else { index as u64 };
        let map = maps.and_then(|maps| maps.get(key)).or_else(||generated.get(key));
        // Where kingdoms are drawn a line's living is drawn too, and its
        // body is founded for that living whatever kingdom it is of.
        let living = g.founding.as_ref().filter(|f| !f.forms().is_empty()).map(|f| f.role(index as u32));
        let producer = match (living, lineage.kingdom.as_str()) {
            (Some(role), "kingdom:flora" | "kingdom:fauna" | "kingdom:myco") if plants.is_none() && map.is_some() => {
                role == crate::ecology::Role::Producer
            },
            (_, "kingdom:flora") => true,
            (_, "kingdom:fauna") if plants.is_none() => false,
            (_, "kingdom:myco") if plants.is_none() && map.is_some() => false,
            _ => continue,
        };
        bodied.insert(key.clone());
        let animal = living.map_or(lineage.kingdom == "kingdom:fauna", crate::ecology::Role::consumer);
        if b.sensing && animal {
            // An animal's smell reaches a radius its lineage draws (1071).
            let [s0, s1] = b.smell;
            senses.smell.insert(key.clone(), s0 + crate::draw(g.seed, "smell", &[index]) % (s1 - s0 + 1));
        }
        let (traits, mut clutch, mut anamorphic) = life(g.seed, index, b);
        let varied = (b.proportions && (producer || animal)).then(||
            proportions::drawn(g.seed, index, producer, &traits, &authored)).flatten();
        let mut recipe = match varied {
            Some(recipe) => recipe,
            None => match (producer || animal) && (b.roster || b.founding.is_some()) {
            false => match &plants {
                Some(p) => drawn_within(g.seed, index, producer, b, p.span),
                None => drawn(g.seed, index, producer, b),
            },
            true => {
                let turn = if producer {
                    &mut producers
                } else {
                    &mut consumers
                };
                let of: Vec<_> = authored.iter().filter(|a| a.1 == producer).collect();
                let pick = of[*turn % of.len()].2.clone();
                *turn += 1;
                pick
            },
            },
        };
        let mut grammar = None;
        if let Some(map) = map {
            if producer && (root_stores || plants.is_some()) {
                return Err(format!("{key}: the world-time producer requires its native root recipe"));
            }
            let mut source = map.resolve(&kinds, g.rules.repertoire.as_ref(), &lineage.kingdom)
                .map_err(|why| format!("{key}: {why}"))?;
            recipe = map.recipe(&mut source);
            grammar = Some(source);
        }
        if root_stores && producer {
            recipe = rooted::recipe(g.seed, index, &mut kinds)?;
            anamorphic = false;
            clutch = 1;
        }
        reproducing(&mut kinds, &mut recipe)?;
        if let Some(p) = &plants {
            p.storing(&mut kinds, &mut recipe)?;
        }
        if !producer && map.is_none() {
            proportions::limbs(g.seed, index, b.limb_scale, &mut kinds, &mut recipe)?;
        }
        if animal {
            let seed = if aligned_food {
                let i = key.trim_start_matches("lineage:").parse::<u32>().map_err(|_| "drawn food lineage has no index")?;
                Some(feeding::seed(crate::ecology::Role::of(crate::ecology::Web::Diets, i)))
            } else { None };
            let intake = feeding::declare(&mut kinds, &mut recipe, key, seed)?;
            let feed = format!("ecology:feed-{}", key.trim_start_matches("lineage:"));
            if let Some(mut p) = g.rules.processes.get(&feed).cloned() {
                feeding::configure(&mut p, intake, &g.rules, &source_lineages, aligned_food)?;
                g.rules.processes.insert(feed, p);
                if aligned_food && let Some(birth) = g.rules.processes.get_mut(&format!("ecology:birth-{}", key.trim_start_matches("lineage:"))) {
                    for q in &mut birth.requires {
                        if let Query::MembersPerHead { at_least, per_members, .. } = q {
                            *q = Query::FoodPerHead { feed: format!("ecology:feed-{}", key.trim_start_matches("lineage:")),
                                at_least: *at_least, per_members: *per_members };
                        }
                    }
                }
            }
        }
        if let Some(source) = &mut grammar {
            source.seed = std::mem::take(&mut recipe.tagmata);
            recipe.tagmata = unfold(source).map_err(|why| format!("{key}: {why}"))?;
            if let Some(why) = crate::validation::tagmata(&recipe.tagmata) {
                return Err(format!("{key}: body map unfolds to a recipe that {why}"));
            }
        }
        lineage.traits.extend(traits.iter().cloned());
        added.insert(key.clone(), traits);
        let domain = (crate::draw(g.seed, "domain", &[index]) % u64::from(affinity.domains)) as u16;
        if grammar.is_none() && g.rules.inherited_variation != 0 {
            let generated = crate::inherit::grammar(&recipe);
            recipe.tagmata = crate::rules::unfold(&generated)?;
            grammar = Some(generated);
        }
        lineage.development = Some(Development {
            lexicon: recipe.kinds(),
            recipe,
            policy: Policy::default(),
            domain,
            clutch,
            anamorphic,
            tracts: vec![],
            systems: Default::default(),
            comfort: 0,
            grammar,
        });
        let provision = AccountKind::Matter {
            lineage: key.clone(),
            reserve: false,
            provision: true,
        };
        let name = key.trim_start_matches("lineage:");
        g.rules
            .accounts
            .insert(format!("provision:{name}"), provision);
    }
    if let Some(maps) = maps {
        for key in maps.keys() {
            if !bodied.contains(key) || !g.population.groups.values().any(|g| g.entity.lineage == *key) {
                return Err(format!("{key}: body map needs a lineage with bodied founders"));
            }
        }
    }
    // A lineage without a body has no cells to wound. A world that wounds
    // also rests.
    if let Some(hazard) = b.drawn_hazard(g.seed, bodied) {
        g.rules.processes.insert(hazard.id.clone(), hazard);
        let rest = crate::harm::rest::process("world:soil");
        g.rules.processes.insert(rest.id.clone(), rest);
    }
    // Bodies need the catalogue their kinds name (466) and the shapes (276).
    if g.rules.functions.is_empty() {
        g.rules.functions = default_functions();
    }
    if g.rules.shapes.is_empty() {
        g.rules.shapes = default_shapes();
    }
    g.rules.kinds = kinds;
    g.rules.affinity = Some(affinity);
    g.rules.traits.extend(TRAITS.map(String::from));
    if b.sensing {
        g.rules.senses = Some(senses);
    }
    let rules = g.rules.clone();
    let seed = g.seed;
    let bodies = crate::inherit::Cache::default();
    for (first, group) in g.population.groups.iter_mut() {
        let members=group.count;
        let e = group.entity_mut();
        let lineage = g.lineages.get(&e.lineage);
        let Some((line, d)) = lineage.and_then(|l| l.development.as_ref().map(|d| (l, d))) else {
            continue;
        };
        e.traits.extend(added[&e.lineage].iter().cloned());
        let drawn = lineage_soma(
            &rules,
            d,
            crate::draw(seed, "founder-soma", &[*first]),
        );
        if rules.inherited_variation == 0 {
            e.embody(develop(&rules, d, &drawn)?);
        } else {
            bodies.embody(&rules, (line.revision, d), &drawn, e)?;
        }
        let mapped = generated.contains_key(&e.lineage) || maps.is_some_and(|maps| maps.contains_key(&e.lineage));
        // Generic births need the same draw to regrow the parent's optional organs.
        e.absent = if mapped { drawn.absent } else { crate::development::recorded(&rules, &drawn) };
        e.soma = drawn.segments;
        let own: Vec<Key> = e
            .accounts
            .keys()
            .filter(|k| matches!(rules.accounts.get(*k), Some(AccountKind::Matter { lineage, .. }) if *lineage == e.lineage))
            .cloned()
            .collect();
        for k in own {
            let held = e.accounts.remove(&k).unwrap_or(0);
            let room = anatomy::room(e, &rules, &k);
            if mapped && held > room {
                if generated.contains_key(&e.lineage) && !maps.is_some_and(|m|m.contains_key(&e.lineage))
                    && g.founding.as_ref().is_some_and(|f|f.repertoire.as_ref().is_some_and(|r|r.kingdom_draw.is_some())) {
                    // Found only what fits the phenotype. The unallocated
                    // starting material stays in this cohort's home soil.
                    let unused=(held-room).checked_mul(members).ok_or("founder supply overflow")?;
                    let soil=g.sites.get_mut(&e.place).ok_or("founder has no home site")?.accounts.entry("world:soil".into()).or_default();
                    *soil=soil.checked_add(unused).ok_or("founder soil overflow")?;
                } else {
                    return Err(format!("{}: body map founder {first} cannot hold its {held} of {k} (room {room})", e.lineage));
                }
            }
            let give = held.min(room);
            if give > 0 {
                if anatomy::root_store::allocation(e, &rules, &k).is_some() {
                    anatomy::root_store::initialize(e, &rules, &k, give).ok_or("no rooted allocation")??;
                } else {
                    anatomy::give(e, &rules, &k, give).ok_or("no parts to hold matter")??;
                }
            }
        }
    }
    Ok(())
}
