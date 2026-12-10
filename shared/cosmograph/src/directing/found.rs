// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

//! A generated world's played lineage (rulings 682 and 683): its members
//! deliberate, the world's mind gives it a need, and directing's rules give
//! each trophic level its slot.

use crate::{Founding, Result, rules::*, schema::*, simulation::Genesis};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The lineage a founding gives a mind, by index, and how many sites'
/// worth of each trophic level, as founded, a region's slot holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Played {
    pub lineage: u32,
    pub region_sites: u32,
}

/// The share of its cells, out of a hundred, a body loses before its wounds
/// weigh on its mood.
const WOUNDED: u64 = 25;

/// How far minds vary where founders are composed, in the policy's own
/// units: a lineage's founding draw, each member's expression of it, and
/// the members' variants a played line's review offers. First cuts to
/// tune: a founding lean comes to about a tenth of a pressing need and a
/// drive moves by an eighth. Doubling them changed choices no more often.
const MINDS: PolicyVariation = PolicyVariation { founding: 8, expression: 4, candidates: 2 };

/// The trophic levels generated ecologies name (ruling 39).
pub const LEVELS: [&str; 3] = ["life:producer", "life:consumer", "life:decomposer"];

pub(crate) fn found(f: &Founding, g: &mut Genesis, played: Played) -> Result<()> {
    if played.lineage >= f.lineages || played.region_sites == 0 {
        return Err("the played lineage or its region is outside the founding".into());
    }
    let i = played.lineage;
    let lineage = format!("lineage:{i}");
    // Where founders are composed every member weighs its acts by its own
    // lineage's mind (cases 1051, 1052); elsewhere only the played line's.
    let composed = f.composed();
    for group in g.population.groups.values_mut() {
        let of = &group.entity.lineage;
        if *of == lineage || (composed && of.starts_with("lineage:")) {
            group.entity_mut().method = Method::Deliberative;
        }
    }
    let rules = &mut g.rules;
    let strain: Key = "sim:strain".into();
    rules
        .accounts
        .entry(strain.clone())
        .or_insert(AccountKind::Strain);
    // Every line is hungry below what its bodies are founded with; mood
    // drives migration (753), and the played line's choice (683).
    let hunger = |j: u32| Need {
        traits: BTreeSet::from([format!("ability:cycle-{j}")]),
        query: Query::Below {
            who: Binding::Actor,
            key: format!("matter:{j}-0"),
            amount: f.stock_min + 2,
        },
        weight: -10,
    };
    let mind = rules.mind.get_or_insert_with(|| Mind {
        strain,
        needs: vec![],
        bearing: 100,
        bearing_traits: BTreeMap::new(),
        rise: 0,
        rise_traits: BTreeMap::new(),
        stake: 0,
        rate: None,
    });
    if composed {
        // The catalogue's needs, each read of any body: one list for the
        // world, which every lineage's drives weigh in the same order.
        let rows = crate::catalog::catalog().needs().iter();
        mind.needs.extend(rows.map(|n| Need { traits: BTreeSet::new(), query: n.when.clone(), weight: n.weight }));
    } else {
        mind.needs.extend((0..f.lineages).map(hunger));
        // A body that has lost a quarter of its cells is wounded (the
        // 2026-10-18 note to ruling 227); paid healing serves it, and eating
        // does not.
        mind.needs.push(Need {
            traits: BTreeSet::new(),
            query: Query::Wounded {
                who: Binding::Actor,
                at_least: WOUNDED,
            },
            weight: -10,
        });
    }
    let needs = mind.needs.len();
    // Strain builds while mood stays low and eases when it recovers, as a
    // probe mind's does, from the same ranges and draws.
    let pick = |domain: &str, r: [u64; 2]| r[0] + crate::draw(f.seed, domain, &[0]) % (r[1] - r[0] + 1);
    let (low_mood, build, bleed) =
        (pick("mind-low-mood", Mind::LOW_MOOD), pick("mind-build", Mind::BUILD), pick("mind-bleed", Mind::BLEED));
    // Where mood reads only the body, strain is a rate worked out when read
    // (E7); otherwise its two processes keep it each tick.
    if mind.bodily() {
        mind.rate = Some(Rate { low_mood, build, bleed });
    } else {
        let keeping = mind.strain_processes(low_mood, build, bleed);
        rules
            .processes
            .extend(keeping.into_iter().map(|p| (p.id.clone(), p)));
    }
    let mut slots = BTreeMap::new();
    for level in LEVELS.into_iter().filter(|l| rules.traits.contains(*l)) {
        let founded: u128 = g
            .population
            .groups
            .values()
            .filter(|c| c.entity.traits.contains(level))
            .map(|c| {
                crate::meaning::mass(&crate::anatomy::books(&c.entity), rules) * u128::from(c.count)
            })
            .sum();
        let slot = (founded * u128::from(played.region_sites)).div_ceil(u128::from(f.sites.max(1)));
        slots.insert(level.into(), slot.max(1));
    }
    // Each kind decides at its own pace (D19), by the trophic level of the
    // role the ecology founds it in.
    for i in 0..f.lineages {
        if let Some(l) = g.lineages.get_mut(&format!("lineage:{i}")) {
            l.decides = Some(crate::ecology::rates::DECIDES[f.role(i).level()]);
        }
    }
    migrate(g)?;
    // Each composed lineage chooses by a policy of its own: the written
    // score moved by the lineage's own draw (D2), which each member
    // expresses moved again by its own, so lines differ in temper from
    // their founding and a boundary has minds to choose among. Members
    // learn from what their acts did for them (cases 1051, 1058).
    if composed {
        let seed = g.dynamics_seed();
        for (key, l) in g.lineages.iter_mut().filter(|(_, l)| l.decides.is_some() && l.policy.is_none()) {
            let drawn = crate::draw(seed, &format!("policy:founding:{key}"), &[]);
            l.policy = Some(super::policy::LineagePolicy::founding(needs).varied(drawn, MINDS.founding));
        }
        for (&first, cohort) in &mut g.population.groups {
            let of = &cohort.entity.lineage;
            if cohort.entity.drawn.is_none()
                && g.lineages.get(of).is_some_and(|l| l.policy.is_some() || l.form.is_some())
            {
                cohort.entity_mut().drawn = Some(crate::draw(seed, "policy:expression", &[first]));
            }
        }
    }
    let rules = &mut g.rules;
    rules.directing = Some(Directing {
        slots,
        draft: composed.then(Draft::default),
        sheet: composed,
        drift: composed,
        movement_ties: MovementTies::Seeded,
        policy: if composed { MINDS } else { Default::default() },
        learning: composed.then(Learning::default),
        ..Directing::default()
    });
    Ok(())
}

/// Members migrate (753): a move process per route, open to a member at
/// the route's site when mood, experience or a trusted request motivates it. A site names itself by the
/// condition `site:<id>`, so a move asks where its actor is.
fn migrate(g: &mut Genesis) -> Result<()> {
    let mut moves = Vec::new();
    for (&id, site) in &mut g.sites {
        let here: Key = format!("site:{id}");
        site.conditions.insert(here.clone(), 1);
        g.rules.conditions.insert(here.clone());
        for route in &site.routes {
            // Parallel routes to one site are told apart by the side they
            // leave by, in name and act; a lone route keeps both (1057).
            let parallel = site.routes.iter().filter(|r| r.to == route.to).count() > 1;
            let via = route.border.map(|b| b.side).filter(|_| parallel);
            let name = match via {
                Some(side) => format!("move:{id}-{}-{side}", route.to),
                None => format!("move:{id}-{}", route.to),
            };
            let mut p = crate::generate::process(
                &name,
                Causation::Choice,
                vec![Effect::Move {
                    destination: route.to,
                    via,
                }],
            );
            p.requires.extend([
                Query::Condition {
                    key: here.clone(),
                    at_least: 1,
                },
                Query::MigrationMotive { amount: 0 },
            ]);
            p.period = Some(route.travel.max(1));
            moves.push(p);
        }
    }
    if g.rules.processes.len() + moves.len() > g.rules.limits.processes {
        return Err("a move per route exceeds the world's process limit".into());
    }
    g.rules
        .processes
        .extend(moves.into_iter().map(|p| (p.id.clone(), p)));
    Ok(())
}
